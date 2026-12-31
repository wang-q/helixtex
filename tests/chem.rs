//! Chemistry in a formula, a caption and a bare command argument.
use helixtex::{
    Mode, ParseNode as N,
    fragment::{MathStyle, Part},
    parse, parse_fragment,
};

#[test]
fn water_is_one_ordinary_math_group_with_an_attached_count() {
    let input = r"α+\ce{H2O}";
    let nodes = parse(input).unwrap();
    let [_, _, N::OrdGroup { body, .. }] = nodes.as_slice() else {
        panic!("{nodes:?}");
    };
    let [
        N::Font { font, body: h, .. },
        N::SupSub {
            sub: Some(_),
            sup: None,
            ..
        },
        N::Font { body: o, .. },
    ] = body.as_slice()
    else {
        panic!("{body:?}")
    };
    let (N::MathOrd { loc: Some(h), .. }, N::MathOrd { loc: Some(o), .. }) = (&**h, &**o) else {
        panic!("{body:?}");
    };
    assert_eq!(font, "mathrm");
    assert_eq!(&input[h.start..h.end], "H");
    assert_eq!(&input[o.start..o.end], "O");
}

#[test]
fn a_caption_reads_chemistry_without_math_delimiters() {
    let input = r"反应 \ce{A ->[\delta][$x_i$] B}。";
    let caption = parse_fragment(input, Mode::Text).unwrap();
    let [
        Part::Text(_),
        Part::Math {
            range,
            style: MathStyle::Inline,
            body,
        },
        Part::Text(_),
    ] = caption.parts()
    else {
        panic!("{caption:?}")
    };
    assert_eq!(&input[range.clone()], r"A ->[\delta][$x_i$] B");
    let [N::OrdGroup { body, .. }] = body.as_slice() else {
        panic!()
    };
    assert!(matches!(&body[1], N::XArrow { below: Some(_), .. }));
    for input in [r"\ce{H2O}", "  \\ce {H2O}  "] {
        let caption = parse_fragment(input, Mode::Text).unwrap();
        assert!(matches!(
            caption.parts(),
            [Part::Math {
                style: MathStyle::Inherit,
                ..
            }]
        ));
    }
}

#[test]
fn chemistry_can_contain_math_and_return_to_math() {
    for input in [
        r"K = \frac{[\ce{Hg^2+}][\ce{Hg}]}{[\ce{Hg2^2+}]}",
        r"\ce{CH4 + 2 $\left( \ce{O2 + 79/21 N2} \right)$}",
        r"\ce{Fe(CN)_{$\frac{6}{2}$}}",
        r"\ce{A ->[{text above}][{text below}] B}",
        r"\ce{H2O ->[\Delta] H2 ^ + O2 ^}",
        r"\ce{\delta+}",
        r"\ce{Ca(OH2}",
        r"\ce{Fe^3}",
        r"\ce{1/0H2O}",
    ] {
        parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
        parse_fragment(&format!("结果 ${input}$"), Mode::Text).unwrap();
    }
}

#[test]
fn failures_refer_to_the_original_fragment() {
    for (mode, input, needle) in [
        (Mode::Math, r"α+\ce{CuSO4·5H2O}", "·"),
        (Mode::Text, r"样品 \ce{Ca(OH2", "{"),
        (Mode::Text, r"图 $\frac{\ce{C\oops}}{x}$", r"\oops"),
        (Mode::Text, r"图 \ce{A ->[$x+\bad$] B}", r"\bad"),
        (Mode::Text, r"\textbf{图 \ce{A ->[Δ][Ca(OH2] B}}", "Δ"),
        (Mode::Math, r"\ce{A\bond{bogus}B}", "bogus"),
        (Mode::Math, r"\ce{A ->[$x^a^b$] B}", "^b"),
    ] {
        let error = parse_fragment(input, mode).expect_err(input);
        assert_eq!(
            error.loc.as_ref().unwrap().start,
            input.find(needle).unwrap(),
            "{input}: {error}"
        );
    }
}

