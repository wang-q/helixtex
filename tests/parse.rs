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

#[test]
fn generated_atoms_point_to_the_invocation_not_the_template() {
    for (input, command, symbol) in [
        (r"\iff", r"\iff", r"\Longleftrightarrow"),
        (r"  $α\implies y$", r"\implies", r"\Longrightarrow"),
        (r"β+\dots+", r"\dots", r"\@cdots"),
        (r"\cdots)", r"\cdots", r"\@cdots"),
    ] {
        let nodes = parse(input).unwrap();
        let loc = nodes
            .iter()
            .find_map(|n| match n {
                ParseNode::Atom { text, loc, .. } if text == symbol => loc.as_ref(),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            input.get(loc.start..loc.end),
            Some(command),
            "{input}: {loc:?}"
        );
    }
}

#[test]
fn expansion_preserves_user_arguments_and_nested_calls() {
    let input = r"α+\Braket{x|\R|β}";
    let nodes = parse(input).unwrap();
    let ParseNode::LeftRight { body, .. } = &nodes[2] else {
        panic!()
    };
    let mut spans = Vec::new();
    for node in body {
        let leaf = match node {
            ParseNode::Font { body, .. } => body.as_ref(),
            other => other,
        };
        if let ParseNode::MathOrd { loc: Some(loc), .. } = leaf {
            spans.push(input.get(loc.start..loc.end).unwrap());
        }
    }
    assert_eq!(spans, ["x", r"\R", "β"]);
}

#[test]
fn comments_end_at_each_line_ending_and_preserve_script_positions() {
    for newline in ["\n", "\r\n", "\r"] {
        let input = format!("α_i% \\unknown }}{newline}% comment{newline}^2");
        let nodes = parse(&input).unwrap();
        let [
            ParseNode::SupSub {
                sub: Some(sub),
                sup: Some(sup),
                ..
            },
        ] = nodes.as_slice()
        else {
            panic!("{input:?}")
        };
        assert_eq!(sub.symbol_text(), Some("i"));
        let ParseNode::TextOrd { loc: Some(loc), .. } = sup.as_ref() else {
            panic!()
        };
        assert_eq!(&input[loc.start..loc.end], "2");
        let invalid = format!(r"{input}\unknown");
        assert!(
            parse(&invalid)
                .unwrap_err()
                .contains(&format!("position {}:", input.len()))
        );
    }
}

#[test]
fn trailing_control_space_is_part_of_the_formula() {
    for input in ["x\\ ", "x\\\t", "$x\\  $", "$$x\\ \n$$"] {
        let nodes = parse(input).unwrap();
        assert!(
            matches!(nodes.as_slice(), [_, ParseNode::SpacingNode {text,..}] if text == "\\ "),
            "{input:?}"
        );
    }
    assert!(parse("x\\").is_err());
    assert_eq!(parse(r"x~  y").unwrap().len(), 3);
}
