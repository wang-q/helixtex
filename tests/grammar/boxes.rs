use super::{N, one, parse};
use helixtex::{Mode, parse_node::StyleStr};

fn contents(input: &str) -> Vec<N> {
    let N::Styling {
        mode: Mode::Text,
        style: StyleStr::Text,
        mut body,
        ..
    } = one(input)
    else {
        panic!("{input}")
    };
    let N::OrdGroup {
        mode: Mode::Text,
        body,
        ..
    } = body.pop().unwrap()
    else {
        panic!("{input}")
    };
    body
}

#[test]
fn mbox_keeps_words_and_space_positions() {
    let source = r"  $\mbox{ α   min }$";
    let body = contents(source);
    assert_eq!(
        body.iter().filter_map(N::symbol_text).collect::<String>(),
        " α min "
    );
    for node in &body {
        assert_eq!(node.mode(), Mode::Text);
    }
    let N::SpacingNode { loc: Some(loc), .. } = &body[2] else {
        panic!()
    };
    assert_eq!(&source[loc.start..loc.end], "   ");
    assert!(contents(r"\mbox{}").is_empty());
    assert_eq!(contents(r"\mbox A")[0].symbol_text(), Some("A"));
    for s in [
        r"\mbox{\#\$\%\&\_\{\}}",
        r"\mbox{a \mbox{b} c}",
        r"\mbox{a+b=c}",
    ] {
        assert!(!contents(s).is_empty());
    }
}

#[test]
fn ordinary_text_punctuation_is_distinct_from_math_operators() {
    for ch in r#"!'"()*+,-./:;<=>?@[]`|"#.chars() {
        let symbol = contents(&format!(r"\mbox{{{ch}}}"));
        assert!(
            matches!(
                symbol.as_slice(),
                [N::TextOrd {
                    mode: Mode::Text,
                    ..
                }]
            ),
            "{ch}"
        );
        assert_eq!(symbol[0].symbol_text(), Some(ch.to_string().as_str()));
    }
    for (ch, hint) in [('#', r"\#"), ('&', r"\&"), ('_', r"\_"), ('^', "math")] {
        let input = format!(r"α+\mbox{{a{ch}b}}");
        let err = parse(&input).unwrap_err();
        assert!(err.contains(hint), "{err}");
        assert!(
            err.contains(&format!("position {}:", input.find(ch).unwrap())),
            "{err}"
        );
    }
}

#[test]
fn text_ligatures_keep_the_source_range_and_do_not_cross_math() {
    let source = r"\mbox{``a''--$x$---}";
    let nodes = contents(source);
    let mut symbols = Vec::new();
    for node in nodes {
        if let N::TextOrd { text, loc, .. } = node {
            let loc = loc.expect("source span for a ligature");
            assert_eq!(text, &source[loc.start..loc.end]);
            symbols.push(text);
        }
    }
    assert_eq!(symbols, ["``", "a", "''", "--", "---"]);
    assert_eq!(
        contents(&format!(r"\mbox{{{}}}", "-".repeat(6000))).len(),
        2000
    );
}

#[test]
fn inline_math_ends_inside_the_text_box() {
    let source = r"\mbox{a$x_i$z}";
    let body = contents(source);
    let [
        a,
        N::OrdGroup {
            mode: Mode::Math,
            body: inner,
            loc: Some(loc),
            ..
        },
        z,
    ] = body.as_slice()
    else {
        panic!("{body:?}")
    };
    assert_eq!(&source[loc.start..loc.end], "$x_i$");
    assert!(matches!(
        inner.as_slice(),
        [N::SupSub {
            mode: Mode::Math,
            ..
        }]
    ));
    assert_eq!([a.mode(), z.mode()], [Mode::Text; 2]);
    let nodes = parse(r"\mbox{if $x\ge 0$}y").unwrap();
    assert_eq!(nodes[1].mode(), Mode::Math);
    assert!(parse(r"\mbox{if $\frac12$ and $\sqrt{x}$}").is_ok());
    assert!(parse(r"\begin{array}{rl}x^2&=4\\y&=3\mbox{ min}\end{array}").is_ok());
}

