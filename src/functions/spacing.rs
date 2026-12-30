use crate::registry::{ArgType, FunctionContext, FunctionSpec, define};
use crate::{ParseError, ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define(
        map,
        &["\\nobreakspace"],
        FunctionSpec::new(&[], handle_spacing)
            .in_text()
            .as_argument(),
    );
    define(
        map,
        &["fixed gap"],
        FunctionSpec::new(&[ArgType::Size], handle_kern)
            .in_text()
            .as_argument(),
    );
    define(
        map,
        &["vertical strut"],
        FunctionSpec::new(&[ArgType::Size, ArgType::Size], handle_rule)
            .optional(&[ArgType::Size])
            .in_text(),
    );
    define(
        map,
        &["\\relax"],
        FunctionSpec::new(&[], handle_relax).in_text().as_argument(),
    );
}

fn handle_spacing(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::SpacingNode {
        mode: ctx.parser.mode,
        text: ctx.func_name.clone(),
        loc: None,
    })
}

fn handle_kern(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let Some(ParseNode::Size {
        value: dimension, ..
    }) = args.into_iter().next()
    else {
        return Err(ParseError::msg("Expected a dimension for a fixed gap"));
    };

    Ok(ParseNode::Kern {
        mode: ctx.parser.mode,
        dimension,
        loc: None,
    })
}

fn handle_rule(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let shift = opt_args.into_iter().next().flatten().and_then(|n| {
        if let ParseNode::Size { value, .. } = n {
            Some(value)
        } else {
            None
        }
    });

    let mut args = args.into_iter();
    let width = match args.next() {
        Some(ParseNode::Size { value, .. }) => value,
        _ => return Err(ParseError::msg("Expected size for \\rule width")),
    };
    let height = match args.next() {
        Some(ParseNode::Size { value, .. }) => value,
        _ => return Err(ParseError::msg("Expected size for \\rule height")),
    };

    Ok(ParseNode::Rule {
        mode: ctx.parser.mode,
        shift,
        width,
        height,
        loc: None,
    })
}

fn handle_relax(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::Internal {
        mode: ctx.parser.mode,
        loc: None,
    })
}
