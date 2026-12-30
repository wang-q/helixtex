use super::{N, one, parse};

#[test]
fn fraction_style_is_one_digit_or_empty() {
    for style in ["4", "01", "a", "-1"] {
        let err = parse(&format!(r"\genfrac{{[}}{{]}}{{0pt}}{{{style}}}{{a}}{{b}}")).unwrap_err();
        assert!(err.contains("style"), "{err}");
    }
}

#[test]
fn fraction_delimiters_are_single_delimiters() {
    for pair in ["{(}{a}", "{+}{}", "{((}{)}", r"{\sqrt{x}}{}"] {
        let err = parse(&format!(r"\genfrac{pair}{{}}{{2}}{{1}}{{2}}")).unwrap_err();
        assert!(err.to_lowercase().contains("delim"), "{err}");
    }
}

#[test]
fn general_fraction_preserves_style_bar_and_delimiters() {
    use helixtex::parse_node::StyleStr::*;
    for (digit, expected) in [
        ("0", Display),
        ("1", Text),
        ("2", Script),
        ("3", Scriptscript),
    ] {
        for (size, bar) in [("", true), ("0pt", false), ("1.5em", true)] {
            let input = format!(r"\genfrac{{\langle}}{{]}}{{{size}}}{{{digit}}}{{a}}{{b}}");
            let N::Styling { style, body, .. } = one(&input) else {
                panic!("{input}")
            };
            assert_eq!(style, expected);
            let [
                N::GenFrac {
                    left_delim,
                    right_delim,
                    has_bar_line,
                    bar_size,
                    ..
                },
            ] = body.as_slice()
            else {
                panic!("{input}")
            };
            assert_eq!(left_delim.as_deref(), Some(r"\langle"));
            assert_eq!(right_delim.as_deref(), Some("]"));
            assert_eq!(*has_bar_line, bar);
            assert_eq!(bar_size.is_none(), size.is_empty());
        }
    }
    assert!(matches!(
        one(r"\genfrac{}{.}{}{}{a}{b}"),
        N::GenFrac {
            left_delim: None,
            right_delim: None,
            ..
        }
    ));
}

#[test]
fn infix_fraction_binds_whole_sides() {
    for (op, left, right, bar) in [
        (r"\over", "", "", true),
        (r"\atop", "", "", false),
        (r"\choose", "(", ")", false),
        (r"\brace", r"\{", r"\}", false),
        (r"\brack", "[", "]", false),
        (r"\above 2pt", "", "", true),
        (r"\above{0pt}", "", "", false),
    ] {
        let N::GenFrac {
            numer,
            denom,
            left_delim,
            right_delim,
            has_bar_line,
            ..
        } = one(&format!("a+b{op} c-d"))
        else {
            panic!("{op}")
        };
        assert_eq!(left_delim.as_deref().unwrap_or_default(), left);
        assert_eq!(right_delim.as_deref().unwrap_or_default(), right);
        assert_eq!(has_bar_line, bar, "{op}");
        for side in [numer, denom] {
            assert_eq!(N::ord_argument(*side).len(), 3);
        }
    }
    assert!(
        parse(r"a\over b\choose c")
            .unwrap_err()
            .contains("one infix")
    );
}

#[test]
fn invalid_fraction_control_arguments() {
    for style in [
        "---",
        "--",
        "''",
        "\x60\x60",
        r"\frac{1}{2}",
        "é",
        "i\u{302}",
    ] {
        assert!(parse(&format!(r"\genfrac{{}}{{}}{{}}{{{style}}}ab")).is_err());
    }
    for op in ["over", "choose", "atop"] {
        let N::GenFrac { numer, denom, .. } = one(&format!(r"{{a+b}}\{op}{{c+d}}")) else {
            panic!()
        };
        for side in [numer, denom] {
            assert_eq!(N::ord_argument(*side).len(), 3);
        }
    }
}

#[test]
fn infix_scope_and_explicit_bar_width() {
    let N::GenFrac {
        numer,
        denom,
        bar_size: Some(width),
        ..
    } = one(r"{a\over b}\above 1.5pt {c\choose d}")
    else {
        panic!()
    };
    assert_eq!(width.number, 1.5);
    assert_eq!(width.unit, "pt");
    for side in [numer, denom] {
        assert!(matches!(
            N::ord_argument(*side).as_slice(),
            [N::GenFrac { .. }]
        ));
    }
    for bad in [r"x^\over y", r"\sqrt\choose", r"{a\over b\above 1pt c}"] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn scripts_cannot_attach_to_infix_commands() {
    for op in [
        r"\over",
        r"\brace",
        r"\brack",
        r"\atop",
        r"\choose",
        r"\above 1pt",
    ] {
        for script in ["_i", "^2", "'", "²", "₁"] {
            let input = format!("a{op} {script}");
            assert!(parse(&input).is_err(), "{input}");
        }
    }
    assert!(parse(r"a\over {}_i").is_ok());
}

#[test]
fn bar_dimensions_preserve_numeric_boundaries() {
    for size in ["- .5 pt", "{- .5 pt}", "{- 0.50pt}"] {
        let N::GenFrac {
            bar_size: Some(width),
            denom,
            ..
        } = one(&format!(r"a\above{size}b"))
        else {
            panic!()
        };
        assert_eq!(width.number, -0.5);
        assert_eq!(width.unit, "pt");
        assert_eq!(N::ord_argument(*denom)[0].symbol_text(), Some("b"));
    }
    for size in ["1 2pt", "1 .5pt", "1e2pt", "1. 2pt"] {
        let input = format!(r"a\above{{{size}}}b");
        assert!(parse(&input).is_err(), "{input}");
    }
}
