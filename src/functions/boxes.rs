use crate::registry::{ArgType, FunctionContext, FunctionSpec, define};
use crate::{ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define(
        map,
        &["\\mbox"],
        FunctionSpec::new(&[ArgType::HBox], handle_mbox)
            .in_text()
            .as_argument(),
    );

    define(
        map,
        &["\\phantom"],
        FunctionSpec::new(&[ArgType::Original], handle_phantom)
            .in_text()
            .as_argument(),
    );

    define(
        map,
        &["\\vphantom"],
        FunctionSpec::new(&[ArgType::Original], handle_vphantom)
            .in_text()
            .as_argument(),
    );

    // \hphantom is defined as a macro: \smash{\phantom{#1}}
    // (registered in macro_expander builtins)

    define(
        map,
        &["suppress dimensions"],
        FunctionSpec::new(&[ArgType::Original], handle_smash)
            .optional(&[ArgType::Original])
            .in_text()
            .as_argument(),
    );
    define(
        map,
        &["left overlap", "right overlap"],
        FunctionSpec::new(&[ArgType::Original], handle_lap).in_text(),
    );
    define(
        map,
        &["\\vcenter"],
        FunctionSpec::new(&[ArgType::Original], handle_vcenter),
    );
    define(
        map,
        &[
            "\\cancel",
            "\\bcancel",
            "\\xcancel",
            "\\phase",
            "\\slashed",
            "\\centernot",
        ],
        FunctionSpec::new(&[ArgType::Original], handle_cancel),
    );

    define(
        map,
        &["\\angl"],
        FunctionSpec::new(&[ArgType::HBox], handle_angl),
    );
}

fn handle_mbox(
    _ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    // HBox already supplies a text group at the surrounding text size.
    Ok(args.into_iter().next().unwrap())
}

fn handle_phantom(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = ParseNode::ord_argument(args.into_iter().next().unwrap());
    Ok(ParseNode::Phantom {
        mode: ctx.parser.mode,
        body,
        loc: None,
    })
}

fn handle_vphantom(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::VPhantom {
        mode: ctx.parser.mode,
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}

fn handle_smash(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mut smash_height = false;
    let mut smash_depth = false;

    if let Some(Some(ParseNode::OrdGroup { body, .. })) = opt_args.first() {
        for node in body {
            let text = node.symbol_text().unwrap_or("");
            match text {
                "t" => smash_height = true,
                "b" => smash_depth = true,
                _ => {
                    smash_height = false;
                    smash_depth = false;
                    break;
                }
            }
        }
    } else {
        smash_height = true;
        smash_depth = true;
    }

    Ok(ParseNode::Smash {
        mode: ctx.parser.mode,
        body: Box::new(args.into_iter().next().unwrap()),
        smash_height,
        smash_depth,
        loc: None,
    })
}

fn handle_lap(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let alignment = if ctx.func_name == "left overlap" {
        "llap"
    } else {
        "rlap"
    }
    .to_string();

    Ok(ParseNode::Lap {
        mode: ctx.parser.mode,
        alignment,
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}

fn handle_vcenter(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::VCenter {
        mode: ctx.parser.mode,
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}

fn handle_cancel(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::Enclose {
        mode: ctx.parser.mode,
        label: ctx.func_name.clone(),
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}

fn handle_angl(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::Enclose {
        mode: ctx.parser.mode,
        label: "\\angl".to_string(),
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}
