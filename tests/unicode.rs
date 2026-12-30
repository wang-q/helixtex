use helixtex::{ParseNode as N, parse};

#[test]
fn unicode_scripts_preserve_order_and_direction() {
    for (lo, hi, a, b) in [
        (
            "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎",
            "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾",
            "0123456789+−=()",
            "0123456789+−=()",
        ),
        (
            "ₐₑₒₓₕₖₗₘₙₚₛₜᵢᵣᵤᵥⱼ",
            "ⁱⁿᵃᵇᵈᵉᵍʰʲᵏˡᵐᵒᵖʳˢᵗᵘᵛʷˣʸ",
            "aeoxhklmnpstiruvj",
            "inabdeghjklmoprstuvwxy",
        ),
        ("ᵦᵧᵨᵩᵪ", "ᵝᵞᵟᵠᵡᶿ", "βγρφχ", "βγδφχθ"),
        ("₁", "ᴬᴮᴰᴱᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾᴿᵀᵁᵂ", "1", "ABDEGHIJKLMNOPRTUW"),
    ] {
        for input in [format!("x{lo}{hi}"), format!("x{hi}{lo}")] {
            let nodes = parse(&input).unwrap();
            let [
                N::SupSub {
                    sub: Some(sub),
                    sup: Some(sup),
                    ..
                },
            ] = nodes.as_slice()
            else {
                panic!("{input}")
            };
            for (node, want) in [(sub, a), (sup, b)] {
                let N::OrdGroup { body, .. } = node.as_ref() else {
                    panic!()
                };
                assert_eq!(
                    body.iter()
                        .map(|n| n.symbol_text().unwrap())
                        .collect::<String>(),
                    want
                );
            }
        }
    }
}

#[test]
fn accent_labels_and_dotless_bases() {
    for (letter, base, mark, label) in [
        ("à", "a", '\u{300}', r"\grave"),
        ("í", "ı", '\u{301}', r"\acute"),
        ("ĵ", "ȷ", '\u{302}', r"\hat"),
        ("ñ", "n", '\u{303}', r"\tilde"),
        ("ā", "a", '\u{304}', r"\bar"),
        ("ă", "a", '\u{306}', r"\breve"),
        ("ė", "e", '\u{307}', r"\dot"),
        ("ë", "e", '\u{308}', r"\ddot"),
        ("å", "a", '\u{30a}', r"\mathring"),
        ("ő", "o", '\u{30b}', r"\H"),
        ("č", "c", '\u{30c}', r"\check"),
        ("ç", "c", '\u{327}', r"\c"),
    ] {
        let original = match base {
            "ı" => "i",
            "ȷ" => "j",
            _ => base,
        };
        for input in [letter.to_string(), format!("{original}{mark}")] {
            let nodes = parse(&input).unwrap();
            let [
                N::Accent {
                    label: actual,
                    base: inner,
                    loc: Some(loc),
                    ..
                },
            ] = nodes.as_slice()
            else {
                panic!("{input}: {nodes:?}")
            };
            assert_eq!(actual, label);
            assert_eq!(inner.symbol_text(), Some(base));
            assert_eq!((loc.start, loc.end), (0, input.len()));
        }
    }
}
#[test]
fn stacked_accents_respect_order_and_depth() {
    for input in ["ấ", "a\u{302}\u{301}"] {
        let nodes = parse(input).unwrap();
        let [N::Accent { label, base, .. }] = nodes.as_slice() else {
            panic!()
        };
        assert_eq!(label, r"\acute");
        assert!(matches!(base.as_ref(),N::Accent{label,..} if label==r"\hat"));
    }
    let accented = |n| format!("a{}", "\u{301}".repeat(n));
    parse(&accented(32)).unwrap();
    assert!(
        parse(&accented(33))
            .unwrap_err()
            .contains("Recursion limit")
    );
}

#[test]
fn script_digits_retain_source_ranges() {
    let input = "x²³";
    let nodes = parse(input).unwrap();
    let [N::SupSub { sup: Some(sup), .. }] = nodes.as_slice() else {
        panic!()
    };
    let N::OrdGroup { body, .. } = sup.as_ref() else {
        panic!()
    };
    assert_eq!(body.len(), 2);
    for (node, want) in body.iter().zip(["²", "³"]) {
        let N::TextOrd { loc: Some(loc), .. } = node else {
            panic!()
        };
        assert_eq!(&input[loc.start..loc.end], want);
    }
}

#[test]
fn mixed_marks_keep_the_outer_accent() {
    for input in ["ậ", "a\u{323}\u{302}"] {
        let nodes = parse(input).unwrap();
        let [N::Accent { base, label, .. }] = nodes.as_slice() else {
            panic!("{nodes:?}")
        };
        assert_eq!(label, r"\hat");
        assert_eq!(base.symbol_text(), Some("a\u{323}"));
    }
}

#[test]
fn script_mapping_preserves_combining_marks_and_offsets() {
    for (input, raw, expected, label) in [
        ("xᵃ\u{301}", "ᵃ\u{301}", "a", r"\acute"),
        ("x₁ᵢ\u{302}", "ᵢ\u{302}", "ı", r"\hat"),
        ("x²ⁱ\u{307}", "ⁱ\u{307}", "ı", r"\dot"),
    ] {
        let nodes = parse(input).unwrap();
        let [N::SupSub { sup, sub, .. }] = nodes.as_slice() else {
            panic!()
        };
        let N::OrdGroup { body, .. } = sup.as_deref().or(sub.as_deref()).unwrap() else {
            panic!()
        };
        let N::Accent {
            base,
            label: actual,
            loc: Some(loc),
            ..
        } = body.last().unwrap()
        else {
            panic!("{nodes:?}")
        };
        assert_eq!(actual, label);
        assert_eq!(base.symbol_text(), Some(expected));
        assert_eq!(&input[loc.start..loc.end], raw);
    }
    for input in ["x²\u{301}", "x₁₂\u{302}"] {
        assert!(parse(input).is_err(), "{input}");
    }
}

#[test]
fn accent_depth_counts_wrappers_but_not_opaque_non_latin_marks() {
    let marks = "\u{301}".repeat(32);
    assert!(
        parse(&format!("{{a{marks}}}"))
            .unwrap_err()
            .contains("Recursion limit")
    );
    let input = format!("α{marks}{marks}");
    let nodes = parse(&input).unwrap();
    assert!(matches!(nodes.as_slice(), [N::TextOrd {text,..}] if text == &input));
}

#[test]
fn unicode_relations_keep_relation_spacing() {
    use helixtex::parse_node::AtomFamily;
    for glyph in "∈∋∉∥∦∣∤∼≁≠≤≥≮≯≰≱⊂⊃⊆⊇⊈⊉⊊⊋⊢⊣⊨⊬⊭≔≕⩴≟".chars()
    {
        let nodes = parse(&glyph.to_string()).unwrap();
        match nodes.as_slice() {
            [
                N::Atom {
                    family: AtomFamily::Rel,
                    ..
                },
            ] => (),
            [N::MClass { mclass, .. }] if mclass == "mrel" => (),
            _ => panic!("{glyph}: {nodes:?}"),
        }
    }
}
