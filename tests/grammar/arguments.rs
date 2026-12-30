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

#[test]
fn scripts_follow_complete_unbraced_arguments() {
    for input in [
        r"\sqrt^23",
        r"\frac^234",
        r"\frac2^34",
        r"\frac2_34",
        r"\sqrt[3]^24",
    ] {
        assert!(parse(input).is_err(), "{input}");
    }
    for input in [r"\frac23^4", r"\sqrt\frac23^4", r"\sqrt[3]2^4"] {
        let N::SupSub {
            base: Some(base),
            sup: Some(power),
            ..
        } = one(input)
        else {
            panic!("{input}")
        };
        assert_eq!(power.symbol_text(), Some("4"));
        let fraction = match *base {
            N::Sqrt { body, .. } => N::ord_argument(*body).pop().unwrap(),
            other => other,
        };
        if input.contains("frac") {
            let N::GenFrac { numer, denom, .. } = fraction else {
                panic!("{input}")
            };
            assert_eq!(N::ord_argument(*numer)[0].symbol_text(), Some("2"));
            assert_eq!(N::ord_argument(*denom)[0].symbol_text(), Some("3"));
        } else {
            assert_eq!(fraction.symbol_text(), Some("2"));
        }
    }
}

#[test]
fn mixed_nesting_shares_a_depth_budget_but_siblings_do_not() {
    let nested = |n| {
        format!(
            "{}{}x{}{}",
            "{".repeat(n),
            r"\left(".repeat(16),
            r"\right)".repeat(16),
            "}".repeat(n)
        )
    };
    let at_limit = nested(16);
    assert_eq!(parse(&at_limit.repeat(2)).unwrap().len(), 2);
    assert!(parse(&nested(17)).unwrap_err().contains("Recursion limit"));
}

#[test]
fn prime_runs_stay_with_the_base_on_either_side_of_a_subscript() {
    for input in ["f_i'''", "f'''_i"] {
        let N::SupSub {
            base: Some(base),
            sub: Some(sub),
            sup: Some(sup),
            ..
        } = one(input)
        else {
            panic!()
        };
        assert_eq!(base.symbol_text(), Some("f"));
        assert_eq!(sub.symbol_text(), Some("i"));
        let primes = N::ord_argument(*sup);
        assert_eq!(primes.len(), 3);
        assert!(primes.iter().all(|p| p.symbol_text() == Some(r"\prime")));
    }
}

#[test]
fn optional_arguments_do_not_merge_adjacent_groups() {
    for input in [
        r"\sqrt[{i}{j}]x",
        r"\xrightarrow[{i}{j}]x",
        r"\sqrt[{i]}{j}]x",
    ] {
        let index = match one(input) {
            N::Sqrt {
                index: Some(index), ..
            }
            | N::XArrow {
                below: Some(index), ..
            } => index,
            _ => panic!("{input}"),
        };
        let groups = N::ord_argument(*index);
        let [
            N::OrdGroup { body: first, .. },
            N::OrdGroup { body: second, .. },
        ] = groups.as_slice()
        else {
            panic!("{groups:?}")
        };
        assert_eq!(first[0].symbol_text(), Some("i"));
        assert_eq!(first.len(), if input.contains("i]") { 2 } else { 1 });
        assert_eq!(second[0].symbol_text(), Some("j"));
    }
}

#[test]
fn mathchoice_keeps_all_four_branches_and_the_outer_script() {
    let N::SupSub {
        base: Some(base),
        sub: Some(sub),
        ..
    } = one(r"\mathchoice{\frac12}{\sqrt[3]x}{\R}{a\over b}_i")
    else {
        panic!()
    };
    assert_eq!(sub.symbol_text(), Some("i"));
    let N::MathChoice {
        display,
        text,
        script,
        scriptscript,
        ..
    } = *base
    else {
        panic!()
    };
    assert!(
        matches!(display.as_slice(),[N::GenFrac {numer,..}] if matches!(numer.as_ref(),N::OrdGroup{body,..} if body[0].symbol_text()==Some("1")))
    );
    assert!(matches!(text.as_slice(), [N::Sqrt { index: Some(_), .. }]));
    assert!(matches!(script.as_slice(),[N::Font {font,..}] if font=="mathbb"));
    assert!(
        matches!(scriptscript.as_slice(),[N::GenFrac {denom,..}] if matches!(denom.as_ref(),N::OrdGroup{body,..} if body[0].symbol_text()==Some("b")))
    );
    for branch in 0..4 {
        let mut args = ["{x}"; 4];
        args[branch] = r"{x_i_j}";
        let input = format!(r"\mathchoice{}", args.concat());
        assert!(
            parse(&input).unwrap_err().contains("Double subscript"),
            "{input}"
        );
    }
}

#[test]
fn optional_and_required_arguments_have_independent_depth_budgets_after_return() {
    let group = |n| format!("{}x{}", "{".repeat(n), "}".repeat(n));
    for name in ["sqrt", "xrightarrow", "xleftarrow"] {
        let nested = group(30);
        let input = format!(r"\{name}[{nested}]{{{nested}}}");
        assert!(parse(&input).is_ok(), "{input}");
        for input in [
            format!(r"\{name}[{}]x", group(35)),
            format!(r"\{name}[i]{{{}}}", group(35)),
        ] {
            assert!(
                parse(&input).unwrap_err().contains("Recursion limit"),
                "{input}"
            );
        }
    }
}

#[test]
fn missing_arguments_cannot_consume_group_or_cell_boundaries() {
    for input in [
        r"\sqrt}",
        "x^}",
        "x_}",
        r"\mathord}",
        r"\sqrt&",
        r"\begin{matrix}x^&y\end{matrix}",
    ] {
        let pos = input.find('&').or_else(|| input.find('}')).unwrap();
        let err = parse(input).expect_err(input);
        assert!(err.contains(&format!("position {pos}:")), "{input}: {err}");
    }
    for input in [r"\sqrt\}", r"x^\}", r"x_\&", r"\mathord\&"] {
        assert!(parse(input).is_ok(), "{input}");
    }
}
