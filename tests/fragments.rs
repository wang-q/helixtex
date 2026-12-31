//! Check boundaries in evaluated UTF-8 strings before layout.
use helixtex::{
    Mode, ParseNode,
    fragment::{Fragment, MathStyle, Part},
    parse_fragment,
};

fn parse(s: &str) -> Result<Fragment, (usize, String)> {
    parse_fragment(s, Mode::Text).map_err(|e| (e.loc.as_ref().unwrap().start, e.to_string()))
}

#[test]
fn a_caption_preserves_the_range_of_each_inline_formula() {
    let s = r"半径 $r$，面积 $\pi r^2$。";
    let f = parse(s).unwrap();
    let formulas: Vec<_> = f
        .parts()
        .iter()
        .filter_map(|p| match p {
            Part::Math { range, .. } => Some(&f.source()[range.clone()]),
            _ => None,
        })
        .collect();
    assert_eq!(formulas, ["r", r"\pi r^2"]);
}

#[test]
fn formulas_own_their_escapes_groups_and_comments() {
    for (s, body) in [
        (r"$\mbox{if $x$}+\$1$", r"\mbox{if $x$}+\$1"),
        (r"\(\frac{\{a\}}{b}\)", r"\frac{\{a\}}{b}"),
        ("$a% $ ignored\n +b$", "a% $ ignored\n +b"),
        (
            r"$\begin{matrix}a&b\\c&d\end{matrix}$",
            r"\begin{matrix}a&b\\c&d\end{matrix}",
        ),
    ] {
        let f = parse(s).unwrap();
        let [Part::Math { range, .. }] = f.parts() else {
            panic!("{f:?}")
        };
        assert_eq!(&f.source()[range.clone()], body);
    }
    for bad in [
        r"\(a$", r"$x\)", r"\($x$\)", r"$$a$$", r"\[a\)", r"$ $", r"$a{b$", r"\(\)", r"$a}$",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn text_commands_are_scoped_and_checked_as_whole_names() {
    for good in [
        r"\textbf{area $a$}",
        r"\textit{A\emph{B}C}",
        r"\texttt{\#\$\%\&\_\{\}}",
        r"\textsf{A \textrm{B}}",
        r"\mbox{one two}",
        r"price: \$5~USD",
        "{x% removed\nx} $y$",
    ] {
        parse(good).unwrap_or_else(|e| panic!("{good}: {e:?}"));
    }
    for bad in [
        r"\textbfX{A}",
        r"\textbf@name",
        r"\input{a}",
        r"\newcommand{\a}{b}",
        r"\ceExtra{H}",
        r"\begin{document}",
        r"\textbf",
        r"^",
        "#",
        "&",
        "_",
        r"}",
        r"\",
    ] {
        let source = format!("半径 {bad}");
        let (at, msg) = parse(&source).unwrap_err();
        assert_eq!(at, "半径 ".len(), "{source}: {msg}");
    }
}

#[test]
fn nesting_and_total_work_are_bounded() {
    let nested = format!("{}x{}", r"\textbf{".repeat(80), "}".repeat(80));
    for bad in [nested, "x".repeat(65537), "$x$".repeat(4097)] {
        let (_, msg) = parse(&bad).unwrap_err();
        assert!(msg.contains("limit"), "{msg}");
    }
}

#[test]
fn table_separators_belong_to_the_current_environment() {
    for good in [
        r"\begin{tabular}{|c||l|}\hline A\&B&$x$\\[2pt]\hline C&\\\hline\end{tabular}",
        r"\begin{tabular}[t]{rc} A & \begin{tabular}{lr}1&2\\3&4\end{tabular}\\B&\end{tabular}",
        r"\begin{tabular}{l} $\begin{matrix}1&2\\3&4\end{matrix}$ \end{tabular}",
        "\\begin{tabular}{l % note\nc}X&Y\\end{tabular}",
    ] {
        parse(good).unwrap_or_else(|e| panic!("{good}: {e:?}"));
    }
    for (s, bad) in [
        (r"\begin{tabular}{c}A&B\end{tabular}", "&B"),
        (r"\begin{tabular}{c@{}l}A&B\end{tabular}", "@"),
        (r"\begin{tabular}{c}A\hline B\end{tabular}", r"\hline"),
        (r"\begin{tabular}{c}A\end{matrix}", r"\end"),
        (r"\begin{tabular}{c}A\\[2zz]B\end{tabular}", "2zz"),
        (r"\begin{tabular}{c}\textbf{A&B}\end{tabular}", "&B"),
    ] {
        let (at, msg) = parse(s).unwrap_err();
        assert_eq!(at, s.find(bad).unwrap(), "{s}: {msg}");
    }
    for bad in [
        r"\begin{tabular}{}a\end{tabular}",
        r"\begin{tabular}{l}a",
        r"\begin{tabular}{|}a\end{tabular}",
        r"\begin{tabular}[x]{l}a\end{tabular}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let too_many = format!(
        r"\begin{{tabular}}{{{}c}}{}\end{{tabular}}",
        "|".repeat(300),
        r"1\\".repeat(300)
    );
    assert!(parse(&too_many).unwrap_err().1.contains("limit"));
}

#[test]
fn list_items_are_scoped_and_require_a_body() {
    for good in [
        r"\begin{itemize}\item $a$ \item \textbf{B}\end{itemize}",
        r"\begin{enumerate}\item one \begin{itemize}\item nested\end{itemize}\item two\end{enumerate}",
        r"\parbox{8em}{\begin{itemize}\item A\item B\end{itemize}}",
    ] {
        parse(good).unwrap_or_else(|why| panic!("{good}: {why:?}"));
    }
    for bad in [
        r"\item x",
        r"\begin{itemize}outside \item A\end{itemize}",
        r"\begin{itemize}\item A \item \end{itemize}",
        r"\begin{enumerate}\item A\end{itemize}",
        r"\begin{enumerate}\end{enumerate}",
        r"\begin{itemize}\item[foo] A\end{itemize}",
        r"\begin{itemize}\itemize A\end{itemize}",
        r"\begin{itemize}\item A",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn table_rules_belong_to_boundaries_including_the_final_one() {
    let f = parse(r"\begin{tabular}{lr}\hline\hline a&\\[1pt]\hline b\\\hline\hline\end{tabular}")
        .unwrap();
    let [Part::Tabular { rows, rules, .. }] = f.parts() else {
        panic!("{f:?}")
    };
    assert_eq!(rules, &[2, 1, 2]);
    assert_eq!(rows[0].cells.len(), 2);
    assert!(rows[0].cells[1].is_empty());
    let gap = rows[0].gap.as_ref().unwrap();
    assert_eq!((gap.number, gap.unit.as_str()), (1., "pt"));
    assert_eq!(rows[1].cells.len(), 1);
}

#[test]
fn either_start_mode_builds_the_same_formula_tree() {
    for body in [
        r"x^2",
        r"\sum_{i=1}^n a_i",
        r"\frac{1}{\sqrt{x}}",
        r"\begin{array}{lr}a&b\\c&d\end{array}",
        r"\mbox{if $x>0$}",
        r"\left(\Braket{a|b}\right)",
        "a % comment\n+b",
    ] {
        let expected = helixtex::parse(body).unwrap();
        for (mode, source, expected_style) in [
            (Mode::Math, body.to_owned(), MathStyle::Inherit),
            (Mode::Text, format!("${body}$"), MathStyle::Inline),
            (Mode::Text, format!(r"\({body}\)"), MathStyle::Inline),
            (Mode::Text, format!(r"\[{body}\]"), MathStyle::Display),
        ] {
            let tree = parse_fragment(&source, mode).unwrap_or_else(|e| panic!("{source}: {e}"));
            let [
                Part::Math {
                    range,
                    style,
                    body: actual,
                },
            ] = tree.parts()
            else {
                panic!("{tree:?}")
            };
            assert_eq!(tree.mode(), mode);
            assert_eq!(&tree.source()[range.clone()], body);
            assert_eq!(*style, expected_style);
            assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
        }
    }
}

#[test]
fn a_formula_is_already_parsed_inside_a_text_command_or_environment() {
    let input = r"半径 \textbf{Area $\pi r^2$}\begin{tabular}{c}\(\frac{a}{b}\)\end{tabular}";
    let tree = parse(input).unwrap();
    let [
        Part::Text(_),
        Part::Styled(_, group),
        Part::Tabular { rows, .. },
    ] = tree.parts()
    else {
        panic!("{tree:?}")
    };
    let [Part::Text(_), Part::Math { body, range, .. }] = group.as_slice() else {
        panic!()
    };
    assert!(matches!(
        body.as_slice(),
        [ParseNode::MathOrd { .. }, ParseNode::SupSub { .. }]
    ));
    assert_eq!(&input[range.clone()], r"\pi r^2");
    let [Part::Math { body, .. }] = rows[0].cells[0].as_slice() else {
        panic!()
    };
    assert!(matches!(body.as_slice(), [ParseNode::GenFrac { .. }]));
}

#[test]
fn diagnostics_in_math_use_fragment_bytes_even_in_nested_text() {
    for (mode, input, needle) in [
        (Mode::Math, r"α+\unknown", r"\unknown"),
        (Mode::Text, r"图 $α+\unknown$", r"\unknown"),
        (Mode::Text, r"图 \(\alpha+\textbf{x}\)", r"\textbf"),
        (Mode::Text, r"\[\mbox{if $x+\input{a}$}\]", r"\input"),
        (
            Mode::Text,
            r"\begin{tabular}{ll}图&$a+\ceExtra{H}$\end{tabular}",
            r"\ceExtra",
        ),
        (Mode::Text, r"结果 $x^a^b$", "^b"),
        (
            Mode::Text,
            r"\textbf{图 $\begin{array}{c}a&b\end{array}$}",
            "&b",
        ),
    ] {
        let e = parse_fragment(input, mode).unwrap_err();
        let at = e.loc.as_ref().expect(input).start;
        assert_eq!(at, input.find(needle).unwrap(), "{input}: {e}");
    }
}

#[test]
fn handler_errors_point_to_the_innermost_command_in_the_original_input() {
    for (body, command) in [
        (r"α+x\\y", r"\\"),
        (r"α+\hline", r"\hline"),
        (r"α+\middle|", r"\middle"),
        (r"α+\sqrt", r"\sqrt"),
        (r"α+\begin{unknown}x\end{unknown}", r"\begin"),
        (r"α+\begin{matrix}x\end{cases}", r"\end"),
        (r"α+\begin{matrix}x\end{unknown}", r"\end"),
        (r"α+\frac{1}{\mbox{if $x\\y$}}", r"\\"),
        (r"α+\begin{array}{c}a&b\end{array}", "&"),
    ] {
        for (mode, input) in [
            (Mode::Math, body.to_owned()),
            (Mode::Text, format!(r"\textbf{{结果 ${body}$}}")),
            (Mode::Text, format!(r"\[{body}\]")),
        ] {
            let error = parse_fragment(&input, mode).expect_err(&input);
            let loc = error.loc.as_ref().expect(&input);
            assert_eq!(
                input.get(loc.start..loc.end),
                Some(command),
                "{input}: {error}"
            );
        }
        let offset = body.find(command).unwrap();
        let message = helixtex::parse(body).expect_err(body);
        assert!(
            message.contains(&format!("position {offset}:")),
            "{body}: {message}"
        );
    }
}

#[test]
fn the_allowlists_for_math_and_prose_are_distinct() {
    for s in [
        r"\textbf{x}",
        r"\parbox{1em}{x}",
        r"\begin{itemize}\item x\end{itemize}",
    ] {
        parse(s).unwrap();
        assert!(parse_fragment(s, Mode::Math).is_err());
        assert!(parse(&format!("${s}$")).is_err());
    }
    for s in [
        r"\input{x}",
        r"\ceExtra{H}",
        r"\message{x}",
        r"\newcommand{\x}{z}",
    ] {
        for mode in [Mode::Math, Mode::Text] {
            assert!(parse_fragment(s, mode).is_err(), "{s}");
        }
    }
    for bad in [
        r"Text \[x\]",
        r"\[x\] more",
        r"\[x\]\[y\]",
        r"\mbox{\[x\]}",
        r"\[$x$\]",
        r"\[\]",
        r"\[x$",
        r"$x\]",
        r"\textbf{$\frac{1}$}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn all_formulas_share_the_fragment_work_limit() {
    let big = format!("${x}a{y}$", x = r"\pmb{".repeat(15), y = "}".repeat(15));
    assert!(parse(&big).is_ok());
    let e = parse(&big.repeat(2)).unwrap_err();
    assert!(e.1.contains("limit"), "{e:?}");
}

#[test]
fn whitespace_outside_a_formula_does_not_turn_it_into_a_mixed_line() {
    for input in [" $x$ \n", "\n\\(x\\) % end", " % intro\r\n \\[x\\]\t"] {
        let f = parse(input).unwrap();
        let [Part::Math { range, .. }] = f.parts() else {
            panic!("{f:?}")
        };
        assert_eq!(&input[range.clone()], "x");
    }
    for input in ["A\r\rB", "A\r\n\r\nB", "A\n\nB"] {
        assert!(
            matches!(
                parse(input).unwrap().parts(),
                [Part::Text(_), Part::Paragraph, Part::Text(_)]
            ),
            "{input:?}"
        );
    }
    // Spaces in a box do carry width.
    let f = parse(r"\mbox{ $x$ }").unwrap();
    assert!(
        matches!(f.parts(), [Part::Mbox(children)] if matches!(children.as_slice(), [Part::Text(_), Part::Math{..}, Part::Text(_)]))
    );
}

#[test]
fn fragment_identity_includes_the_initial_mode_and_original_spelling() {
    let a = parse("x").unwrap();
    assert_eq!(a, parse("x").unwrap());
    assert_ne!(a, parse(" x").unwrap());
    assert_ne!(a, parse_fragment("x", Mode::Math).unwrap());
}

#[test]
fn paragraph_width_row_gaps_and_baselines_preserve_the_authors_units() {
    use helixtex::fragment::Baseline;
    let f =
        parse(r"before{A}\parbox[b]{2.5cm}{x\\[-1.25 pt]y}\begin{tabular}[c]{r}$v$\end{tabular}")
            .unwrap();
    let [
        Part::Text(prefix),
        Part::Text(a),
        Part::Parbox {
            baseline: Baseline::Bottom,
            width,
            body,
        },
        Part::Tabular {
            baseline: Baseline::Center,
            ..
        },
    ] = f.parts()
    else {
        panic!("{f:?}")
    };
    assert_eq!((prefix.as_str(), a.as_str()), ("before", "A"));
    assert_eq!((width.number, width.unit.as_str()), (2.5, "cm"));
    let [_, Part::Break(Some(gap)), _] = body.as_slice() else {
        panic!("{body:?}")
    };
    assert_eq!((gap.number, gap.unit.as_str()), (-1.25, "pt"));
}

#[test]
fn incomplete_groups_empty_tables_and_malformed_lengths_have_source_positions() {
    for (input, at) in [
        (r"半径 \textit{value", r"\textit"),
        (r"半径 \begin tabular", r"\begin"),
        (r"半径 \begin{tabular", "tabular"),
        (r"半径 \begin{tabular}c", r"\begin"),
        (r"半径 \begin{tabular}{r}", r"\begin"),
        (r"半径 \begin{tabular}{r}\end{tabular}", r"\begin"),
        (r"半径 \parbox{0em}{X}", r"\parbox"),
        (r"半径 \parbox{-2em}{X}", r"\parbox"),
        (r"半径 \\[.pt]X", ".pt"),
        (r"半径 \\[1.2.3pt]X", "1.2.3pt"),
        (r"半径 \\[2pt", "2pt"),
    ] {
        let (pos, msg) = parse(input).unwrap_err();
        assert_eq!(pos, input.find(at).unwrap(), "{input}: {msg}");
    }
    let overflow = format!(r"X\\[{}em]Y", "9".repeat(350));
    let (pos, msg) = parse(&overflow).unwrap_err();
    assert_eq!(pos, 4);
    assert!(msg.contains("finite"), "{msg}");
}
