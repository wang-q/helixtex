use super::{N, one, parse};

#[test]
fn aligned_pairs_and_row_gaps() {
    let N::Array {
        body,
        cols: Some(cols),
        row_gaps,
        ..
    } = one(r"\begin{aligned}a&=b&c&=d\\[2pt]e&=f\end{aligned}")
    else {
        panic!()
    };
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [4, 2]);
    assert_eq!(
        cols.iter()
            .map(|c| c.align.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["r", "l", "r", "l"]
    );
    assert_eq!(cols[2].pregap, Some(1.0));
    assert_eq!(row_gaps[0].as_ref().unwrap().number, 2.0);
    let N::Array {
        hlines_before_row, ..
    } = one(r"\begin{smallmatrix}\hline a\\\hdashline b\\\end{smallmatrix}")
    else {
        panic!()
    };
    assert_eq!(hlines_before_row[0], [false]);
    assert_eq!(hlines_before_row[1], [true]);
}

#[test]
fn environment_errors() {
    for (input, reason) in [
        (r"\begin x", "name"),
        (r"\begin{document}", "not supported"),
        (r"\begin{matrix}", "Unclosed"),
        (r"\begin{cases}x\end{aligned}", "Mismatched"),
        (r"\begin{matrix*}[d]x\end{matrix*}", "Expected l"),
        (r"\begin{matrix*}[lr]x\end{matrix*}", "Expected ]"),
        (r"x\\y", "line breaks"),
        (r"x\cr y", "line breaks"),
    ] {
        let err = parse(input).unwrap_err();
        assert!(err.contains(reason), "{input}: {err}");
    }
}

#[test]
fn matrix_fences_and_column_alignment() {
    for (env, l, r) in [
        ("pmatrix", "(", ")"),
        ("bmatrix", "[", "]"),
        ("Bmatrix", r"\{", r"\}"),
        ("vmatrix", "|", "|"),
        ("Vmatrix", r"\Vert", r"\Vert"),
        ("cases", r"\{", "."),
    ] {
        for (star, option, align) in [("", "", "c"), ("*", "[r]", "r"), ("*", "[l]", "l")] {
            if env == "cases" && !star.is_empty() {
                continue;
            }
            let input = format!(r"\begin{{{env}{star}}}{option}x&y\\z&w\end{{{env}{star}}}");
            let N::LeftRight {
                left, right, body, ..
            } = one(&input)
            else {
                panic!("{env}")
            };
            assert_eq!((left.as_str(), right.as_str()), (l, r));
            let [
                N::Array {
                    cols: Some(cols),
                    body,
                    ..
                },
            ] = body.as_slice()
            else {
                panic!("{env}")
            };
            assert_eq!(body.len(), 2);
            assert_eq!(cols.len(), 2);
            for col in cols {
                assert_eq!(
                    col.align.as_deref(),
                    Some(if env == "cases" { "l" } else { align })
                );
            }
        }
    }
}

#[test]
fn substack_accepts_rows_only_inside_its_argument() {
    let N::SupSub { sub: Some(sub), .. } = one(r"\sum_{\substack{i=1\\j=2}}") else {
        panic!()
    };
    let nodes = N::ord_argument(*sub);
    let [
        N::Array {
            body,
            cols: Some(cols),
            ..
        },
    ] = nodes.as_slice()
    else {
        panic!("{nodes:?}")
    };
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1]);
    assert_eq!(cols[0].align.as_deref(), Some("c"));
    for input in [
        r"\substack{x\\y}\\z",
        r"x\\\substack{y\\z}",
        r"\frac{x\\y}{z}",
        r"\substack{x&y}",
        r"\begin{subarray}x\\y\end{subarray}",
    ] {
        assert!(parse(input).is_err(), "{input}");
    }
}

