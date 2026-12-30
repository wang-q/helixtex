use super::{N, one, parse};

#[test]
fn scripts_and_primes() {
    for (input, msg) in [
        ("x^a^b", "superscript"),
        ("x^a'", "superscript"),
        ("x_a_b", "subscript"),
        ("x^a²", "superscript"),
        ("x_i₀", "subscript"),
        ("x²^a", "superscript"),
        ("x₁_i", "subscript"),
        ("x^", "Expected group"),
        ("x_", "Expected group"),
    ] {
        let err = parse(input).unwrap_err();
        assert!(err.contains(msg), "{input}: {err}");
    }
    let N::SupSub {
        sup: Some(sup),
        sub: Some(sub),
        ..
    } = one("f''^2_i")
    else {
        panic!()
    };
    assert_eq!(sub.symbol_text(), Some("i"));
    let group = N::ord_argument(*sup);
    assert_eq!(
        group
            .iter()
            .map(|n| n.symbol_text().unwrap())
            .collect::<Vec<_>>(),
        [r"\prime", r"\prime", "2"]
    );
}

#[test]
fn malformed_arguments() {
    for bad in [
        r"\hline",
        r"\hdashline",
        r"\sqrt[3",
        r"\frac{x}",
        r"\frac}",
        r"\Braket}",
        r"\Set{x",
        r"\genfrac{}{}{2zz}{}ab",
        r"x\above{.pt}y",
        r"x\above ay",
        r"\begin{matrix}x\\[1zz]y\end{matrix}",
        r"\left{x}y\right)",
        r"\left(x\right{y}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn indexed_radicals_and_arrows_keep_optional_arguments() {
    let N::Sqrt {
        index: Some(index), ..
    } = one(r"\sqrt[3]{x}")
    else {
        panic!()
    };
    assert_eq!(N::ord_argument(*index)[0].symbol_text(), Some("3"));
    let N::XArrow {
        below: Some(below),
        body,
        ..
    } = one(r"\xrightarrow[i]{j}")
    else {
        panic!()
    };
    assert_eq!(N::ord_argument(*below)[0].symbol_text(), Some("i"));
    assert_eq!(N::ord_argument(*body)[0].symbol_text(), Some("j"));
}

#[test]
fn grouping_and_script_order_preserve_argument_ownership() {
    for atom in [
        "a",
        r"\alpha",
        r"\sqrt{x}",
        r"\frac{1}{n}",
        r"\left(x+y\right)",
    ] {
        for (sup, sub) in [("2", "i"), ("m", "n")] {
            for suffix in [format!("^{sup}_{sub}"), format!("_{sub}^{sup}")] {
                let input = format!("{atom}{suffix}+b");
                let nodes = parse(&input).unwrap();
                let [
                    N::SupSub {
                        base: Some(base),
                        sup: Some(power),
                        sub: Some(index),
                        ..
                    },
                    plus,
                    b,
                ] = nodes.as_slice()
                else {
                    panic!("{input}")
                };
                assert_eq!(base.type_name(), one(atom).type_name());
                assert_eq!(power.symbol_text(), Some(sup));
                assert_eq!(index.symbol_text(), Some(sub));
                assert_eq!(plus.symbol_text(), Some("+"));
                assert_eq!(b.symbol_text(), Some("b"));
            }
        }
    }
}

#[test]
fn real_formulas_have_expected_top_level_structure() {
    for (input, expected) in [
        (
            r"\int_0^\infty e^{-x}\,dx=1",
            &[
                "supsub", "supsub", "kern", "mathord", "mathord", "atom", "textord",
            ][..],
        ),
        (
            r"\sum_{k=0}^n \binom{n}{k} x^k=(1+x)^n",
            &[
                "supsub", "genfrac", "supsub", "atom", "atom", "textord", "atom", "mathord",
                "supsub",
            ],
        ),
        (r"\displaystyle a\over b", &["genfrac"]),
        (r"\Braket{x|\Braket{a|b}|y}", &["leftright"]),
        (r"\begin{matrix}{x\\[2pt]y}&z\\ w&u\end{matrix}", &["array"]),
    ] {
        let nodes = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
        assert_eq!(
            nodes.iter().map(N::type_name).collect::<Vec<_>>(),
            expected,
            "{input}"
        );
    }
}

#[test]
fn numeric_and_group_errors() {
    for bad in [
        r"x\above{NaNpt}y",
        r"x\above{infpt}y",
        r"\sqrt",
        r"x^\left(y\right)",
        r"\left(",
        r"\begin{matrix}x}\end{matrix}",
        "\\",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}
