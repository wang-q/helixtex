use super::{N, one, parse};
use helixtex::parse_node::{AlignType, StyleStr};

#[test]
fn array_uses_explicit_columns_and_preserves_empty_cells() {
    let input = r"\begin{array}{ | l || c r | }
        \hline x&2&3\\[2pt] \hline\hline
        y&\\ z\\ \hline
        \end{array}";
    let N::Array {
        cols: Some(cols),
        body,
        hskip_before_and_after,
        row_gaps,
        hlines_before_row,
        ..
    } = one(input)
    else {
        panic!()
    };
    assert_eq!(hskip_before_and_after, Some(true));
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2, 1]);
    assert_eq!(
        hlines_before_row,
        [vec![false], vec![false; 2], vec![], vec![false]]
    );
    assert_eq!(row_gaps[0].as_ref().unwrap().number, 2.);
    assert_eq!(cols.len(), 7);
    for (col, token) in cols.iter().zip(["|", "l", "|", "|", "c", "r", "|"]) {
        assert_eq!(col.align.as_deref(), Some(token));
        assert_eq!(matches!(col.align_type, AlignType::Separator), token == "|");
    }
    for cell in body.iter().flatten() {
        assert!(matches!(
            cell,
            N::Styling {
                style: StyleStr::Text,
                ..
            }
        ));
    }
}

#[test]
fn explicit_empty_rows_and_rules_keep_their_indices() {
    for (rows, lengths, rules) in [
        ("", vec![], vec![vec![]]),
        (r"\hline", vec![], vec![vec![false]]),
        (r"&", vec![2], vec![vec![], vec![]]),
        (r"\\&\\", vec![1, 2], vec![vec![], vec![], vec![]]),
        (
            r"1\\\hline\hdashline",
            vec![1],
            vec![vec![], vec![false, true]],
        ),
    ] {
        let source = format!(r"\begin{{array}}{{rl}}{rows}\end{{array}}");
        let N::Array {
            body,
            hlines_before_row,
            ..
        } = one(&source)
        else {
            panic!()
        };
        assert_eq!(
            body.iter().map(Vec::len).collect::<Vec<_>>(),
            lengths,
            "{source}"
        );
        assert_eq!(hlines_before_row, rules, "{source}");
    }
}

#[test]
fn comments_and_brackets_do_not_create_an_extra_row_gap() {
    let input = r"\begin{array}{ r % ignored
        | l }
        x&1\\[-2pt] % before the rule
        \hline y&2\\ [z]&3
        \end{array}";
    let N::Array {
        cols: Some(cols),
        body,
        row_gaps,
        hlines_before_row,
        ..
    } = one(input)
    else {
        panic!()
    };
    assert_eq!(cols.len(), 3);
    assert_eq!(body.len(), 3);
    assert_eq!(row_gaps.len(), 2);
    assert_eq!(row_gaps[0].as_ref().unwrap().number, -2.);
    assert!(row_gaps[1].is_none());
    assert_eq!(hlines_before_row[1], [false]);
}

#[test]
fn array_column_limits_are_local_to_each_environment() {
    for source in [
        r"\begin{array}r1\\20\end{array}",
        r"\begin{array}{rl}x&\begin{array}{lcr}1&2&3\end{array}\\&\end{array}",
        r"\begin{matrix}\begin{array}{c}x\end{array}&y\end{matrix}",
        r"\begin{array}{c}\begin{matrix}1&2\\3&4\end{matrix}\end{array}",
    ] {
        assert!(matches!(one(source), N::Array { .. }), "{source}");
    }
    let source = r"$α+\begin{array}{l|c}a&b\\c&d&\end{array}$";
    let err = parse(source).unwrap_err();
    assert!(err.contains("Too many columns"), "{err}");
    assert!(
        err.contains(&format!("position {}:", source.rfind('&').unwrap())),
        "{err}"
    );
}

#[test]
fn invalid_preambles_report_the_original_token() {
    for bad in ["x", ":", "1", "p{1cm}", "@{}", "*{2}{c}", r"\alpha", "{r}"] {
        let prefix = r"  $α+\begin{array}{l | ";
        let source = format!(r"{prefix}{bad}}}a\end{{array}}$");
        let err = parse(&source).unwrap_err();
        assert!(
            err.contains("array column") && err.contains(&format!("position {}:", prefix.len())),
            "{source}: {err}"
        );
    }
    for bad in [
        r"\begin{array}{}x\end{array}",
        r"\begin{array}{ || }x\end{array}",
        r"\begin{array}{r}x&\end{array}",
        r"\begin{array}\end{array}",
        r"\begin{array}{rr}x\end{matrix}",
        r"\begin{array}{r}x\hline\end{array}",
        r"\begin{array}{r}x\end{array}\\",
        r"\begin{array}{r}a\\[2zz]b\end{array}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn nested_matrices_and_infix_fractions_stay_inside_their_cells() {
    let matrix = r"\begin{pmatrix}1&2\\3&4\end{pmatrix}";
    let source = format!(r"\begin{{array}}{{rl}}{matrix}&1\over 2\\0&{matrix}\end{{array}}");
    let N::Array { body, .. } = one(&source) else {
        panic!()
    };
    let mut kinds = Vec::new();
    for cell in body.into_iter().flatten() {
        let N::Styling { mut body, .. } = cell else {
            panic!()
        };
        let N::OrdGroup { body, .. } = body.pop().unwrap() else {
            panic!()
        };
        assert_eq!(body.len(), 1);
        kinds.push(body[0].type_name());
    }
    assert_eq!(kinds, ["leftright", "genfrac", "textord", "leftright"]);
}

#[test]
fn bold_shadows_multiply_the_preamble_work() {
    let table = format!(
        r"\begin{{array}}{{{}c}}{}x\end{{array}}",
        "|".repeat(200),
        r"x\\".repeat(199)
    );
    assert!(parse(&table).is_ok());
    let err = parse(&format!(r"\pmb{{{table}}}")).unwrap_err();
    assert!(err.contains("resource limit"), "{err}");
}

#[test]
fn preamble_work_is_bounded_even_when_cells_are_missing() {
    let repeated = format!(
        r"\begin{{array}}{{{}c}}{}x\end{{array}}",
        "|".repeat(300),
        r"x\\".repeat(300)
    );
    assert!(parse(&repeated).is_err(), "vertical rules repeat per row");
    for spec in ["|".repeat(65536), "c".repeat(65536)] {
        let source = format!(r"\begin{{array}}{{c{spec}}}x\end{{array}}");
        assert!(parse(&source).unwrap_err().contains("resource limit"));
    }
}
