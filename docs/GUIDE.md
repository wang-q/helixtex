# 在 Rust 中解析数学公式

`helixtex::parse` 每次接收一条公式，返回 `Result<Vec<ParseNode>, String>`。
调用方从文档中取出公式，决定字号、字体、颜色和绘制位置。
查公式写法见[按用途查命令](COMMANDS.md)，查具体名称见[字母命令清单](../src/commands.txt)。

## 第一次调用

需要 Rust 1.97.1 或更新版本。在调用方项目根目录按来源选择一条命令。

| 来源 | 安装命令 |
| --- | --- |
| GitHub 主分支 | `cargo add helixtex --git https://github.com/wang-q/helixtex.git` |
| crates.io 正式版（发布后可用） | `cargo add helixtex` |
| 与调用方项目相邻的源码目录 | `cargo add helixtex --path ../helixtex` |

[README 示例](../README.md#parse-a-formula)可以直接保存为调用方的 `src/main.rs`，运行 `cargo run`。
输出的 `mathord, atom, genfrac` 分别对应变量、等号和整个分式。
要查当前依赖版本的接口，在调用方项目中运行 `cargo doc -p helixtex --open`。

Rust 原始字符串 `r"\sqrt{x}"` 中只写一个反斜杠，普通字符串写成 `"\\sqrt{x}"`。
在 HelixTeX 仓库根目录也可以直接运行[示例程序](../examples/parse.rs)。
下面用单引号让 POSIX shell 原样传递反斜杠。

```sh
cargo run --locked --example parse -- '\frac{a_i}{\sqrt{b}}'
```

推荐传入公式正文。解析器也接受一对外围的 `$…$` 或 `$$…$$`。
去掉外层标记后，源码位置仍从原始输入的第一个字节算起。
双美元符号本身不产生展示样式节点。需要显式指定样式时写 `\displaystyle`。
空输入、纯空白或只有注释的输入得到空列表。

## 从分式读到下标

上例的顶层列表只有一个 `GenFrac`。下面省略模式、位置和默认值，只画出与参数归属有关的字段。

```text
GenFrac
├─ numer → OrdGroup
│  └─ SupSub
│     ├─ base → MathOrd "a"
│     └─ sub  → MathOrd "i"
└─ denom → OrdGroup
   └─ Sqrt
      └─ body → OrdGroup
         └─ MathOrd "b"
```

匹配 `as_slice()` 可以借用子节点。这里检查分子里的下标，匹配完成后仍可继续读分母。

```rust
use helixtex::{parse, ParseNode as N};

let tree = parse(r"\frac{a_i}{\sqrt{b}}").unwrap();
let [N::GenFrac { numer, denom, .. }] = tree.as_slice() else {
    panic!("Expected a fraction");
};
let N::OrdGroup { body, .. } = numer.as_ref() else {
    panic!("Expected a numerator group");
};
let [N::SupSub { base: Some(base), sub: Some(sub), .. }] = body.as_slice() else {
    panic!("Expected a subscript");
};
assert_eq!(base.symbol_text(), Some("a"));
assert_eq!(sub.symbol_text(), Some("i"));
assert!(matches!(denom.as_ref(), N::OrdGroup { body, .. }
    if matches!(body.as_slice(), [N::Sqrt { .. }])));
```

需要取得所有权时，`ParseNode::ord_argument` 解开一层 `OrdGroup`，其余节点放入单元素列表。
`normalize_argument` 只解开恰好含一项的组。`symbol_text()` 读取符号节点的内容，
遇到分式等结构节点返回 `None`。遍历复合公式时按[节点类型](../src/parse_node.rs)分别读取子项。

| 输入 | 先读哪个字段 | 容易遗漏的情况 |
| --- | --- | --- |
| `x_i^2` | `SupSub.base`、`sub`、`sup` | `_i` 可以没有底数，三个字段分别可选 |
| `\sqrt[3]{x}` | `Sqrt.index`、`body` | 省略方括号时 `index` 为 `None` |
| `\dfrac{a}{b}` | `Styling.body` | 显式样式包在 `GenFrac` 外面 |
| `\begin{pmatrix}a&b\end{pmatrix}` | `LeftRight.body` | 圆括号内是 `Array`，各行长度可不同 |
| `\begin{array}{rl}x&=2\end{array}` | `Array.cols`、`body` | 列格式保留竖线。按 `AlignType::Align` 计列，`hskip_before_and_after` 指示两端留白 |
| `\mbox{if $x>0$}` | `Styling.body` | 文字盒用 `Mode::Text` 和 `StyleStr::Text`，文字组中的行内公式是 `Mode::Math` 的 `OrdGroup` |
| `\R` | `Font.body` | 展开后读到 `R`，原来的命令名要从输入取回 |

`Array.body` 每一行只含实际写出的单元格。`a&` 有两个单元格，`a` 只有一个。
`row_gaps` 依次对应各次换行。`hlines_before_row` 比行数多一项，末项存放底部的横线，
其中 `false` 表示实线，`true` 表示虚线。每个 `AlignType::Separator` 都占一个位置，连续的竖线要分别处理。

## 定位源码和诊断

`SourceLocation` 的 `start..end` 是左闭右开的 UTF-8 字节区间。将它用于传给 `parse` 的原字符串。
下面的 `α` 占两个字节，开头的空格和美元符号也计入位置。

```rust
use helixtex::{parse, ParseNode};

let input = " $α+x$ ";
let nodes = parse(input).unwrap();
let ParseNode::MathOrd { loc: Some(span), .. } = &nodes[0] else {
    panic!("Expected a source span");
};
assert_eq!(input.get(span.start..span.end), Some("α"));
assert_eq!((span.start, span.end), (2, 4));
```

`loc` 可以为空。内置模板生成的符号若有位置，区间指向调用命令。
例如 `\iff` 展开出的长箭头指回 `\iff`，`\Braket{x|\R|β}` 中的 `x` 和 `β` 仍各有自己的位置。
多个节点可以共享一个区间。若要原样保存公式，调用方还需保留输入字符串。

`parse` 的错误类型是 `String`。库还导出了 `ParseError` 和 `ParseResult`，
但这个入口不会返回带 `loc` 字段的结构化错误。消息适合直接展示，部分错误没有位置。

| 输入 | 诊断线索 | 修改方式 |
| --- | --- | --- |
| `α+\unknown` | `position 3` 指向反斜杠 | 核对命令清单和大小写 |
| `\sqrt}` | `position 5` 指向多余的右花括号 | 补全被开方项，如 `\sqrt{x}` |
| `x^2^3` | `Double superscript` | 按含义改成 `x^{23}` 或 `x^{2^3}` |
| `x\limits` | `require an operator` | 将控制命令跟在 `\sum` 等运算符后 |
| `\begin{cases}x\end{matrix}` | `Mismatched` | 结束环境名改为 `cases` |
| `\begin{array}{c}x&y\end{array}` | `Too many columns` | 报错的 `&` 开始第二列，列格式改为 `cc` 或删去多出的单元格 |

## 每条公式的资源限制

| 检查项 | 上限 | 计数范围 |
| --- | ---: | --- |
| 嵌套深度 | 32 层 | 分组、参数、组合重音等共用深度预算，返回上一层后释放 |
| 内置宏展开 | 1,000 次 | 包括宏内部调用的其他宏 |
| 展开时新建或复制的词元 | 100,000 个 | 同一条公式内累计 |
| 展开时新建或复制的文本 | 8 MiB | 按 UTF-8 字节累计 |
| 排版工作量估计 | 65,536 单位 | 节点、矩阵补齐的空单元格、列格式、横线和按行重复的竖线等，嵌套 `\pmb` 会放大计数 |

例如一行很宽、其余行很短的矩阵，按最宽行补齐后也可能超限。
300 条竖线跨 300 行，单计竖线就有 90,000 段。盒内行内公式与外层公式共用各项上限。
[展开预算](../src/macro_expander/budget.rs)和[语法树检查](../src/stack_safety.rs)分别计数。
它们没有约束整个进程的内存和运行时间。接收外部输入时，宿主还应根据使用场景限制请求大小。

[测试说明](TESTING.md)列出回归用例和复测方法。[发布核对](RELEASE_PLAN.md)说明怎样验证打包后的独立调用方。
