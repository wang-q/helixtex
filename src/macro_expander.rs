mod budget;
use budget::{Cost, ExpansionBudget};

mod template;
use template::{Template, token_cost};

use crate::Lexer;
use crate::token::{SourceLocation, Token};

use crate::error::{ParseError, ParseResult};
use crate::stack_safety::DepthBudget;

/// Handler type for function-based macros.
/// Takes the MacroExpander mutably and returns tokens to push onto the stack.
pub type FnMacroHandler = fn(&mut MacroExpander, &SourceLocation) -> ParseResult<Vec<Token>>;

/// A macro definition: string template or function.
#[derive(Clone)]
pub enum MacroDefinition {
    /// An immutable built-in expansion.
    Text(&'static str),
    /// Function-based macro (consumes tokens directly, returns expansion)
    Function(FnMacroHandler),
}

impl std::fmt::Debug for MacroDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(s) => write!(f, "Text({:?})", s),
            Self::Function(_) => write!(f, "Function(...)"),
        }
    }
}

/// The MacroExpander (or "gullet") manages macro expansion.
///
/// It sits between the Lexer (mouth) and the Parser (stomach).
/// Tokens are read from the lexer, pushed onto an internal stack,
/// and macros are expanded until only non-expandable tokens remain.
///
/// Modeled after KaTeX's MacroExpander.ts.
pub struct MacroExpander<'a> {
    pub lexer: Lexer<'a>,
    stack: Vec<Token>,

    expansion_count: usize,
    allocation_budget: ExpansionBudget,
    max_expand: usize,
    depth_budget: DepthBudget,
    expand_tokens_depth: usize,
}

mod builtins;
pub(crate) use builtins::BUILTINS;

/// Tokenize a macro expansion string into stack order (same as [`MacroDefinition::Text`] bodies).
fn lex_string_to_stack_tokens(
    text: &str,
    budget: &ExpansionBudget,
    origin: &SourceLocation,
) -> ParseResult<Vec<Token>> {
    let mut lexer = Lexer::new(text);
    let mut tokens = Vec::new();
    loop {
        let span = lexer.next_span();
        if span.is_eof {
            break;
        }
        budget.charge(Some(Cost::token(span.text)), "generated text lexer")?;
        tokens.push(Token::new(span.text, origin.start, origin.end));
    }
    tokens.reverse();
    Ok(tokens)
}

impl<'a> MacroExpander<'a> {
    pub(crate) fn new_with_budget(input: &'a str, depth_budget: DepthBudget) -> Self {
        Self {
            lexer: Lexer::formula(input),
            stack: Vec::new(),

            expansion_count: 0,
            allocation_budget: ExpansionBudget::default(),
            max_expand: 1000,
            depth_budget,
            expand_tokens_depth: 0,
        }
    }

    /// Expand delimiters and labels in bra-ket notation.
    pub fn expand_tokens(&mut self, tokens: Vec<Token>) -> ParseResult<Vec<Token>> {
        let nested = self.expand_tokens_depth > 0;
        let _guard = if nested {
            Some(
                self.depth_budget
                    .enter()
                    .map_err(|_| ParseError::recursion_limit_exceeded())?,
            )
        } else {
            None
        };

        self.expand_tokens_depth += 1;
        let saved_stack = std::mem::take(&mut self.stack);
        self.stack = tokens;

        let result: ParseResult<Vec<Token>> = (|| {
            let mut result = Vec::new();
            loop {
                if self.stack.is_empty() {
                    break;
                }
                let expanded = self.expand_once()?;
                if !expanded && let Some(tok) = self.stack.pop() {
                    if tok.is_eof() {
                        break;
                    }
                    result.push(tok);
                }
            }
            result.reverse();
            Ok(result)
        })();

        self.stack = saved_stack;
        self.expand_tokens_depth -= 1;
        result
    }

    /// Returns the topmost token on the stack, without expanding it.
    pub fn future(&mut self) -> &Token {
        if self.stack.is_empty() {
            let tok = self.lexer.lex();
            self.stack.push(tok);
        }
        self.stack.last().unwrap()
    }

    /// Remove and return the next unexpanded token.
    pub fn pop_token(&mut self) -> Token {
        self.future();
        self.stack.pop().unwrap()
    }

    pub fn push_token(&mut self, token: Token) {
        self.stack.push(token);
    }

    /// Push multiple tokens onto the stack.
    pub fn push_tokens(&mut self, tokens: Vec<Token>) {
        self.stack.extend(tokens);
    }

    /// Consume all following space tokens, without expansion.
    pub fn consume_spaces(&mut self) {
        loop {
            let is_space = self.future().text == " ";
            if is_space {
                self.stack.pop();
            } else {
                break;
            }
        }
    }