#[test]
fn literal_dollars_and_adjacent_inline_groups_have_distinct_spans() {
    let source = r"  $$\mbox{\$5 $x$$\alpha$}$$ ";
    let body = contents(source);
    assert_eq!(body[0].symbol_text(), Some(r"\$"));
    assert_eq!(body[1].symbol_text(), Some("5"));
    assert_eq!(body[2].symbol_text(), Some(" "));
    assert_eq!(body.len(), 5);
    for (node, expected) in body[3..].iter().zip(["$x$", r"$\alpha$"]) {
        let N::OrdGroup {
            mode: Mode::Math,
            loc: Some(loc),
            ..
        } = node
        else {
            panic!()
        };
        assert_eq!(&source[loc.start..loc.end], expected);
    }
}

#[test]
fn inner_math_owns_its_alignment_and_delimiter_scope() {
    for bad in [
        r"\begin{array}{l}\mbox{$a\\b$}\end{array}",
        r"\left(\mbox{$x\middle|y$}\right)",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    for good in [
        r"\begin{array}{l}\mbox{$\begin{matrix}a\\b\end{matrix}$}\\c\end{array}",
        r"\left(\mbox{$\left[x\middle|y\right]$}\middle|z\right)",
        r"\mbox{one $x_{\mbox{two $y$}}$ three}",
    ] {
        parse(good).unwrap_or_else(|err| panic!("{good}: {err}"));
    }
}

#[test]
fn text_boxes_check_mode_boundaries_and_commands() {
    for bad in [
        r"\mbox",
        r"\mbox{x_i}",
        r"\mbox{x^2}",
        r"\mbox{a&b}",
        r"\mbox{a#b}",
        r"\mbox{a\\b}",
        r"\mbox{\alpha}",
        r"\mbox{\frac{1}{2}}",
        r"\mbox{\begin{matrix}1\end{matrix}}",
        r"\mbox{\displaystyle x}",
        r"\mbox{unclosed $x}",
        r"\mbox{$$x$$}",
        r"\mbox{$x_ $}",
        r"\mbox{$x_$y$}",
        r"\mbox{$ {x$}$}",
        r"\begin{array}{c}\mbox{a\\b}\end{array}",
        r"\mbox{$\newcommand{\x}{1}$}",
        r"\mbox{\textbf{a}}",
        r"\mboxExtra{x}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let source = r"α+\mbox{if $\unknown$}";
    let err = parse(source).unwrap_err();
    assert!(
        err.contains(&format!("position {}:", source.find(r"\unknown").unwrap())),
        "{err}"
    );
}

#[test]
fn a_condition_in_cases_keeps_the_space_before_the_variable() {
    let N::LeftRight { mut body, .. } =
        one(r"\begin{cases}1&\mbox{if }x\ge 0\\0&\mbox{otherwise}\end{cases}")
    else {
        panic!()
    };
    let N::Array { body, .. } = body.pop().unwrap() else {
        panic!()
    };
    let N::Styling { body, .. } = &body[0][1] else {
        panic!()
    };
    let N::OrdGroup { body, .. } = &body[0] else {
        panic!()
    };
    let N::Styling {
        mode: Mode::Text,
        body: words,
        ..
    } = &body[0]
    else {
        panic!()
    };
    let N::OrdGroup { body: words, .. } = &words[0] else {
        panic!()
    };
    assert_eq!(
        words.iter().filter_map(N::symbol_text).collect::<String>(),
        "if "
    );
    assert!(matches!(&body[1], N::MathOrd { mode: Mode::Math, text, .. } if text == "x"));
}

#[test]
fn text_and_math_share_depth_and_work_limits() {
    let nested = format!("{}x{}", r"\mbox{$".repeat(40), "$}".repeat(40));
    assert!(parse(&nested).unwrap_err().contains("Recursion limit"));
    let long = format!(r"\mbox{{{}}}", "a".repeat(65536));
    assert!(parse(&long).unwrap_err().contains("resource limit"));
}