#[test]
fn shorthand_and_text_command_keep_relative_source_spans() {
    use helixtex::fragment::parse_argument;
    let body = r"A ->[\delta][$x_i$] B";
    let arg = parse_argument("ce", body).unwrap();
    let text = parse_fragment(&format!(r"\ce{{{body}}}"), Mode::Text).unwrap();
    for f in [&arg, &text] {
        let [
            Part::Math {
                range,
                body: nodes,
                style: MathStyle::Inherit,
            },
        ] = f.parts()
        else {
            panic!()
        };
        assert_eq!(&f.source()[range.clone()], body);
        let [N::OrdGroup { body: items, .. }] = nodes.as_slice() else {
            panic!()
        };
        let N::XArrow {
            body: label,
            below: Some(_),
            ..
        } = &items[1]
        else {
            panic!()
        };
        fn leaf(node: &N) -> &str {
            match node {
                N::OrdGroup { body, .. } => leaf(&body[0]),
                N::Font { body, .. } => leaf(body),
                N::MathOrd {
                    loc: Some(loc),
                    text,
                    ..
                } => {
                    assert_eq!((loc.start, loc.end), (5, 11));
                    text
                }
                _ => panic!("{node:?}"),
            }
        }
        assert_eq!(leaf(label), r"\delta");
    }
    let [
        Part::Math {
            body: unwrapped,
            range: arg_range,
            ..
        },
    ] = arg.parts()
    else {
        panic!()
    };
    let [
        Part::Math {
            body: wrapped,
            range: command_range,
            ..
        },
    ] = text.parts()
    else {
        panic!()
    };
    assert_eq!(arg_range, &(0..body.len()));
    assert_eq!(command_range, &(4..4 + body.len()));
    assert_eq!(format!("{unwrapped:?}"), format!("{wrapped:?}"));
    assert_ne!(
        parse_argument("ce", "H2O").unwrap(),
        parse_fragment("H2O", Mode::Math).unwrap()
    );
    assert!(parse_argument("def", "H2O").is_err());
    assert!(parse_argument("cesplit", "H2O").is_err());
}

#[test]
fn charges_and_reaction_labels_retain_their_own_input_bytes() {
    fn collect(node: &N, source: &str, offsets: &mut Vec<usize>) {
        match node {
            N::OrdGroup { body, loc, .. } => {
                let start = offsets.len();
                for child in body {
                    collect(child, source, offsets);
                }
                if let Some(loc) = loc {
                    assert!(
                        offsets[start..]
                            .iter()
                            .all(|&at| (loc.start..loc.end).contains(&at)),
                        "{source} at {loc:?}"
                    );
                }
            }
            N::Font { body, .. } | N::Smash { body, .. } | N::Lap { body, .. } => {
                collect(body, source, offsets)
            }
            N::SupSub { base, sup, sub, .. } => {
                for child in [base, sup, sub].into_iter().flatten() {
                    collect(child, source, offsets);
                }
            }
            N::XArrow { body, below, .. } => {
                collect(body, source, offsets);
                if let Some(child) = below {
                    collect(child, source, offsets);
                }
            }
            N::Phantom { .. } => {}
            N::VPhantom { body, .. } => {
                // Placeholder glyphs belong to the invocation, not to a sign.
                let N::OrdGroup { body, .. } = body.as_ref() else {
                    panic!("{body:?}")
                };
                let (N::MathOrd { loc: Some(loc), .. } | N::TextOrd { loc: Some(loc), .. }) =
                    &body[0]
                else {
                    panic!("{body:?}")
                };
                assert_eq!(&source[loc.start..loc.end], source);
            }
            N::MathOrd { text, loc, .. }
            | N::TextOrd { text, loc, .. }
            | N::Atom { text, loc, .. } => {
                let loc = loc.as_ref().unwrap();
                assert_eq!(&source[loc.start..loc.end], text, "{source} at {loc:?}");
                offsets.push(loc.start);
            }
            _ => panic!("{node:?}"),
        }
    }

    for (input, expected) in [
        ("Cl-", &[0, 1, 2][..]),
        ("^{0}_{-1}n^{-}", &[2, 6, 7, 9, 12]),
        ("CrO4^2-", &[0, 1, 2, 3, 5, 6]),
        ("SO4^{2-}", &[0, 1, 2, 5, 6]),
        ("Ag+ + Cl- -> AgCl", &[0, 1, 2, 4, 6, 7, 8, 13, 14, 15, 16]),
        (
            "Cl- ->[Cl-][Cl-] Cl-",
            &[0, 1, 2, 7, 8, 9, 12, 13, 14, 17, 18, 19],
        ),
        (r"A ->[\delta][$k_{-1}$] B", &[0, 5, 14, 17, 18, 23]),
        (r"A ->[{$\ce{I-}$}][\delta] B", &[0, 11, 12, 18, 26]),
        (r"Cl- ->[\delta][\delta] I-", &[0, 1, 2, 7, 15, 23, 24]),
        ("A ->[{热}][OH-] B", &[0, 6, 12, 13, 14, 17]),
    ] {
        let arg = helixtex::fragment::parse_argument("ce", input).unwrap();
        let caption = parse_fragment(&format!(r"图 \ce{{{input}}}"), Mode::Text).unwrap();
        let formula = parse_fragment(&format!(r"\ce{{{input}}}"), Mode::Math).unwrap();
        for fragment in [arg, caption, formula] {
            let Some(Part::Math { body, range, .. }) = fragment.parts().last() else {
                panic!("{fragment:?}")
            };
            let source = &fragment.source()[range.clone()];
            let mut offsets = Vec::new();
            for node in body {
                collect(node, source, &mut offsets);
            }
            let start = source.find(input).unwrap();
            assert_eq!(
                offsets,
                expected.iter().map(|n| start + n).collect::<Vec<_>>(),
                "{source}"
            );
        }
    }
}

