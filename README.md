# HelixTeX

Current release: unpublished

HelixTeX parses one mathematical TeX formula into an owned Rust syntax tree.
It uses only the standard library. The caller chooses fonts, lays out the
formula and draws it.

## Parse a formula

With HelixTeX checked out next to your crate, add this entry to `Cargo.toml`.

```toml
[dependencies]
helixtex = { path = "../helixtex" }
```

Use a Rust raw string to keep the backslashes. Each top-level expression
returns a list of nodes, even when the formula contains a single fraction.

```rust
use helixtex::{parse, ParseNode};

let nodes = parse(r"y=\frac{a_i}{\sqrt{b}}")?;
assert_eq!(nodes.iter().map(ParseNode::type_name).collect::<Vec<_>>(),
           ["mathord", "atom", "genfrac"]);
# Ok::<(), String>(())
```

To inspect the full tree from the HelixTeX checkout, run this in a POSIX shell.

```sh
cargo run --locked --example parse -- '\frac{a_i}{\sqrt{b}}'
```

## Input and errors

Pass the formula body directly. The parser also accepts a single outer
`$…$` or `$$…$$` pair. Use `\displaystyle` to request display style.
The parser checks commands before expanding built-in macros. Document
commands, custom macro definitions, HTML and chemistry extensions such as
`\ce` are outside the supported math subset.

`parse` returns a message on failure. When present, positions are zero-based
UTF-8 byte offsets into the original input. For example, the backslash in
`α+\unknown` starts at byte 3.

## Reference

- [Integration guide (中文)](https://github.com/wang-q/helixtex/blob/main/docs/GUIDE.md) covers tree traversal, diagnostics and resource limits.
- [Syntax by topic (中文)](https://github.com/wang-q/helixtex/blob/main/docs/COMMANDS.md) gives examples of scripts, operators, delimiters and arrays.
- [Command allowlist](https://github.com/wang-q/helixtex/blob/main/src/commands.txt) lists public control words without the leading backslash.
- [Testing (中文)](https://github.com/wang-q/helixtex/blob/main/docs/TESTING.md) explains the reference corpus. Run `cargo test --locked --offline` without downloading the reference repositories.

HelixTeX is distributed under the MIT license. See [NOTICE](https://github.com/wang-q/helixtex/blob/main/NOTICE) for attribution.