#[test]
fn nested_row_contexts_restore_their_own_boundaries() {
    let valid = r"\begin{aligned}x&=\sum_{\substack{i\\j}} a_{ij}\\y&=\begin{matrix}u\\v\end{matrix}\end{aligned}";
    let N::Array { body, .. } = one(valid) else {
        panic!()
    };
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
    for bad in [
        r"\substack{x\\y}\end{matrix}",
        r"\begin{matrix}\substack{x\end{matrix}}",
        r"\begin{matrix}x\end{matrix}\\",
        r"\substack{i\\j&k}",
        r"\end{matrix}",
        r"\substack{\begin{matrix}x}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    for (open, close) in [(r"\substack{", "}"), (r"\begin{matrix}", r"\end{matrix}")] {
        let nested = format!("{}x{}", open.repeat(40), close.repeat(40));
        assert!(parse(&nested).unwrap_err().contains("Recursion limit"));
    }
}

#[test]
fn empty_final_cells_preserve_the_entire_row() {
    for env in ["matrix", "matrix*", "aligned", "cases", "smallmatrix"] {
        for (last, widths) in [
            ("z&", &[1, 2][..]),
            ("&", &[1, 2]),
            ("&z", &[1, 2]),
            ("", &[1]),
        ] {
            let input = format!(r"\begin{{{env}}}a\\[2pt]{last}\end{{{env}}}");
            let array = match one(&input) {
                N::LeftRight { mut body, .. } => body.pop().unwrap(),
                node => node,
            };
            let N::Array {
                body,
                cols,
                row_gaps,
                hlines_before_row,
                ..
            } = array
            else {
                panic!("{input}")
            };
            assert_eq!(
                body.iter().map(Vec::len).collect::<Vec<_>>(),
                widths,
                "{input}"
            );
            if let Some(cols) = cols {
                assert_eq!(
                    cols.len(),
                    if env == "cases" {
                        2
                    } else {
                        *widths.iter().max().unwrap()
                    },
                    "{input}"
                );
            }
            assert_eq!(hlines_before_row.len(), body.len() + 1);
            assert_eq!(row_gaps[0].as_ref().unwrap().number, 2.);
            for (cell, expected) in body
                .iter()
                .flatten()
                .zip(["a"].into_iter().chain(last.split('&')))
            {
                let N::Styling { body, .. } = cell else {
                    panic!()
                };
                let [N::OrdGroup { body, .. }] = body.as_slice() else {
                    panic!()
                };
                assert_eq!(
                    body.iter().filter_map(N::symbol_text).collect::<String>(),
                    expected,
                    "{input}"
                );
            }
        }
    }
}

#[test]
fn explicit_empty_rows_survive_a_final_break() {
    for input in [
        r"\begin{matrix}a\\\\{}\\\end{matrix}",
        r"\begin{smallmatrix}a\\\\{}\\\end{smallmatrix}",
        r"\substack{a\\\\{}\\}",
    ] {
        let N::Array { body, .. } = one(input) else {
            panic!()
        };
        assert_eq!(body.len(), 3, "{input}");
    }
}

#[test]
fn nested_arrays_keep_rules_gaps_and_alignment_local() {
    let input = "\\begin{matrix*}[r]\\hline a&\\begin{matrix*}[l]b\\\\[3pt]\\hdashline c\\end{matrix*}\\\\[1pt]% ignored\n\\hline% comment\n\\hdashline d&e\\end{matrix*}";
    let N::Array {
        body,
        cols: Some(cols),
        row_gaps,
        hlines_before_row,
        ..
    } = one(input)
    else {
        panic!()
    };
    assert_eq!(hlines_before_row, [vec![false], vec![false, true], vec![]]);
    assert_eq!(row_gaps.len(), 1);
    assert_eq!(row_gaps[0].as_ref().unwrap().number, 1.);
    assert!(cols.iter().all(|c| c.align.as_deref() == Some("r")));
    let N::Styling { body, .. } = &body[0][1] else {
        panic!()
    };
    let N::OrdGroup { body, .. } = &body[0] else {
        panic!()
    };
    let [
        N::Array {
            cols: Some(cols),
            row_gaps,
            hlines_before_row,
            ..
        },
    ] = body.as_slice()
    else {
        panic!()
    };
    assert_eq!(hlines_before_row.as_slice(), [vec![], vec![true], vec![]]);
    assert_eq!(cols[0].align.as_deref(), Some("l"));
    assert_eq!(row_gaps[0].as_ref().unwrap().number, 3.);
}
