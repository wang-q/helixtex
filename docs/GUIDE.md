# 在 Rust 中解析公式和图注

`helixtex::parse` 接收一条公式，返回 `Result<Vec<ParseNode>, String>`。
本仓库的开发版还提供 `parse_fragment`，接收[图注或公式](#解析图注和公式)，保留原文和结构化的诊断。
调用方决定字号、字体、颜色和绘制位置。
查公式写法见[按用途查命令](COMMANDS.md)，查具体名称见[字母命令清单](../src/commands.txt)。

## 第一次调用

需要 Rust 1.97.1 或更新版本。在调用方项目根目录按来源选择一条命令。

| 来源 | 安装命令 |
| --- | --- |
| GitHub 主分支 | `cargo add helixtex --git https://github.com/wang-q/helixtex.git` |
| crates.io 正式版 | `cargo add helixtex` |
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

## 解析图注和公式

`parse_fragment(input, mode)` 返回 `ParseResult<fragment::Fragment>`。图注用 `Mode::Text`，
公式正文用 `Mode::Math`。两种入口读到的数学节点和 `parse` 的返回值相同。
`Fragment::source()` 保留整段输入，`mode()` 给出初始模式，`parts()` 按原文顺序借出各部分。

```rust
use helixtex::{Mode, ParseNode, fragment::{MathStyle, Part}, parse_fragment};

let label = parse_fragment(r"面积 $\pi r^2$。", Mode::Text).unwrap();
let [Part::Text(title), Part::Math { range, style, body }, Part::Text(_)] = label.parts()
else { panic!("Expected an inline formula") };
assert_eq!(title, "面积 ");
assert_eq!(*style, MathStyle::Inline);
assert!(matches!(body[1], ParseNode::SupSub { .. }));
let expression = &label.source()[range.clone()];
assert_eq!(expression, r"\pi r^2");

let formula = parse_fragment(expression, Mode::Math).unwrap();
assert!(matches!(formula.parts(), [Part::Math { style: MathStyle::Inherit, .. }]));
```

`Part::Math` 中的 `range` 指向整段输入中的公式正文，不含正文模式的定界符。公式内部节点的 `loc`
相对这段正文计数。需要整段输入的位置时，将 `range.start` 加到节点区间的两端。
错误中的 `loc` 已经指向整段输入。参数有更精确的位置时保留该位置，否则指向出错的最内层命令。
例如 `α+x\\y` 中的非法换行从字节 4 开始。环境名不匹配时，位置指向结束命令 `\end`。
下一例直接用错误位置找到反斜杠。

```rust
use helixtex::{Mode, parse_fragment};

let input = r"结果 $\alpha+\bad$";
let error = parse_fragment(input, Mode::Text).unwrap_err();
assert_eq!(error.loc.unwrap().start, input.find(r"\bad").unwrap());
```

| 输入 | 公式样式 | 约束 |
| --- | --- | --- |
| 数学模式 `x^2` | `Inherit` | 调用方选择行内或行间样式 |
| 正文模式 `$x^2$` 或 `\(x^2\)` | `Inline` | 可以在正文中穿插多次，公式不能为空 |
| 正文模式 `\[x^2\]` | `Display` | 整个片段只有这一条公式，前后可有空白和注释 |

正文里的 `$$…$$` 会报错。正文与数学模式按各自的[命令表](../src/commands.txt)解析。
例如 `\textbf{结果 $x$}` 中的 `\textbf` 只作用于正文。要改变数学字面，在公式内写 `\mathbf{x}`。
在数学模式中写 `\mbox` 时按[公式文字盒](COMMANDS.md#公式中的文字盒)的规则读取盒中内容。

### 从宏参数取回原文

[化学式](COMMANDS.md#化学式与反应方程式)在正文里可以直接写成 `\ce{H2O}`。
独占片段时，`\ce` 或 `\cesplit` 使用 `Inherit`，与其他内容并列时用 `Inline`。
`\ce` 对应的 `range` 只覆盖花括号里的内容。`\cesplit` 有两个参数，范围覆盖整个命令。
在数学式内调用宏时，外层公式的范围保持不变。

宿主已经单独取得 `\ce` 的参数时，直接传给 `parse_argument`。这里的命令名省去反斜杠，
目前唯一的单参数入口是 `ce`。公式节点和错误位置都按传入的字节计数。

```rust
use helixtex::{Mode, fragment::{Part, parse_argument}, parse_fragment};

let direct = parse_argument("ce", "H2O").unwrap();
let full = parse_fragment(r"\ce{H2O}", Mode::Text).unwrap();
for (fragment, expected) in [(&direct, 0..3), (&full, 4..7)] {
    let [Part::Math { range, body, .. }] = fragment.parts() else { panic!() };
    assert_eq!(range, &expected);
    assert_eq!(&fragment.source()[range.clone()], "H2O");
    assert_eq!(body[0].type_name(), "ordgroup");
}
```

在 `Cl- ->[Cl-][Cl-] Cl-` 中，四个负电荷的 `loc` 依次为 `2..3`、`9..10`、`14..15` 和 `19..20`。
第二个和第三个分别属于箭头上方和下方的条件。宏包为了安排上下标插入的占位字形仍可指向整次调用。

### 正文命令和环境

| 内容 | 写法和边界 |
| --- | --- |
| 字重和斜体 | `\textbf{…}`、`\textmd{…}`、`\textit{…}`、`\textup{…}`、`\emph{…}`，作用到本组结束 |
| 字族 | `\textrm{…}`、`\textsf{…}`、`\texttt{…}`，`\textnormal{…}` 恢复初始字族的正常切面 |
| 特殊字符 | `\$`、`\%`、`\#`、`\&`、`\_`、`\{`、`\}`、`\textbackslash`、`\textasciicircum`、`\textasciitilde` |
| 空白 | 连续空白合为一个空格。`\ ` 显式留空，`~` 表示不换行空格。`%` 注释到行尾 |
| 换行与分段 | `\\`、`\\[2pt]`、`\newline` 换行，空行或 `\par` 分段 |
| 盒子 | `\mbox{A B}` 保留首尾空格。`\parbox[t]{6em}{A B}` 的宽度须为正数 |
| 表格 | `\begin{tabular}{lr}A&$x$\\B&$y$\end{tabular}`。`l`、`c`、`r` 指定列对齐，用竖线分列、`\hline` 标出横线 |
| 列表 | `itemize` 或 `enumerate` 环境中每项以 `\item` 开始，至少一项。自定义项目标签会报错 |

`\parbox` 和 `tabular` 可选 `[t]`、`[c]` 或 `[b]` 指定基线，默认居中。
长度保留数值与单位，允许 `em`、`pt`、`bp`、`mm`、`cm`、`in`。调用方换算长度、折行和排版。
正文模式最多接收 65,536 个 UTF-8 字节，分组和环境最多嵌套 32 层。
命令、公式、分组、表格列、行、单元格和列表项等共用 4,096 个结构计数。
各条公式的排版工作量与表格线合计不超过 65,536。公式内部的限制见[每条公式的资源限制](#每条公式的资源限制)。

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
调用[宏包](COMMANDS.md#化学式与反应方程式)的公式和直接传入的参数各限 65,536 个 UTF-8 字节。
整段输入共用 2,000,000 个宏包工作单位，计入展开、记号复制和模式匹配。
展开后的公式再经过普通公式解析器，仍受上表限制。
[内置宏展开预算](../src/macro_expander/budget.rs)和[语法树检查](../src/stack_safety.rs)分别计数。
它们没有约束整个进程的内存和运行时间。接收外部输入时，宿主还应根据使用场景限制请求大小。

[测试说明](TESTING.md)列出回归用例和复测方法。[发布核对](RELEASE_PLAN.md)说明怎样验证打包后的独立调用方。