#[test]
fn package_diagnostics_only_quote_input_tokens() {
    let input = r"α+\ce{A, B, C; F}";
    let err = parse_fragment(input, Mode::Math).unwrap_err();
    assert_eq!(err.message, "mhchem error (cf/unexpected-input)");
    let loc = err.loc.unwrap();
    assert_eq!(&input[loc.start..loc.end], ";");
}

#[test]
fn split_rules_and_alignment_use_the_package_definition() {
    for source in [
        r"\cesplit{{\,\ }{\0}}{N2, O2, CO2}",
        r"\cesplit{{\/}{\c{cdot}}}{N2/O2/CO2}",
    ] {
        let nodes = parse(source).unwrap();
        assert!(matches!(
            nodes.as_slice(),
            [
                N::OrdGroup { .. },
                N::Atom { .. },
                N::OrdGroup { .. },
                N::Atom { .. },
                N::OrdGroup { .. }
            ]
        ));
        let caption = parse_fragment(&format!("层 {source}"), Mode::Text).unwrap();
        assert!(matches!(
            caption.parts(),
            [
                Part::Text(_),
                Part::Math {
                    style: MathStyle::Inline,
                    ..
                }
            ]
        ));
    }
    let aligned =
        r"\begin{aligned}\ce{RNO2 &<=>[+e] RNO2^{-.} \\ RNO2^{-.} &<=>[+e] RNO2^2-}\end{aligned}";
    let nodes = parse(aligned).unwrap();
    let [N::Array { body, .. }] = nodes.as_slice() else {
        panic!("{nodes:?}")
    };
    assert_eq!(body.len(), 2);
    assert!(body.iter().all(|row| row.len() == 2));
    parse(r"\begin{aligned}\ce{H2 &-> H2 \\[2pt] O2 &-> O2}\end{aligned}").unwrap();
}

#[test]
fn private_commands_do_not_escape_the_bundled_context() {
    for name in [
        "def",
        "newcommand",
        "input",
        "write",
        "catcode",
        "csname",
        "mhchemoptions",
        "mhchem@cee",
        "tl",
        "endcsname",
        "usepackage",
        "ceX",
        "pu",
        "tripledash",
    ] {
        for input in [
            format!(r"\ce{{A\{name}{{B}}}}"),
            format!(r"\ce{{A ->[$\{name}{{C}}$] B}}"),
            format!(r"\cesplit{{{{x}}{{\c{{{name}}}}}}}{{Na}}"),
        ] {
            for mode in [Mode::Math, Mode::Text] {
                let err = parse_fragment(&input, mode).expect_err(&input);
                assert!(err.message.contains("not allowed"), "{input}: {err}");
            }
        }
    }
    for input in [
        r"\ce{N\bond{3}N}\bond{1}",
        r"\hyphen",
        r"\text{x}",
        r"\bond{1}",
        r"\ce{\cesplit{}{O}}",
    ] {
        parse(input).expect_err(input);
    }
    for input in [
        r"\ce{N\bond{3}N}",
        r"\ce{C\hyphen H}",
        r"\ce{A ->T[hot water] B}",
        r"\ce{A ->M[x_i] B}",
        r"\ce{A ->C[H2O] B}",
    ] {
        parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    }
}

