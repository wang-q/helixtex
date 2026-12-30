use super::{N, one, parse};

#[test]
fn resource_limits_apply_to_expanded_work() {
    for (prefix, end) in [
        (r"\sqrt{", "}"),
        (r"\frac{", "}{1}"),
        ("x^{", "}"),
        (r"\left(", r"\right)"),
    ] {
        let input = format!("{}x{}", prefix.repeat(100), end.repeat(100));
        assert!(
            parse(&input).unwrap_err().contains("Recursion limit"),
            "{prefix}"
        );
    }
    let bold = |n| format!("{}x{}", r"\pmb{".repeat(n), "}".repeat(n));
    parse(&bold(15)).unwrap();
    assert!(parse(&bold(16)).unwrap_err().contains("resource limit"));
}

#[test]
fn contextual_dots_choose_the_same_nodes_as_explicit_forms() {
    for (suffix, kind) in [
        (",", "dotsc"),
        ("+", "dotsb"),
        (r"\times", "dotsb"),
        (r"\int", "dotsi"),
        (")", "dotso"),
        ("x", "dotso"),
    ] {
        let shape = |name: &str| {
            parse(&format!(r"\{name} {suffix}"))
                .unwrap()
                .into_iter()
                .map(|n| (n.type_name(), n.symbol_text().map(str::to_owned)))
                .collect::<Vec<_>>()
        };
        assert_eq!(shape("dots"), shape(kind), "{suffix}");
    }
    assert!(
        parse(&r"\dots".repeat(33))
            .unwrap_err()
            .contains("Recursion limit")
    );
}

#[test]
fn braket_respects_groups_and_double_bars() {
    let N::LeftRight { body, .. } = one(r"\Braket{x|{a|b}||y}") else {
        panic!()
    };
    assert_eq!(
        body.iter()
            .filter(|n| matches!(n, N::Middle { .. }))
            .count(),
        2,
        "{body:?}"
    );
    let N::LeftRight { body, .. } = one(r"\Set{x|y|z}") else {
        panic!()
    };
    assert_eq!(
        body.iter()
            .filter(|n| matches!(n, N::Middle { .. }))
            .count(),
        1
    );
}

#[test]
fn expansion_count_is_per_formula() {
    let formula = |n| r"\operatorname{f}".repeat(n);
    assert_eq!(parse(&formula(1000)).unwrap().len(), 1000);
    assert!(
        parse(&formula(1001))
            .unwrap_err()
            .contains("Too many expansions")
    );
    assert!(matches!(one(r"\operatorname{f}"), N::OperatorName { .. }));
}

#[test]
fn double_bar_spellings_have_the_same_separator_scope() {
    for double in ["||", r"\|"] {
        for (command, expected) in [("Set", &[r"\Vert"][..]), ("Braket", &[r"\Vert", r"\vert"])] {
            let input = format!(r"\{command}{{{{a|b}}{double}c|d}}");
            let N::LeftRight { body, .. } = one(&input) else {
                panic!()
            };
            let separators: Vec<_> = body
                .iter()
                .filter_map(|node| match node {
                    N::Middle { delim, .. } => Some(delim.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(separators, expected, "{input}");
        }
    }
}

#[test]
fn lowercase_set_replaces_only_the_first_literal_bar() {
    for (input, expected) in [
        (r"\set{x||y|z}", [r"\mid", "|", "|"]),
        (r"\set{x\|y|z|}", [r"\|", r"\mid", "|"]),
    ] {
        let nodes = parse(input).unwrap();
        let bars: Vec<_> = nodes
            .iter()
            .filter_map(N::symbol_text)
            .filter(|s| matches!(*s, r"\mid" | "|" | r"\|"))
            .collect();
        assert_eq!(bars, expected, "{input}");
    }
}

#[test]
fn dots_classify_unicode_and_named_operators_identically() {
    for (glyph, name) in [
        ("∑", "sum"),
        ("∏", "prod"),
        ("⋃", "bigcup"),
        ("∫", "int"),
        ("∬", "iint"),
        ("∭", "iiint"),
        ("∮", "oint"),
        ("∯", "oiint"),
        ("∰", "oiiint"),
    ] {
        let expected = if name.ends_with("int") {
            r"\dotsi"
        } else {
            r"\dotsb"
        };
        for op in [glyph.to_string(), format!(r"\{name}")] {
            let input = format!(r"\dots {op}_i");
            let actual = parse(&input).unwrap();
            let want = parse(&format!("{expected} {op}_i")).unwrap();
            assert_eq!(actual.len(), want.len(), "{input}");
            for (a, b) in actual.iter().zip(want.iter()) {
                assert_eq!(
                    (a.type_name(), a.symbol_text()),
                    (b.type_name(), b.symbol_text()),
                    "{input}"
                );
            }
            assert!(
                matches!(actual.last(),Some(N::SupSub {sub:Some(s),..}) if s.symbol_text()==Some("i"))
            );
        }
    }
}

#[test]
fn leftscripts_copies_keep_their_own_source_ranges() {
    fn collect(node: &N, spans: &mut Vec<(String, usize, usize)>) {
        match node {
            N::OrdGroup { body, .. } | N::Phantom { body, .. } => {
                for child in body {
                    collect(child, spans);
                }
            }
            N::Lap { body, .. } | N::Smash { body, .. } => collect(body, spans),
            N::MathOrd {
                text,
                loc: Some(loc),
                ..
            } => spans.push((text.clone(), loc.start, loc.end)),
            N::VPhantom { .. } => (),
            _ => panic!("{node:?}"),
        }
    }
    let input = r"  \leftscripts{α}{β}X";
    let nodes = parse(input).unwrap();
    let [reserved, visible, x] = nodes.as_slice() else {
        panic!()
    };
    assert_eq!(x.symbol_text(), Some("X"));
    for pair in [reserved, visible] {
        let N::SupSub {
            sup: Some(sup),
            sub: Some(sub),
            ..
        } = pair
        else {
            panic!()
        };
        for (script, want) in [(sup, "α"), (sub, "β")] {
            let mut spans = Vec::new();
            collect(script, &mut spans);
            let start = input.find(want).unwrap();
            assert_eq!(spans, [(want.to_owned(), start, start + want.len())]);
        }
    }
}

#[test]
fn truncated_macro_arguments_do_not_consume_outer_tokens() {
    for incomplete in [
        r"\leftscripts{i}",
        r"\Braket",
        r"\Set",
        r"\operatorname*",
        r"\frac{1}",
        r"\sqrt[3]",
    ] {
        for (prefix, suffix) in [
            (r"\frac{", "}{y}"),
            (r"\sqrt[", "]x"),
            (r"\xrightarrow{", "}+z"),
            (r"\substack{", "}+w"),
        ] {
            let input = format!("{prefix}{incomplete}{suffix}");
            assert!(parse(&input).is_err(), "{input}");
        }
    }
}
