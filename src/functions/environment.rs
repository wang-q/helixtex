use crate::environments::{ENVIRONMENTS, EnvContext};
use crate::registry::{FunctionContext, FunctionSpec, define};
use crate::{ParseError, ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define(
        map,
        &["\\begin"],
        FunctionSpec::new(&[], handle_begin).as_argument(),
    );
    define(
        map,
        &["\\substack"],
        FunctionSpec::new(&[], handle_substack).as_argument(),
    );
    define(
        map,
        &["\\hline", "\\hdashline"],
        FunctionSpec::new(&[], handle_hline).in_text(),
    );
    define(map, &["\\\\"], FunctionSpec::new(&[], handle_cr));
}

fn environment_name(parser: &mut crate::parser::Parser) -> ParseResult<String> {
    parser.gullet.consume_spaces();
    if parser.gullet.future().text != "{" {
        return Err(ParseError::msg("Expected an environment name"));
    }
    let arg = parser.gullet.consume_arg(None)?;
    let name: String = arg.tokens.iter().rev().map(|t| t.text.as_str()).collect();
    if !ENVIRONMENTS.contains_key(name.as_str()) {
        return Err(ParseError::msg(format!(
            "'{name}' environment is not supported in formulas"
        )));
    }
    Ok(name)
}

fn handle_begin(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let name = environment_name(ctx.parser)?;
    let handler = ENVIRONMENTS[name.as_str()];
    let result = handler(&mut EnvContext {
        mode: ctx.parser.mode,
        env_name: name.clone(),
        parser: ctx.parser,
    })?;
    let closing = ctx.parser.expect("\\end", true)?;
    let end = environment_name(ctx.parser).map_err(|mut error| {
        error.loc.get_or_insert_with(|| closing.loc.clone());
        error
    })?;
    if end != name {
        return Err(ParseError::at(
            format!("Mismatched formula environment '{end}', expected '{name}'"),
            closing.loc,
        ));
    }
    Ok(result)
}

fn handle_substack(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    crate::environments::handle_substack(ctx.parser)
}

fn handle_hline(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Err(ParseError::msg(format!(
        "{} valid only within array environment",
        ctx.func_name
    )))
}

fn handle_cr(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    if ctx.parser.array_depth == 0 {
        return Err(crate::ParseError::msg(
            crate::environments::LINE_BREAK_ERROR,
        ));
    }
    Ok(ParseNode::Cr {
        mode: ctx.parser.mode,
        new_line: true,
        size: ctx.parser.row_gap()?,
        loc: None,
    })
}
