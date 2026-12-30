use crate::parse_node::{Measurement, Mode, StyleStr};
use crate::registry::Infix;
use crate::registry::{ArgType, FunctionContext, FunctionSpec, define};
use crate::{ParseError, ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    // \frac, \dfrac, \tfrac, \cfrac, \binom, \dbinom, \tbinom
    define(
        map,
        &[
            "\\cfrac", "\\dfrac", "\\frac", "\\tfrac", "\\dbinom", "\\binom", "\\tbinom",
        ],
        FunctionSpec::new(&[ArgType::Original, ArgType::Original], handle_genfrac).as_argument(),
    );

    // \genfrac{left}{right}{bar-size}{style}{numer}{denom}
    define(
        map,
        &["\\genfrac"],
        FunctionSpec::new(
            &[
                ArgType::Math,
                ArgType::Math,
                ArgType::Size,
                ArgType::Text,
                ArgType::Math,
                ArgType::Math,
            ],
            handle_genfrac_full,
        )
        .as_argument(),
    );

    define(
        map,
        &["\\sqrt"],
        FunctionSpec::new(&[ArgType::Radicand], handle_sqrt).optional(&[ArgType::Original]),
    );
}

fn handle_genfrac(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mut args = args.into_iter();
    let numer = args.next().unwrap();
    let denom = args.next().unwrap();
    let func_name = &ctx.func_name;
    let mode = ctx.parser.mode;
    let binomial = func_name.ends_with("binom");
    let continued = func_name == "\\cfrac";

    let frac = ParseNode::GenFrac {
        mode,
        continued,
        numer: Box::new(numer),
        denom: Box::new(denom),
        has_bar_line: !binomial,
        left_delim: binomial.then(|| "(".into()),
        right_delim: binomial.then(|| ")".into()),
        bar_size: None,
        loc: None,
    };

    // Wrap in styling if needed
    let style = if continued || func_name.starts_with("\\d") {
        Some(StyleStr::Display)
    } else if func_name.starts_with("\\t") {
        Some(StyleStr::Text)
    } else {
        None
    };

    match style {
        Some(s) => Ok(ParseNode::Styling {
            mode,
            style: s,
            body: vec![frac],
            loc: None,
        }),
        None => Ok(frac),
    }
}

fn handle_genfrac_full(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mode = ctx.parser.mode;
    let mut args = args;
    let denom = args.pop().unwrap();
    let numer = args.pop().unwrap();

    let left_delim = extract_delim(&args[0])?;
    let right_delim = extract_delim(&args[1])?;

    let (has_bar_line, bar_size) = match &args[2] {
        ParseNode::Size {
            value, is_blank, ..
        } => {
            if *is_blank {
                (true, None)
            } else {
                let has = value.number > 0.0;
                (has, Some(value.clone()))
            }
        }
        _ => (true, None),
    };

    let style = match argument(&args[3]) {
        [] => None,
        [ParseNode::TextOrd { text, .. }] if text == "0" => Some(StyleStr::Display),
        [ParseNode::TextOrd { text, .. }] if text == "1" => Some(StyleStr::Text),
        [ParseNode::TextOrd { text, .. }] if text == "2" => Some(StyleStr::Script),
        [ParseNode::TextOrd { text, .. }] if text == "3" => Some(StyleStr::Scriptscript),
        _ => {
            return Err(ParseError::msg(
                r"Expected an empty style or 0–3 in \genfrac",
            ));
        }
    };

    let frac = ParseNode::GenFrac {
        mode,
        continued: false,
        numer: Box::new(numer),
        denom: Box::new(denom),
        has_bar_line,
        left_delim,
        right_delim,
        bar_size,
        loc: None,
    };

    match style {
        Some(s) => Ok(ParseNode::Styling {
            mode,
            style: s,
            body: vec![frac],
            loc: None,
        }),
        None => Ok(frac),
    }
}

fn argument(node: &ParseNode) -> &[ParseNode] {
    match node {
        ParseNode::OrdGroup { body, .. } => body,
        _ => std::slice::from_ref(node),
    }
}

fn extract_delim(node: &ParseNode) -> ParseResult<Option<String>> {
    match argument(node) {
        [] => Ok(None),
        [symbol] => {
            let text = super::delimiter::check_delimiter(symbol, r"\genfrac")?;
            Ok((text != ".").then_some(text))
        }
        _ => Err(ParseError::msg(r"Expected a single delimiter in \genfrac")),
    }
}

pub(crate) fn infix(
    op: Infix,
    bar_size: Option<Measurement>,
    numer: Vec<ParseNode>,
    denom: Vec<ParseNode>,
) -> ParseNode {
    fn side(mut body: Vec<ParseNode>) -> Box<ParseNode> {
        if matches!(body.as_slice(), [ParseNode::OrdGroup { .. }]) {
            return Box::new(body.pop().unwrap());
        }
        Box::new(ParseNode::OrdGroup {
            mode: Mode::Math,
            body,
            semisimple: None,
            loc: None,
        })
    }
    let fences = match op {
        Infix::Choose => Some(("(", ")")),
        Infix::Brack => Some(("[", "]")),
        Infix::Brace => Some(("\\{", "\\}")),
        Infix::Over | Infix::Atop | Infix::Above => None,
    };
    ParseNode::GenFrac {
        mode: Mode::Math,
        continued: false,
        numer: side(numer),
        denom: side(denom),
        has_bar_line: op == Infix::Over || bar_size.as_ref().is_some_and(|size| size.number > 0.0),
        left_delim: fences.map(|(l, _)| l.into()),
        right_delim: fences.map(|(_, r)| r.into()),
        bar_size,
        loc: None,
    }
}

fn handle_sqrt(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let index = opt_args.into_iter().next().flatten();
    let body = args.into_iter().next().unwrap();

    Ok(ParseNode::Sqrt {
        mode: ctx.parser.mode,
        body: Box::new(body),
        index: index.map(Box::new),
        loc: None,
    })
}
