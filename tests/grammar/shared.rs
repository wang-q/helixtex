use super::{N, parse};
use helixtex::{Mode, fragment::Part, parse_fragment};
use std::collections::BTreeSet;

#[test]
fn shared_reference_inputs_match_the_math_subset() {
    let mut seen = BTreeSet::new();
    for row in include_str!("shared.tsv").lines() {
        let mut fields = row.split('\t');
        let expected = fields.next().unwrap();
        let projects = fields.next().unwrap();
        let source = fields.next().unwrap();
        assert!(fields.next().is_none(), "{row}");
        assert!(seen.insert(source), "Duplicate formula: {source}");
        assert!(
            projects.split(',').collect::<BTreeSet<_>>().len() >= 2,
            "{row}"
        );
        let input = source
            .replace("␀", "")
            .replace('␊', "\n")
            .replace('␉', "\t");
        let result = parse(&input);
        let bare = parse_fragment(&input, Mode::Math);
        if let Some(reason) = expected.strip_prefix('!') {
            let error = result.expect_err(row);
            assert!(error.contains(reason), "{row}: {error}");
            let detail = bare.expect_err(row);
            assert!(detail.to_string().contains(reason), "{row}: {detail}");
        } else {
            let nodes = result.unwrap_or_else(|error| panic!("{row}: {error}"));
            let shape = nodes.iter().map(N::type_name).collect::<Vec<_>>().join(",");
            let check = |fragment: helixtex::fragment::Fragment| {
                let [Part::Math { body, .. }] = fragment.parts() else {
                    panic!("{row}: {fragment:?}")
                };
                assert!(
                    nodes
                        .iter()
                        .map(N::type_name)
                        .eq(body.iter().map(N::type_name)),
                    "{row}"
                );
            };
            check(bare.expect(row));
            // A literal dollar is itself a delimiter. A final comment must
            // end before the closing delimiter can be read.
            if !nodes.is_empty() && !input.contains('$') {
                let wrapped = format!("${input}\n$");
                check(parse_fragment(&wrapped, Mode::Text).expect(row));
            }
            assert_eq!(
                if nodes.is_empty() { "empty" } else { &shape },
                expected,
                "{row}"
            );
        }
    }
    assert!(!seen.is_empty());
}

// Both texmath and tex2math check the grouping inside the quadratic formula.
#[test]
fn quadratic_formula_keeps_the_discriminant_under_the_radical() {
    for input in [
        r"x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}",
        r"x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}",
    ] {
        let nodes = parse(input).unwrap();
        let [x, equal, N::GenFrac { numer, denom, .. }] = nodes.as_slice() else {
            panic!("{input}")
        };
        assert_eq!(
            (x.symbol_text(), equal.symbol_text()),
            (Some("x"), Some("="))
        );
        let top = N::ord_argument(*numer.clone());
        let [
            minus,
            b,
            pm,
            N::Sqrt {
                body, index: None, ..
            },
        ] = top.as_slice()
        else {
            panic!("{top:?}")
        };
        assert_eq!(
            [minus, b, pm].map(N::symbol_text),
            [Some("-"), Some("b"), Some(r"\pm")]
        );
        let inner = N::ord_argument(*body.clone());
        let [
            N::SupSub {
                base: Some(base),
                sup: Some(power),
                ..
            },
            minus,
            four,
            a,
            c,
        ] = inner.as_slice()
        else {
            panic!("{inner:?}")
        };
        assert_eq!(base.symbol_text(), Some("b"));
        assert_eq!(power.symbol_text(), Some("2"));
        assert_eq!(
            [minus, four, a, c].map(N::symbol_text),
            [Some("-"), Some("4"), Some("a"), Some("c")]
        );
        assert_eq!(
            N::ord_argument(*denom.clone())
                .iter()
                .filter_map(N::symbol_text)
                .collect::<String>(),
            "2a"
        );
    }
}

#[test]
fn shared_empty_fraction_sides_are_not_missing_arguments() {
    for (input, above, below) in [
        (r"1 \over", "1", ""),
        (r"\over x", "", "x"),
        (r"\frac{}{}", "", ""),
        (r"\frac12", "1", "2"),
        (r"\frac ab", "a", "b"),
    ] {
        let N::GenFrac { numer, denom, .. } = super::one(input) else {
            panic!("{input}")
        };
        for (side, want) in [(numer, above), (denom, below)] {
            let parts = N::ord_argument(*side);
            assert_eq!(parts.len(), want.len(), "{input}");
            assert_eq!(
                parts.iter().filter_map(N::symbol_text).collect::<String>(),
                want
            );
        }
    }
}

#[test]
fn space_after_matrix_break_preserves_a_bracketed_cell() {
    for input in [
        r"\begin{matrix}a&b\\ [c]&d\end{matrix}",
        r"\begin{aligned}[a]&[b]\\ [c]&[d]\end{aligned}",
    ] {
        let N::Array { body, row_gaps, .. } = super::one(input) else {
            panic!()
        };
        assert_eq!(body.len(), 2);
        assert!(matches!(row_gaps.as_slice(), [None]));
        let N::Styling { body, .. } = &body[1][0] else {
            panic!()
        };
        let [N::OrdGroup { body, .. }] = body.as_slice() else {
            panic!()
        };
        assert_eq!(
            body.iter().filter_map(N::symbol_text).collect::<String>(),
            "[c]"
        );
    }
}

#[test]
fn shared_limit_controls_bind_before_or_after_scripts() {
    for (input, expected) in [
        (r"\int_2^2\limits", true),
        (r"\int\nolimits\limits_2^2", true),
        (r"\sum\nolimits_{i=0}^{n}", false),
    ] {
        let N::SupSub {
            base: Some(base),
            sup: Some(_),
            sub: Some(_),
            ..
        } = super::one(input)
        else {
            panic!("{input}")
        };
        assert!(
            matches!(*base,N::Op{limits,..} if limits==expected),
            "{input}"
        );
    }
}