    /// Expand the next token once, charging only newly constructed output.
    fn expand_once(&mut self) -> ParseResult<bool> {
        let top_token = self.pop_token();
        let name = &top_token.text;
        let def = BUILTINS.get(name.as_str());
        let Some(def) = def else {
            self.push_token(top_token);
            return Ok(false);
        };
        // Function macros have historically bypassed active-character checks.
        if !matches!(def, MacroDefinition::Function(_)) && name.len() == 1 {
            let code = self.lexer_catcode(name.chars().next().unwrap());
            if code != 0 && code != 13 {
                self.push_token(top_token);
                return Ok(false);
            }
        }
        self.count_expansion(1)?;
        let tokens = match def {
            MacroDefinition::Function(handler) => handler(self, &top_token.loc)?,
            MacroDefinition::Text(text) => {
                let template = Template(text);
                let args = self.consume_args(template.num_args())?;
                template.expand(args, &self.allocation_budget, &top_token.loc)?
            }
        };
        self.stack.extend(tokens);
        Ok(true)
    }

    fn lexer_catcode(&self, ch: char) -> u8 {
        self.lexer.get_catcode(ch)
    }

    fn count_expansion(&mut self, amount: usize) -> ParseResult<()> {
        self.expansion_count = self
            .expansion_count
            .checked_add(amount)
            .ok_or_else(|| ParseError::msg("Too many expansions"))?;
        self.allocation_budget.calls(self.expansion_count);
        if self.expansion_count > self.max_expand {
            Err(ParseError::msg(
                "Too many expansions: infinite loop or need to increase maxExpand setting",
            ))
        } else {
            Ok(())
        }
    }

    /// Recursively expand the next token until a non-expandable token is found.
    pub fn expand_next_token(&mut self) -> ParseResult<Token> {
        loop {
            let expanded = self.expand_once()?;
            if !expanded {
                return Ok(self.stack.pop().unwrap());
            }
        }
    }

    /// Consume a single argument from the token stream.
    pub fn consume_arg(&mut self, delims: Option<&[&str]>) -> ParseResult<ConsumedArg> {
        let is_delimited = delims.is_some_and(|d| !d.is_empty());
        if !is_delimited {
            self.consume_spaces();
        }

        let start = self.future().clone();
        let mut tokens = Vec::new();
        let mut depth: i32 = 0;
        let mut first_group_end = None;
        let end_tok;

        loop {
            let tok = self.pop_token();

            if tok.text == "{" {
                depth += 1;
            } else if tok.text == "}" {
                depth -= 1;
                if depth == 0 && first_group_end.is_none() {
                    first_group_end = Some(tokens.len() + 1);
                }
                if depth == -1 {
                    return Err(ParseError::new("Extra }", Some(&tok)));
                }
            } else if tok.is_eof() {
                return Err(ParseError::new(
                    "Unexpected end of input in a macro argument",
                    Some(&tok),
                ));
            }

            if depth == 0 && !is_delimited {
                end_tok = tok.clone();
                tokens.push(tok);
                break;
            }

            if let Some(delims) = delims
                && is_delimited
                && depth == 0
                && let Some(last) = delims.last()
                && tok.text == *last
            {
                end_tok = tok;
                break;
            }
            tokens.push(tok);
        }

        // Strip braces only when a single group spans the entire argument.
        if start.text == "{" && first_group_end == Some(tokens.len()) {
            tokens.pop();
            tokens.remove(0);
        }

        tokens.reverse();

        Ok(ConsumedArg {
            tokens,
            start,
            end: end_tok,
        })
    }

    /// Consume N arguments.
    fn consume_args(&mut self, num_args: usize) -> ParseResult<Vec<Vec<Token>>> {
        let mut args = Vec::new();
        for _ in 0..num_args {
            let arg = self.consume_arg(None)?;
            args.push(arg.tokens);
        }
        Ok(args)
    }

    /// Scan a function argument (optional or mandatory).
    /// Pushes an EOF token to mark the end, then pushes the argument tokens.
    pub fn scan_argument(&mut self, is_optional: bool) -> ParseResult<Option<Token>> {
        if is_optional {
            self.consume_spaces();
            if self.future().text != "[" {
                return Ok(None);
            }
            let start = self.pop_token();
            let arg = self.consume_arg(Some(&["]"]))?;
            let end = &arg.end;
            let end_loc = end.loc.clone();

            self.push_token(Token::new("EOF", end_loc.start, end_loc.end));
            self.push_tokens(arg.tokens);

            let result = Token {
                text: String::new(),
                loc: SourceLocation::range(&start.loc, &end_loc),
            };
            Ok(Some(result))
        } else {
            let arg = self.consume_arg(None)?;
            let end_loc = arg.end.loc.clone();

            self.push_token(Token::new("EOF", end_loc.start, end_loc.end));
            self.push_tokens(arg.tokens);

            let result = Token {
                text: String::new(),
                loc: SourceLocation::range(&arg.start.loc, &end_loc),
            };
            Ok(Some(result))
        }
    }
}

pub struct ConsumedArg {
    pub tokens: Vec<Token>,
    pub start: Token,
    pub end: Token,
}
