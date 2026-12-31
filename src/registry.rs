//! Source allowlist and parsing contracts. Template-only operations stay private.
use crate::{ParseNode, ParseResult};
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

/// Context passed to function handlers.
pub struct FunctionContext<'a, 'b> {
    pub func_name: String,
    pub parser: &'a mut crate::parser::Parser<'b>,
    pub break_on_token_text: Option<String>,
}

/// Handler function signature.
pub type FunctionHandler = fn(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode>;

/// Argument types for function parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgType {
    Size,
    Math,
    Text,
    HBox,
    Primitive,
    Delimiter,
    Radicand,
    Original,
}

/// Required and optional arguments are parsed in declaration order within each list.
#[derive(Clone, Copy)]
pub struct FunctionSpec {
    pub required: &'static [ArgType],
    pub optional: &'static [ArgType],
    pub allowed_in_argument: bool,
    pub allowed_in_text: bool,
    pub handler: FunctionHandler,
}

impl FunctionSpec {
    pub(crate) fn new(required: &'static [ArgType], handler: FunctionHandler) -> Self {
        Self {
            required,
            optional: &[],
            allowed_in_argument: false,
            allowed_in_text: false,
            handler,
        }
    }

    pub(crate) fn optional(mut self, args: &'static [ArgType]) -> Self {
        self.optional = args;
        self
    }

    pub(crate) fn in_text(mut self) -> Self {
        self.allowed_in_text = true;
        self
    }

    pub(crate) fn as_argument(mut self) -> Self {
        self.allowed_in_argument = true;
        self
    }
}

pub(crate) fn define(
    map: &mut HashMap<&'static str, FunctionSpec>,
    names: &[&'static str],
    spec: FunctionSpec,
) {
    for &name in names {
        assert!(
            map.insert(name, spec).is_none(),
            "Duplicate function: {name}"
        );
    }
}

/// Infix fractions split the current expression rather than consuming arguments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Infix {
    Over,
    Choose,
    Atop,
    Brace,
    Brack,
    Above,
}

impl Infix {
    pub(crate) fn lookup(name: &str) -> Option<Self> {
        match name {
            "\\over" => Some(Self::Over),
            "\\choose" => Some(Self::Choose),
            "\\atop" => Some(Self::Atop),
            "\\brace" => Some(Self::Brace),
            "\\brack" => Some(Self::Brack),
            "\\above" => Some(Self::Above),
            _ => None,
        }
    }
}

static COMMANDS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("commands.txt")
        .split_once("[text]")
        .expect("text command section")
        .0
        .split_ascii_whitespace()
        .collect()
});