#[test]
fn comments_groups_and_command_boundaries() {
    for input in [
        "\\ce% body\n{H2% a comment with \\input{x}\nO}",
        "x % \\ce{\\bad}\n + y",
        r"\ce{A ->[{a \% b}] B}",
        r"\centerdot+\ce{N2}",
        r"\ce{NO_$x$}",
        r"\ce{NO_${x}$}",
        r"\ce{$cis${-}[PtCl2(NH3)2]}",
        r"\ce{^234_90Th -> ^0_-1\beta{} + ^234_91Pa}",
        r"\ce{CO3^2-{}_{(aq)}}",
    ] {
        parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    }
    for input in [
        r"\ce",
        r"\ce x",
        r"\ce{\ce H2O}",
        r"\ce{H\bond}",
        r"\ce{A ->[$x] B}",
        r"\ce{A ->[$x+\frac{1}$] B}",
        r"\ce{A ->[\unknown] B}",
        r"\ce{O\}",
        r"\ce{A\",
        r"\cesplit{{x}}{Na}",
        r"\cesplit{x}{Na}",
        r"\cesplit{{(}{\0}}{Na}",
        r"\cesplit{{\c}{x}}{Na}",
        r"\cesplit{{x}{{y}}}{Na}",
        r"\cesplit{{x}{\c{ce}}}{Na}",
        r"\cesplit{{x*}{y}}{Na}",
        r"\cesplit{{x}{\c{__malformed}}}{Na}",
    ] {
        parse(input).expect_err(input);
    }
}

#[test]
fn macro_budget_is_bounded_and_shared_by_a_fragment() {
    for input in [
        format!(r"\ce{{{}}}", "A".repeat(65_536)),
        format!(r"\ce{{{}}}", "H".repeat(4096)),
        r"\ce{A ->[\delta] B}".repeat(1024),
        format!(r"\cesplit{{{{x}}{{{}}}}}{{Na}}", "y".repeat(257)),
        format!(r"\cesplit{{{}}}{{Na}}", "{x}{y}".repeat(33)),
        format!(
            r"\cesplit{{{{A+}}{{{}}}}}{{{}}}",
            r"\0".repeat(128),
            "A".repeat(1024)
        ),
    ] {
        let Err(e) = parse_fragment(&input, Mode::Text) else {
            panic!("No limit for {} bytes", input.len());
        };
        assert!(e.message.contains("limit"), "{}: {e}", input.len());
    }
    let groups = format!(r"\ce{{{}X{}}}", "{".repeat(36), "}".repeat(36));
    assert!(parse(&groups).unwrap_err().contains("Recursion limit"));
    parse(r"\ce{H2O}").unwrap();
}

#[test]
fn the_package_byte_limit_requires_an_actual_invocation() {
    let spaces = " ".repeat(65_536);
    for suffix in [r"\centerdot", "x % \\ce{H2O}\n"] {
        parse(&format!("{spaces}{suffix}")).unwrap();
    }
    let input = format!(r"{spaces}\ce{{H2O}}");
    assert!(parse(&input).unwrap_err().contains("limit"));
    let err = helixtex::fragment::parse_argument("ce", &format!("{spaces}H")).unwrap_err();
    assert!(err.message.contains("limit"));
}

#[test]
fn a_declared_ordinary_glyph_keeps_its_font_and_class() {
    let input = r"\ce{A\hyphen B}-\ce{A-B}";
    let tree = parse(input).unwrap();
    let [
        N::OrdGroup { body, .. },
        N::Atom { text: minus, .. },
        N::OrdGroup { body: bond, .. },
    ] = tree.as_slice()
    else {
        panic!("{tree:?}");
    };
    assert_eq!(minus, "-");
    assert!(
        matches!(&body[1], N::TextOrd { mode: Mode::Text, text, .. } if text == "-"),
        "{:?}",
        body[1]
    );
    assert!(
        matches!(&bond[1], N::OrdGroup { body, .. } if matches!(&body[0], N::Atom { text, .. } if text == "-"))
    );
}

