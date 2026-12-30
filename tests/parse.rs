//! Exercise the same public interface in the checkout and the packaged crate.
use helixtex::{ParseNode, parse};

#[test]
fn fraction_keeps_the_radical_and_script() {
    let nodes = parse(r"\frac{a_i}{\sqrt{b}}").unwrap();
    let [ParseNode::GenFrac { numer, denom, .. }] = nodes.as_slice() else {
        panic!("Expected a fraction")
    };
    let children = |node: &ParseNode| ParseNode::ord_argument(node.clone());
    assert!(matches!(
        children(numer).as_slice(),
        [ParseNode::SupSub { sub: Some(_), .. }]
    ));
    assert!(matches!(
        children(denom).as_slice(),
        [ParseNode::Sqrt { .. }]
    ));
}

#[test]
fn unknown_commands_use_utf8_offsets() {
    let err = parse(r"α+\unknown").unwrap_err();
    assert!(err.contains("position 3"), "{err}");
}

#[test]
fn matrix_rows_and_columns_survive_parsing() {
    let nodes = parse(r"\begin{matrix}a&b\\c&d\end{matrix}").unwrap();
    let [ParseNode::Array { body, .. }] = nodes.as_slice() else {
        panic!("Expected a matrix")
    };
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
}

#[test]
fn source_offsets_include_leading_spaces() {
    let input = "  α+x^2^3";
    let err = parse(input).unwrap_err();
    assert!(
        err.contains(&format!("position {}:", input.rfind('^').unwrap())),
        "{err}"
    );
}
#[test]
fn tokens_and_diagnostics_span_utf8_bytes() {
    use helixtex::{ParseError, Token};
    let alpha = Token::new("α", 0, 2);
    let space = Token::new(" ", 2, 3);
    let command = Token::new(r"\gamma", 3, 9);
    assert!(space.is_space());
    assert_eq!(alpha.command_name(), None);
    assert_eq!(command.command_name(), Some("gamma"));
    let span = alpha.range(&command, r"α \gamma");
    assert_eq!((span.loc.start, span.loc.end), (0, 9));
    assert!(Token::eof(9).is_eof());
    assert_eq!(
        ParseError::at("bad argument", command.loc).to_string(),
        "ParseError at position 3: bad argument"
    );
}
#[test]
fn symbol_groups_and_aliases() {
    use helixtex::symbols::*;
    for name in [
        "bin",
        "open",
        "close",
        "inner",
        "punct",
        "rel",
        "mathord",
        "textord",
        "op-token",
        "spacing",
        "accent-token",
    ] {
        assert_eq!(Group::parse(name).unwrap().as_str(), name);
    }
    assert_eq!(Group::parse("unknown"), None);
    assert_eq!(get_text_symbol("a").unwrap().mode, Mode::Text);
    assert!(get_symbol_by_codepoint('中', Mode::Text).is_none());
    for (name, ch) in [
        (r"\alpha", 'α'),
        (r"\leq", '≤'),
        (r"\times", '×'),
        (r"\infty", '∞'),
    ] {
        let sym = get_math_symbol(name).unwrap();
        assert_eq!(sym.codepoint, Some(ch));
        assert_eq!(sym.group, get_math_symbol(&ch.to_string()).unwrap().group);
    }
}

#[test]
fn wrapped_formulas_preserve_byte_ranges() {
    for input in ["  α  ", " $ α $ ", "$$ α $$"] {
        let nodes = parse(input).unwrap();
        let [ParseNode::MathOrd { loc: Some(loc), .. }] = nodes.as_slice() else {
            panic!("{nodes:?}")
        };
        assert_eq!(&input[loc.start..loc.end], "α");
    }
}

#[test]
fn empty_and_padded_input() {
    for input in ["", "  ", "$$", "$$$$", "$ \u{2003} $", "% comment"] {
        assert!(parse(input).unwrap().is_empty(), "{input:?}");
    }
}
