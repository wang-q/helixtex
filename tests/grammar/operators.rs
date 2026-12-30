use super::{N, one, parse};

#[test]
fn limits_require_an_operator() {
    for input in [r"x\limits", r"3\nolimits_2^2", r"\limits", r"{x}\limits"] {
        let err = parse(input).unwrap_err();
        assert!(err.contains("operator"), "{input}: {err}");
    }
}

#[test]
fn operator_controls_survive_scripts() {
    for op in [
        r"\sum",
        r"\int",
        r"\operatorname{rank}",
        r"\operatorname*{argmax}",
        r"\mathop{f}",
    ] {
        for (suffix, expected) in [
            (r"\limits", true),
            (r"\nolimits", false),
            (r"\limits\nolimits", false),
        ] {
            let N::SupSub {
                base: Some(base),
                sup: Some(_),
                sub: Some(_),
                ..
            } = one(&format!("{op}{suffix}_i^n"))
            else {
                panic!("{op}")
            };
            match *base {
                N::Op { limits, .. } | N::OperatorName { limits, .. } => {
                    assert_eq!(limits, expected, "{op}{suffix}")
                }
                _ => panic!("{base:?}"),
            }
        }
    }
}

#[test]
fn unicode_operators_match_named_forms() {
    for (glyph, name) in [
        ("∑", "sum"),
        ("∏", "prod"),
        ("∐", "coprod"),
        ("⋃", "bigcup"),
        ("⋂", "bigcap"),
        ("⋀", "bigwedge"),
        ("⋁", "bigvee"),
        ("⨀", "bigodot"),
        ("⨁", "bigoplus"),
        ("⨂", "bigotimes"),
        ("⨄", "biguplus"),
        ("⨆", "bigsqcup"),
        ("∫", "int"),
        ("∬", "iint"),
        ("∭", "iiint"),
        ("∮", "oint"),
        ("∯", "oiint"),
        ("∰", "oiiint"),
    ] {
        let command = format!(r"\{name}");
        for s in [glyph, &command] {
            let N::Op {
                name: Some(actual),
                symbol: true,
                ..
            } = one(s)
            else {
                panic!("{s}")
            };
            assert_eq!(actual, command);
        }
    }
}

#[test]
fn shifted_symbols_keep_their_spacing_class() {
    for (input, class) in [
        (r"\overset{x}{+}", "mbin"),
        (r"\underset{x}{=}", "mrel"),
        (r"\overset{x}{(}", "mord"),
        (r"\stackrel{x}{a}", "mrel"),
        (r"\pmb{+}", "mbin"),
        (r"\pmb{=}", "mrel"),
    ] {
        let (N::MClass { mclass, .. } | N::Pmb { mclass, .. }) = one(input) else {
            panic!("{input}")
        };
        assert_eq!(mclass, class);
    }
}

#[test]
fn bold_symbols_inherit_binary_and_relation_spacing() {
    for name in ["bm", "boldsymbol"] {
        for (symbol, class, single) in [
            ("+", "mbin", true),
            (r"\times", "mbin", true),
            ("≤", "mrel", true),
            ("=", "mrel", true),
            ("x", "mord", true),
            ("xy", "mord", false),
            (r"\frac12", "mord", false),
        ] {
            let input = format!(r"\{name}{{{symbol}}}");
            let N::MClass {
                mclass,
                is_character_box,
                body,
                ..
            } = one(&input)
            else {
                panic!()
            };
            assert_eq!(mclass, class, "{input}");
            assert_eq!(is_character_box, single, "{input}");
            assert!(matches!(body.as_slice(), [N::Font {font,..}] if font == "boldsymbol"));
        }
    }
}

#[test]
fn macro_operators_retain_their_name_spacing_and_script_controls() {
    for (name, left, right) in [
        ("argmin", "arg", "min"),
        ("argmax", "arg", "max"),
        ("limsup", "lim", "sup"),
        ("liminf", "lim", "inf"),
        ("injlim", "inj", "lim"),
        ("projlim", "proj", "lim"),
    ] {
        for (control, limits) in [(r"\limits", true), (r"\nolimits", false)] {
            let input = format!(r"\{name}_i{control}^n");
            let N::SupSub {
                base: Some(base),
                sub: Some(sub),
                sup: Some(sup),
                ..
            } = one(&input)
            else {
                panic!("{input}")
            };
            assert_eq!(sub.symbol_text(), Some("i"));
            assert_eq!(sup.symbol_text(), Some("n"));
            let N::OperatorName {
                body,
                limits: actual,
                ..
            } = *base
            else {
                panic!()
            };
            assert_eq!(actual, limits, "{input}");
            assert_eq!(body.len(), left.len() + 1 + right.len());
            assert!(
                matches!(&body[left.len()],N::Kern{dimension,..} if dimension.unit=="mu" && dimension.number==3.)
            );
            assert_eq!(
                body.iter().filter_map(N::symbol_text).collect::<String>(),
                name
            );
        }
    }
}
