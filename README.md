# HelixTeX

Current release: 0.1.1

HelixTeX parses TeX formulas and self-contained LaTeX fragments into owned
Rust syntax trees. It uses only the standard library. The caller chooses
fonts, lays out the content and draws it.

## Install

HelixTeX requires Rust 1.97.1 or later. To use the public repository,
run this in your Rust project.

```sh
cargo add helixtex --git https://github.com/wang-q/helixtex.git
```

For a published release, use `cargo add helixtex` from crates.io instead.
For a local checkout next to your project, use `cargo add helixtex --path ../helixtex`.

## Parse a formula

Save this as `src/main.rs` and run `cargo run`. A Rust raw string keeps
the TeX backslashes intact.

```rust
use helixtex::{ParseNode, parse};

fn main() -> Result<(), String> {
    let nodes = parse(r"y=\frac{a_i}{\sqrt{b}}")?;
    let kinds: Vec<_> = nodes.iter().map(ParseNode::type_name).collect();
    assert_eq!(kinds, ["mathord", "atom", "genfrac"]);
    println!("{}", kinds.join(", "));
    Ok(())
}
```

The program prints `mathord, atom, genfrac`. These nodes represent
`y`, the relation `=` and the entire fraction. Match `ParseNode::GenFrac`
and inspect its `numer` and `denom` fields to reach the subscript and root.

To inspect the full tree from the HelixTeX checkout, run this in a POSIX shell.

```sh
cargo run --locked --example parse -- '\frac{a_i}{\sqrt{b}}'
```

## Parse a caption

This checkout adds `parse_fragment`. Start in `Mode::Text` for a caption
such as `Area $\pi r^2$` or in `Mode::Math` for the formula body `\pi r^2`.
Both inputs produce the same formula nodes. The fragment also keeps the
source, each formula's byte range and the style selected by its delimiters.

Text mode accepts font changes, paragraphs, boxes, tables and lists.
Use `$…$` or `\(…\)` for inline math. A single `\[…\]` occupies the entire
fragment. Errors carry byte positions in the whole input. See the
[fragment examples](https://github.com/wang-q/helixtex/blob/main/docs/GUIDE.md#解析图注和公式)
for a traversal and a diagnostic.

## Formula input and errors

For `parse`, pass the formula body directly. The parser also accepts a single outer
`$…$` or `$$…$$` pair. Use `\displaystyle` to request display style.

Fractions, roots, scripts, accents, operators, scalable delimiters,
matrices and aligned equations produce structured nodes. Built-in macros
expand during parsing. Keep the original string if you need the exact
spelling of a formula.

This checkout also accepts explicit columns such as
`\begin{array}{rl}x&=4\\y&=3\end{array}` and short text boxes such as
`\mbox{if $x>0$}` inside formulas.

This checkout expands `\ce` and `\cesplit` from the bundled mhchem 4.10
macros in text and math modes. For example, `\ce{2H2 + O2 -> 2H2O}`
produces ordinary math nodes. A host that already has the argument can
call `fragment::parse_argument("ce", "H2O")` to preserve its byte offsets.
No external TeX installation is required.

Input commands are checked against an allowlist. Users cannot load files
or packages, define macros, or include document commands or HTML.

`parse` returns a message on failure. When present, positions are zero-based
UTF-8 byte offsets into the original input. For example, the backslash in
`α+\unknown` starts at byte 3.

Empty input succeeds with an empty vector. Parsing can also fail when
nesting, macro expansion or estimated layout work exceeds a limit.
For untrusted formulas, bound the input size in the calling application.

## Reference

Browse the [main branch API](https://wang-q.github.io/helixtex/) or build
the documentation locally with `cargo doc --locked --no-deps --open`.
The links below track the main branch. For version-specific examples,
use the files in the crate archive.

- [Integration guide (中文)](https://github.com/wang-q/helixtex/blob/main/docs/GUIDE.md) covers tree traversal, diagnostics and resource limits.
- [Syntax by topic (中文)](https://github.com/wang-q/helixtex/blob/main/docs/COMMANDS.md) gives examples of scripts, operators, delimiters and arrays.
- [Command allowlist](https://github.com/wang-q/helixtex/blob/main/src/commands.txt) lists math commands, text commands (`[text]`) and commands local to package arguments (`[argument]`).
- [Testing (中文)](https://github.com/wang-q/helixtex/blob/main/docs/TESTING.md) explains the reference corpus. Run `cargo test --locked --offline` without downloading the reference repositories.

HelixTeX code is distributed under the MIT license. The bundled
[mhchem source](https://github.com/wang-q/helixtex/blob/main/src/package/assets/README.md)
is distributed under the LaTeX Project Public License 1.3c.
See [NOTICE](https://github.com/wang-q/helixtex/blob/main/NOTICE) for attribution.
