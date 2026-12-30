use helixtex::{ParseNode as N, parse};

mod arguments;
mod arrays;
mod boxes;
mod delimiters;
mod environments;
mod fractions;
mod macros;
mod operators;
mod shared;

fn one(input: &str) -> N {
    let mut nodes = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(nodes.len(), 1, "{input}: {nodes:?}");
    nodes.pop().unwrap()
}
