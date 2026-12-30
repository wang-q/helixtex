use crate::registry::{ArgType, FunctionContext, FunctionSpec, define};
use crate::{ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define(
        map,
        &[
            "\\mathord",
            "\\mathbin",
            "\\mathrel",
            "\\mathopen",
            "\\mathclose",
            "\\mathpunct",
            "\\mathinner",
        ],
        FunctionSpec::new(&[ArgType::Primitive], handle_mclass),
    );

    define(
        map,
        &["\\stackrel", "\\overset", "\\underset"],
        FunctionSpec::new(&[ArgType::Original, ArgType::Original], handle_stackrel),
    );
    define(
        map,
        &["\\pmb"],
        FunctionSpec::new(&[ArgType::Original], handle_pmb).in_text(),
    );
}

fn handle_mclass(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mclass = format!("m{}", &ctx.func_name[5..]);
    let body = ParseNode::ord_argument(args.into_iter().next().unwrap());
    let is_char_box = body.len() == 1 && body[0].is_symbol_node();

    Ok(ParseNode::MClass {
        mode: ctx.parser.mode,
        mclass,
        body,
        is_character_box: is_char_box,
        loc: None,
    })
}

pub(super) fn binrel_class(arg: &ParseNode) -> String {
    let atom = if let ParseNode::OrdGroup { body, .. } = arg {
        if !body.is_empty() { &body[0] } else { arg }
    } else {
        arg
    };

    if let ParseNode::Atom { family, .. } = atom {
        match family {
            crate::parse_node::AtomFamily::Bin => return "mbin".to_string(),
            crate::parse_node::AtomFamily::Rel => return "mrel".to_string(),
            _ => {}
        }
    }
    "mord".to_string()
}

fn handle_stackrel(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mut args = args.into_iter();
    let shifted_arg = args.next().unwrap();
    let base_arg = args.next().unwrap();

    let mclass = if ctx.func_name == "\\stackrel" {
        "mrel".to_string()
    } else {
        binrel_class(&base_arg)
    };

    let op_node = ParseNode::Op {
        mode: ctx.parser.mode,
        limits: true,
        always_handle_sup_sub: Some(true),
        suppress_base_shift: Some(ctx.func_name != "\\stackrel"),
        parent_is_sup_sub: false,
        symbol: false,
        name: None,
        body: Some(ParseNode::ord_argument(base_arg)),
        loc: None,
    };

    let (sup, sub) = if ctx.func_name == "\\underset" {
        (None, Some(Box::new(shifted_arg)))
    } else {
        (Some(Box::new(shifted_arg)), None)
    };

    let supsub = ParseNode::SupSub {
        mode: ctx.parser.mode,
        base: Some(Box::new(op_node)),
        sup,
        sub,
        loc: None,
    };

    Ok(ParseNode::MClass {
        mode: ctx.parser.mode,
        mclass,
        body: vec![supsub],
        is_character_box: false,
        loc: None,
    })
}

fn handle_pmb(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = args.into_iter().next().unwrap();

    Ok(ParseNode::Pmb {
        mode: ctx.parser.mode,
        mclass: binrel_class(&body),
        body: ParseNode::ord_argument(body),
        loc: None,
    })
}
