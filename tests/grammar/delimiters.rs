use super::{N, one, parse};

#[test]
fn delimiter_sizes_and_roles_are_independent() {
    for (size, prefix) in [(1, "big"), (2, "Big"), (3, "bigg"), (4, "Bigg")] {
        for (suffix, class) in [("l", "mopen"), ("m", "mrel"), ("r", "mclose"), ("", "mord")] {
            let N::DelimSizing {
                size: actual,
                mclass,
                delim,
                ..
            } = one(&format!(r"\{prefix}{suffix}\Vert"))
            else {
                panic!("{prefix}")
            };
            assert_eq!(actual, size);
            assert_eq!(mclass, class);
            assert_eq!(delim, r"\Vert");
        }
    }
    for bad in [
        r"\big+",
        r"\big{x}",
        r"\big",
        r"\middle|",
        r"\left(x",
        r"\right)",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn scalable_delimiters_reject_non_delimiters() {
    for bad in [
        r"\left a x\right)",
        r"\left(x\right+",
        r"\left(x\middle y z\right)",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn unicode_fences_remain_valid() {
    for (l, r) in [
        ("⟨", "⟩"),
        ("⌊", "⌋"),
        ("⌈", "⌉"),
        ("∥", "∥"),
        ("↑", "↓"),
        (r"\langle", r"\rangle"),
    ] {
        let input = format!(r"\left{l} x\right{r}");
        assert!(matches!(one(&input), N::LeftRight { left, right, .. } if left == l && right == r));
    }
}

#[test]
fn middle_delimiters_belong_to_the_nearest_pair() {
    let N::LeftRight { body, .. } =
        one(r"\left.a\middle|\left[b\middle/c\right]\middle\Vert d\right)")
    else {
        panic!()
    };
    let [
        _,
        N::Middle { delim: first, .. },
        N::LeftRight { body: inner, .. },
        N::Middle { delim: last, .. },
        _,
    ] = body.as_slice()
    else {
        panic!("{body:?}")
    };
    assert_eq!(first, "|");
    assert_eq!(last, r"\Vert");
    assert!(matches!(inner.as_slice(), [_, N::Middle { delim, .. }, _] if delim == "/"));
    for input in [
        r"\left({x\right)}",
        r"{\left(x}\right)",
        r"\left(\left[a\right]\right)\middle|",
    ] {
        assert!(parse(input).is_err(), "{input}");
    }
}