#[test]
fn split_patterns_ignore_formatting_spaces_but_match_escaped_spaces() {
    for sample in [
        r"\cesplit{{\,\ }{\0}}{N2, O2, CO2}",
        r"\cesplit{ { \,\  } { \0 } }{N2, O2, CO2}",
        "\\cesplit{\n  { (\\,) \\  }{ \\1 }\n}{N2, O2, CO2}",
    ] {
        let nodes = parse(sample).unwrap();
        assert_eq!(nodes.len(), 5, "{sample}");
        assert!(matches!(&nodes[1], N::Atom { text, .. } if text == ","));
    }
    let layers = parse(r"\cesplit{{\/}{\c{cdot}}{-}{\c{times}}}{Co-Fe-B/HfO2/Co-Fe-B}").unwrap();
    let separators = layers
        .iter()
        .filter_map(|n| match n {
            N::Atom { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        separators,
        [
            r"\times", r"\times", r"\cdot", r"\cdot", r"\times", r"\times"
        ]
    );
}

#[test]
fn split_rules_reject_missing_captures_and_unsupported_syntax_at_the_rule() {
    for (source, bad) in [
        (r"甲 \cesplit{{\,\ }{\9}}{N2, O2}", r"\9"),
        (r"乙 \cesplit{{(\/)}{\2}}{A/B}", r"\2"),
        (r"丙 \cesplit{{(?=X)}{\0}}{N2, O2}", "(?"),
        (r"丁 \cesplit{{(}{\0}}{N2, O2}", "("),
        (r"戊 \cesplit{{[z-a]}{\0}}{N2, O2}", "["),
    ] {
        let error = parse_fragment(source, Mode::Text).expect_err(source);
        assert_eq!(error.loc.map(|s| s.start), source.find(bad), "{source}");
    }
}

#[test]
fn the_standard_alignment_rules_also_work_when_passed_explicitly() {
    for call in [
        r"\ce",
        r"\cesplit{ { \c{\\} (\[.*?\])? } { \0 } { \& } { \0 } }",
    ] {
        let input =
            format!(r"\begin{{aligned}}{call}{{H2 &-> H2 \\[2pt] O2 &-> O2}}\end{{aligned}}");
        let nodes = parse(&input).unwrap();
        let [N::Array { body, row_gaps, .. }] = nodes.as_slice() else {
            panic!("{input}")
        };
        assert_eq!(body.len(), 2);
        assert!(body.iter().all(|r| r.len() == 2));
        let gap = row_gaps[0].as_ref().unwrap();
        assert_eq!((gap.number, gap.unit.as_str()), (2., "pt"));
    }
}

#[test]
fn repeated_expansions_remap_literal_runs_and_arguments_independently() {
    let input = r"α+\ce{H2O}+\ce{C}-\ce{O2}+\omega";
    let nodes = parse(input).unwrap();
    let mut letters = vec![];
    fn read<'a>(nodes: &[N], input: &'a str, out: &mut Vec<&'a str>) {
        for n in nodes {
            match n {
                N::OrdGroup { body, .. } => read(body, input, out),
                N::Font { body, .. } => read(std::slice::from_ref(body), input, out),
                N::MathOrd { loc: Some(loc), .. } => out.push(&input[loc.start..loc.end]),
                _ => {}
            }
        }
    }
    read(&nodes, input, &mut letters);
    assert_eq!(letters, ["α", "H", "O", "C", "O", r"\omega"]);
    for source in [
        r"\bad + \ce{Fe}",
        r"α+\ce{H2O} + \bad + \ce{Fe}",
        r"\ce{A ->T[hot] B} + \ce{N2} + \bad",
        r"\ce{O2}+\ce{A ->[${\bad}$] B}",
    ] {
        let err = parse_fragment(source, Mode::Math).expect_err(source);
        assert_eq!(
            err.loc.unwrap().start,
            source.find(r"\bad").unwrap(),
            "{source}"
        );
    }
}

#[test]
fn package_calls_in_boxes_tables_and_lists_share_the_normal_fragment_parser() {
    for source in [
        r"\textbf{样品 \ce{CoCl2.6H2O}} and $\ce{CoCl2}$",
        r"\mbox{Charge: \ce{SO4^2-}} \ce{Ba^2+}",
        r"\parbox{10em}{\ce{H2O} and $\ce{A ->[$x_i$] B}$}",
        r"\begin{tabular}{lc}salt & \ce{NaCl}\\acid & \ce{HCl}\end{tabular}",
        r"\begin{enumerate}\item \ce{CO2}\item \ce{C + O2 -> CO2}\end{enumerate}",
        r"\begin{itemize}\item \cesplit{{\,\ }{\0}}{O2, N2}\item $\ce{O3}$\end{itemize}",
    ] {
        let f = parse_fragment(source, Mode::Text).unwrap_or_else(|err| panic!("{source} {err}"));
        assert!(!f.parts().is_empty());
        assert_eq!(f.source(), source);
    }
}

#[test]
fn successful_and_failed_calls_leave_the_next_run_unchanged() {
    let reference = parse(r"\ce{H3O+}").unwrap();
    for source in [
        r"\ce{A\bond{bad}B}",
        r"\ce{A ->[$\frac{x}$] B}",
        r"\ce{A ->[\input{z}] B}",
        r"\cesplit{{x}{\c{def}}}{N2}",
    ] {
        parse(source).expect_err(source);
        assert_eq!(
            format!("{reference:?}"),
            format!("{:?}", parse(r"\ce{H3O+}").unwrap())
        );
    }
    let fraction = parse(r"\frac\ce{H3O+}\ce{H2O}").unwrap();
    let [N::GenFrac { numer, denom, .. }] = fraction.as_slice() else {
        panic!()
    };
    assert!(matches!(
        (&**numer, &**denom),
        (N::OrdGroup { .. }, N::OrdGroup { .. })
    ));
}
