mod arguments;
mod atom;
mod symbol;
use crate::token::Token;

use crate::error::{ParseError, ParseResult};
use crate::macro_expander::MacroExpander;
use crate::parse_node::{Mode, ParseNode};
use crate::registry::Infix;
use crate::stack_safety::{DepthBudget, MAX_INPUT_DEPTH, validate_parse_nodes};

/// End-of-expression tokens.
static END_OF_EXPRESSION: &[&str] = &["}", "\\endgroup", "\\end", "\\right", "&"];

/// Shared state for expression, argument, atom and symbol parsing.
pub struct Parser<'a> {
    pub mode: Mode,
    pub gullet: MacroExpander<'a>,
    pub array_depth: usize,
    pub leftright_depth: i32,
    in_inline_math: bool,
    depth_budget: DepthBudget,
    next_token: Option<Token>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let depth_budget = DepthBudget::new(MAX_INPUT_DEPTH);
        Self {
            mode: Mode::Math,
            gullet: MacroExpander::new_with_budget(input, depth_budget.clone()),
            array_depth: 0,
            leftright_depth: 0,
            in_inline_math: false,
            depth_budget,
            next_token: None,
        }
    }

    // ── Token management ────────────────────────────────────────────────

    /// Return the current lookahead token (fetching from gullet if needed).
    pub fn fetch(&mut self) -> ParseResult<Token> {
        if self.next_token.is_none() {
            self.next_token = Some(self.gullet.expand_next_token()?);
        }
        Ok(self.next_token.clone().unwrap())
    }

    /// Discard the current lookahead token.
    pub fn consume(&mut self) {
        self.next_token = None;
    }

    /// Expect the next token to have the given text, consuming it.
    pub fn expect(&mut self, text: &str, do_consume: bool) -> ParseResult<Token> {
        let tok = self.fetch()?;
        if tok.text != text {
            return Err(ParseError::new(
                format!("Expected '{}', got '{}'", text, tok.text),
                Some(&tok),
            ));
        }
        if do_consume {
            self.consume();
        }
        Ok(tok)
    }

    /// Consume spaces in math mode.
    pub fn consume_spaces(&mut self) -> ParseResult<()> {
        loop {
            let tok = self.fetch()?;
            if tok.text == " " {
                self.consume();
            } else {
                break;
            }
        }
        Ok(())
    }

    /// Switch between "math" and "text" modes.
    pub fn switch_mode(&mut self, new_mode: Mode) {
        self.mode = new_mode;
    }

    // ── Main parse entry ────────────────────────────────────────────────

    /// Parse the entire input and return the AST.
    pub fn parse(&mut self) -> ParseResult<(Vec<ParseNode>, usize)> {
        // The root expression does not consume an input nesting level.
        let nodes = self.parse_expression_impl(false, None)?;
        self.expect("EOF", true)?;
        let work = validate_parse_nodes(&nodes, MAX_INPUT_DEPTH)?;
        Ok((nodes, work))
    }

    // ── Expression parsing ──────────────────────────────────────────────

    /// Parse an expression: a list of atoms.
    pub fn parse_expression(
        &mut self,
        break_on_infix: bool,
        break_on_token_text: Option<&str>,
    ) -> ParseResult<Vec<ParseNode>> {
        let _guard = self
            .depth_budget
            .enter()
            .map_err(|_| ParseError::recursion_limit_exceeded())?;

        self.parse_expression_impl(break_on_infix, break_on_token_text)
    }

    fn parse_expression_impl(
        &mut self,
        break_on_infix: bool,
        break_on_token_text: Option<&str>,
    ) -> ParseResult<Vec<ParseNode>> {
        let mut body = Vec::new();
        let mut fraction = None;

        loop {
            if self.mode == Mode::Math {
                self.consume_spaces()?;
            }

            let lex = self.fetch()?;

            if self.mode == Mode::Text {
                match lex.text.as_str() {
                    "$" => {
                        body.push(self.parse_inline_math(&lex)?);
                        continue;
                    }
                    "#" | "&" | "_" => {
                        return Err(ParseError::new(
                            format!(r"Use \{} for a literal {} in text", lex.text, lex.text),
                            Some(&lex),
                        ));
                    }
                    "^" => {
                        return Err(ParseError::new(
                            "Superscripts require math mode in a text box",
                            Some(&lex),
                        ));
                    }
                    _ => {}
                }
            }
            if END_OF_EXPRESSION.contains(&lex.text.as_str()) {
                break;
            }
            if let Some(break_text) = break_on_token_text
                && lex.text == break_text
            {
                break;
            }
            if let Some(op) = Infix::lookup(&lex.text) {
                if break_on_infix {
                    break;
                }
                if self.mode != Mode::Math {
                    return Err(ParseError::new(
                        "Infix fractions require math mode",
                        Some(&lex),
                    ));
                }
                if fraction.is_some() {
                    return Err(ParseError::new(
                        "only one infix operator per group",
                        Some(&lex),
                    ));
                }
                self.consume();
                let width = if op == Infix::Above {
                    self.parse_dimension(false)?.map(|(value, _)| value)
                } else {
                    None
                };
                self.consume_spaces()?;
                let next = self.fetch()?;
                if matches!(next.text.as_str(), "^" | "_" | "'")
                    || next
                        .text
                        .chars()
                        .next()
                        .and_then(crate::unicode::unicode_sub_sup)
                        .is_some()
                {
                    return Err(ParseError::new(
                        "A script cannot attach to an infix command",
                        Some(&next),
                    ));
                }
                fraction = Some((op, width, std::mem::take(&mut body)));
                continue;
            }

            let atom = self.parse_atom(break_on_token_text)?;

            match atom {
                None => break,
                Some(ParseNode::Internal { .. }) => continue,
                Some(node) if self.mode == Mode::Text && join_ligature(body.last_mut(), &node) => {}
                Some(node) => body.push(node),
            }
        }

        if let Some((op, width, numer)) = fraction {
            return Ok(vec![crate::functions::fraction::infix(
                op, width, numer, body,
            )]);
        }
        Ok(body)
    }

    fn parse_inline_math(&mut self, open: &Token) -> ParseResult<ParseNode> {
        self.consume();
        if self.fetch()?.text == "$" {
            return Err(ParseError::new(
                "Expected inline math in a text box",
                Some(open),
            ));
        }
        // A new formula owns its delimiters and row separators. Keep the
        // current token stream and budgets, including those of outer boxes.
        let outer = std::mem::replace(&mut self.in_inline_math, true);
        let arrays = std::mem::take(&mut self.array_depth);
        let fences = std::mem::take(&mut self.leftright_depth);
        self.switch_mode(Mode::Math);
        let inner = self.parse_expression(false, Some("$"));
        self.switch_mode(Mode::Text);
        self.leftright_depth = fences;
        self.array_depth = arrays;
        self.in_inline_math = outer;
        let body = inner?;
        let close = self.fetch()?;
        self.expect("$", true)?;
        Ok(ParseNode::OrdGroup {
            mode: Mode::Math,
            body,
            semisimple: None,
            loc: Some(crate::SourceLocation::range(&open.loc, &close.loc)),
        })
    }

    /// Parse a sub-expression from the given tokens.
    pub fn subparse(&mut self, tokens: Vec<Token>) -> ParseResult<Vec<ParseNode>> {
        let old_token = self.next_token.take();

        self.gullet.push_token(Token::new("}", 0, 0));
        self.gullet.push_tokens(tokens);
        let parse = self.parse_expression(false, None)?;
        self.expect("}", true)?;

        self.next_token = old_token;
        Ok(parse)
    }
}

/// Merge as tokens arrive so long runs of punctuation take linear work.
fn join_ligature(previous: Option<&mut ParseNode>, next: &ParseNode) -> bool {
    let (
        Some(ParseNode::TextOrd { text, loc, .. }),
        ParseNode::TextOrd {
            text: tail,
            loc: end,
            ..
        },
    ) = (previous, next)
    else {
        return false;
    };
    if !matches!(
        (text.as_str(), tail.as_str()),
        ("-" | "--", "-") | ("'", "'") | ("`", "`")
    ) {
        return false;
    }
    text.push_str(tail);
    if let (Some(start), Some(end)) = (loc, end) {
        start.end = end.end;
    }
    true
}

/// Convenience function: parse a LaTeX string and return the AST.
pub fn parse(input: &str) -> ParseResult<(Vec<ParseNode>, usize)> {
    Parser::new(input).parse()
}
