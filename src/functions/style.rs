use crate::parse_node::StyleStr;
use crate::registry::{ArgType, FunctionContext, FunctionSpec, define};
use crate::{ParseNode, ParseResult};
use std::collections::HashMap;

pub(super) fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define(
        map,
        &[
            "\\mathrm",
            "\\mathit",
            "\\mathbf",
            "\\mathnormal",
            "\\mathsfit",
            "\\mathbb",
            "\\mathcal",
            "\\mathfrak",
            "\\mathscr",
            "\\mathsf",
            "\\mathtt",
            "\\Bbb",
            "\\bold",
            "\\frak",
        ],
        FunctionSpec::new(&[ArgType::Original], handle_font).as_argument(),
    );

    // \boldsymbol and \bm produce mclass nodes
    define(
        map,
        &["\\boldsymbol", "\\bm"],
        FunctionSpec::new(&[ArgType::Original], handle_boldsymbol),
    );
    define(
        map,
        &[
            "\\displaystyle",
            "\\textstyle",
            "\\scriptstyle",
            "\\scriptscriptstyle",
        ],
        FunctionSpec::new(&[], handle_styling)
            .in_text()
            .as_argument(),
    );
    define(
        map,
        &["\\mathchoice"],
        FunctionSpec::new(
            &[
                ArgType::Primitive,
                ArgType::Primitive,
                ArgType::Primitive,
                ArgType::Primitive,
            ],
            handle_mathchoice,
        ),
    );
}

fn handle_font(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = ParseNode::normalize_argument(args.into_iter().next().unwrap());

    let font_aliases: &[(&str, &str)] = &[
        ("\\Bbb", "\\mathbb"),
        ("\\bold", "\\mathbf"),
        ("\\frak", "\\mathfrak"),
        ("\\bm", "\\boldsymbol"),
    ];

    let mut func = ctx.func_name.clone();
    for &(alias, target) in font_aliases {
        if func == alias {
            func = target.to_string();
            break;
        }
    }

    let font_name = func.strip_prefix('\\').unwrap_or(func.as_str()).to_string();

    Ok(ParseNode::Font {
        mode: ctx.parser.mode,
        font: font_name,
        body: Box::new(body),
        loc: None,
    })
}

fn handle_boldsymbol(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = args.into_iter().next().unwrap();

    Ok(ParseNode::MClass {
        mode: ctx.parser.mode,
        mclass: super::class::binrel_class(&body),
        is_character_box: matches!(&body, ParseNode::OrdGroup {body,..} if matches!(body.as_slice(), [node] if node.is_symbol_node())),
        body: vec![ParseNode::Font {
            mode: ctx.parser.mode,
            font: "boldsymbol".to_string(),
            body: Box::new(body),
            loc: None,
        }],
        loc: None,
    })
}

fn handle_styling(
    ctx: &mut FunctionContext,
    _args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let break_on = ctx.break_on_token_text.clone();
    let body = ctx.parser.parse_expression(true, break_on.as_deref())?;

    let style = match ctx.func_name.as_str() {
        "\\displaystyle" => StyleStr::Display,
        "\\textstyle" => StyleStr::Text,
        "\\scriptstyle" => StyleStr::Script,
        "\\scriptscriptstyle" => StyleStr::Scriptscript,
        _ => StyleStr::Text,
    };

    Ok(ParseNode::Styling {
        mode: ctx.parser.mode,
        style,
        body,
        loc: None,
    })
}

fn handle_mathchoice(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let mut args = args.into_iter();
    let display = ParseNode::ord_argument(args.next().unwrap());
    let text = ParseNode::ord_argument(args.next().unwrap());
    let script = ParseNode::ord_argument(args.next().unwrap());
    let scriptscript = ParseNode::ord_argument(args.next().unwrap());

    Ok(ParseNode::MathChoice {
        mode: ctx.parser.mode,
        display,
        text,
        script,
        scriptscript,
        loc: None,
    })
}