pub(crate) fn check(latex: &str) -> ParseResult<()> {
    let mut lexer = crate::Lexer::new(latex);
    loop {
        let token = lexer.next_span();
        if token.is_eof {
            break;
        }
        let Some(command) = token.text.strip_prefix('\\') else {
            continue;
        };
        match command {
            "cr" => {
                return Err(crate::ParseError::at(
                    crate::environments::LINE_BREAK_ERROR,
                    token.loc,
                ));
            }
            "\\" | " " | "!" | "," | ":" | ";" | ">" | "#" | "$" | "%" | "&" | "_" | "{" | "}"
            | "|" => {}
            name if COMMANDS.contains(name) => {}
            _ => {
                return Err(crate::ParseError::at(
                    format!(
                        "Undefined control sequence: `{}` is not allowed in a formula",
                        token.text
                    ),
                    token.loc,
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn public_names_resolve_to_math_operations() {
    for name in COMMANDS.iter() {
        let word = format!("\\{name}");
        assert!(
            crate::functions::FUNCTIONS.contains_key(word.as_str())
                || Infix::lookup(&word).is_some()
                || crate::macro_expander::BUILTINS.contains_key(word.as_str())
                || crate::symbols::get_math_symbol(&word).is_some()
                || matches!(*name, "limits" | "nolimits" | "end" | "right"),
            "{word}"
        );
    }
}

#[test]
fn substack_uses_a_single_internal_column() {
    crate::parse(r"\sum_{\substack{i}}").unwrap();
    crate::parse(r"\begin{matrix}\substack{x\\y}\end{matrix}").unwrap();
    assert!(crate::parse(r"\substack{x&y}").is_err());
    assert!(crate::parse(r"\begin{subarray}{c}x\end{subarray}").is_err());
}

#[test]
fn every_public_command_parses_in_context() {
    use crate::{
        functions::FUNCTIONS,
        macro_expander::{BUILTINS, MacroDefinition},
    };
    let mut failures = Vec::new();
    for &name in COMMANDS.iter() {
        let command = format!(r"\{name}");
        let input = match name {
            "begin" | "end" => r"\begin{matrix}x\end{matrix}".into(),
            "hline" | "hdashline" => format!(r"\begin{{matrix}}{command} x\end{{matrix}}"),
            "limits" | "nolimits" => format!(r"\sum{command}_i"),
            "left" | "right" | "middle" => r"\left(x\middle|y\right)".into(),
            "genfrac" => r"\genfrac{}{}{}{}{x}{y}".into(),
            "above" => r"x\above 1pt y".into(),
            "substack" => r"\substack{x\\y}".into(),
            "operatorname" => r"\operatorname{rank}".into(),
            "Set" | "Braket" | "set" => format!("{command}{{x|y}}"),
            _ => match (
                FUNCTIONS.get(command.as_str()),
                BUILTINS.get(command.as_str()),
            ) {
                (_, Some(MacroDefinition::Text(t))) => format!(
                    "{command}{}",
                    "{x}".repeat(if t.contains("#2") {
                        2
                    } else {
                        usize::from(t.contains("#1"))
                    })
                ),
                _ if Infix::lookup(&command).is_some() => format!("x{command} y"),
                (Some(spec), _) if spec.required == [crate::registry::ArgType::Delimiter] => {
                    format!("{command}(")
                }
                (Some(spec), _) => format!("{command}{}", "{x}".repeat(spec.required.len())),
                _ => command,
            },
        };
        match crate::parse(&input) {
            Ok(nodes) if !nodes.is_empty() => {
                let wrapped = format!(r"\[{input}\]");
                let f = crate::parse_fragment(&wrapped, crate::Mode::Text).expect(&input);
                let [crate::fragment::Part::Math { body, .. }] = f.parts() else {
                    panic!("{input}: {f:?}")
                };
                assert_eq!(format!("{body:?}"), format!("{nodes:?}"), "{input}");
            }
            result => failures.push((input, result)),
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn function_names_are_not_shadowed_by_macros() {
    let mut duplicates: Vec<_> = crate::functions::FUNCTIONS
        .keys()
        .filter(|name| crate::macro_expander::BUILTINS.contains_key(**name))
        .collect();
    duplicates.sort_unstable();
    assert!(duplicates.is_empty(), "{duplicates:?}");
}

#[test]
fn every_text_word_is_checked_in_its_own_context() {
    use crate::{Mode, parse_fragment};
    let (_, text) = include_str!("commands.txt").split_once("[text]").unwrap();
    for word in text.split_ascii_whitespace() {
        let input = match word {
            "item" => r"\begin{itemize}\item A\end{itemize}".into(),
            "begin" | "end" | "hline" => r"\begin{tabular}{c}\hline A\end{tabular}".into(),
            "parbox" => r"\parbox{1em}{A}".into(),
            "par" | "newline" => format!(r"A\{word} B"),
            "textbackslash" | "textasciicircum" | "textasciitilde" => format!(r"\{word}"),
            _ => format!(r"\{word}{{A}}"),
        };
        parse_fragment(&input, Mode::Text).unwrap_or_else(|e| panic!("{input}: {e}"));
        if !COMMANDS.contains(word) {
            assert!(crate::parse(&input).is_err(), "{word}");
        }
    }
}
