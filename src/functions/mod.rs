mod accent;
mod boxes;
mod class;
mod delimiter;
mod environment;
pub(crate) mod fraction;
mod operator;
mod spacing;
mod style;

pub(crate) fn operator_name(token: &str) -> &str {
    operator::single_char_big_op(token)
        .or_else(|| operator::single_char_integral(token))
        .unwrap_or(token)
}

use crate::registry::FunctionSpec;
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) static FUNCTIONS: LazyLock<HashMap<&'static str, FunctionSpec>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    accent::register(&mut map);
    delimiter::register(&mut map);
    environment::register(&mut map);
    fraction::register(&mut map);
    operator::register(&mut map);
    style::register(&mut map);
    class::register(&mut map);
    spacing::register(&mut map);
    boxes::register(&mut map);
    map
});
