#![doc = include_str!("../README.md")]
mod environments;
mod error;
pub mod fragment;
mod functions;
mod lexer;
mod macro_expander;
mod package;
/// Formula nodes, spacing classes, style choices and array alignment.
pub mod parse_node;
mod parser;
mod registry;
mod stack_safety;
/// Symbol metadata for math and text modes. Use [`parse`] to validate commands.
pub mod symbols;
mod token;
mod unicode;

pub use error::{ParseError, ParseResult};
/// Parse a fragment starting in text or math mode.
///
/// ```
/// use helixtex::{parse_fragment, Mode, fragment::Part};
/// let caption = parse_fragment(r"Area $\pi r^2$", Mode::Text)?;
/// let [Part::Text(_), Part::Math { range, body, .. }] = caption.parts() else {
///     panic!("Expected a label and a formula");
/// };
/// assert_eq!(&caption.source()[range.clone()], r"\pi r^2");
/// assert_eq!(body.len(), 2);
/// # Ok::<(), helixtex::ParseError>(())
/// ```
pub use fragment::parse as parse_fragment;
use lexer::Lexer;
pub use parse_node::{Mode, ParseNode};
pub use token::{SourceLocation, Token};

/// Parse one formula, checking commands before expanding built-in macros.
///
/// Pass the formula body or enclose it in one pair of `$` or `$$` markers.
/// Both forms return the same node structure. A whitespace-only formula
/// yields an empty vector. No input is borrowed by the returned tree.
///
/// # Errors
///
/// Returns a diagnostic string for unknown commands, malformed arguments,
/// unsupported environments or resource limits. Positions, when available,
/// count UTF-8 bytes from the start of the original input.
///
/// # Examples
///
/// ```
/// use helixtex::{parse, ParseNode};
///
/// let nodes = parse(" $α+x$ ")?;
/// let ParseNode::MathOrd { loc: Some(span), .. } = &nodes[0] else {
///     panic!("Expected a symbol with a source span");
/// };
/// assert_eq!((span.start, span.end), (2, 4));
/// assert!(parse(r"α+\unknown").unwrap_err().contains("position 3"));
/// # Ok::<(), String>(())
/// ```
pub fn parse(input: &str) -> Result<Vec<ParseNode>, String> {
    parse_math(input)
        .map(|(nodes, _)| nodes)
        .map_err(|e| format!("Cannot typeset this formula: {e}"))
}

fn parse_math(input: &str) -> ParseResult<(Vec<ParseNode>, usize)> {
    package::input::parse_math(input, None, &mut package::Fuel::default())
}

fn parse_raw(input: &str) -> ParseResult<(Vec<ParseNode>, usize)> {
    registry::check(input)?;
    parser::parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_guide_examples_parse() {
        let mut count = 0;
        for row in include_str!("../docs/COMMANDS.md").lines() {
            let Some((_, example)) = row.strip_prefix("| ").and_then(|r| r.split_once(" | `"))
            else {
                continue;
            };
            let (formula, _) = example.split_once("` | ").expect(row);
            let nodes = parse(formula).unwrap_or_else(|err| panic!("{formula}: {err}"));
            assert!(!nodes.is_empty(), "{formula}");
            count += 1;
        }
        assert!(count > 0, "No formula examples found in the command guide");
    }

    #[test]
    fn nested_fractions_keep_source_positions() {
        let nodes = parse(r"\frac{x^2}{1+\sqrt{y}}").unwrap();
        assert!(matches!(nodes.as_slice(), [ParseNode::GenFrac { .. }]));
        let err = parse(r"x+\unknown").unwrap_err();
        assert!(err.contains("position 2"), "{err}");
    }
    #[test]
    fn limits_precede_layout() {
        let grouped = |n| format!("{}x{}", "{".repeat(n), "}".repeat(n));
        parse(&grouped(32)).unwrap();
        assert!(parse(&grouped(33)).unwrap_err().contains("Recursion limit"));
        let ragged = format!(
            r"\begin{{matrix}}{}x{}x\end{{matrix}}",
            "x&".repeat(300),
            r"\\".repeat(300)
        );
        assert!(parse(&ragged).unwrap_err().contains("resource limit"));
    }
    #[test]
    fn supported_accents_have_the_same_structure() {
        for s in ["é", "e\u{301}"] {
            assert!(
                matches!(parse(s).unwrap().as_slice(), [ParseNode::Accent { .. }]),
                "{s}"
            );
        }
    }
    #[test]
    fn unlisted_extensions_are_undefined() {
        for s in [r"\cee{H2O}", r"\pu{1 mol}", r"\tripledash"] {
            assert!(parse(s).unwrap_err().contains("Undefined control sequence"));
        }
    }
}

#[cfg(test)]
mod public_tests;
