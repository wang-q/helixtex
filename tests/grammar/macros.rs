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
