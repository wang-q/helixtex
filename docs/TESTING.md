# 公式和片段解析测试

在仓库根目录运行 `cargo test --locked`。只改分式时，先运行
`cargo test --locked --test grammar fractions::`，核对实际运行的测试名和数量。

[语法测试](../tests/grammar/main.rs)共用一个集成测试程序。各模块分别检查参数归属、定界符、
矩阵与对齐、分式、内置宏和运算符。等价写法只比较相关字段，例如上下标交换顺序后仍附着在同一底数上。
[阵列测试](../tests/grammar/arrays.rs)核对列格式、空单元格、横竖线和工作量。
[文字盒测试](../tests/grammar/boxes.rs)核对空格、连字和盒内数学公式的作用范围。
[片段测试](../tests/fragments.rs)从正文和数学两种模式解析相同的公式，逐项核对公式树、定界符样式和原文范围。
在分组、表格和列表中放入公式时，还检查整段输入的错误位置、命令作用域和累计工作量。
改动片段语法时，先运行 `cargo test --locked --test fragments`。
[宏包测试](../src/package/tests.rs)先用不含化学记号的定义核对参数代入、局部赋值、条件、向前查看和记号匹配，
再修改内存中一份 `mhchem.sty` 的箭头规则，检查结果是否随定义变化。
[化学式测试](../tests/chem.rs)核对正文、公式和独立参数中的节点、错误位置、命令作用域和累计展开限制。
改动宏包时先运行 `cargo test --locked --lib package::tests` 和 `cargo test --locked --test chem`。
[位置测试](../tests/parse.rs)按原始 UTF-8 字节区间取回输入片段。
[Unicode 测试](../tests/unicode.rs)核对组合重音的层次、上下标方向和字符顺序。

[入口测试](../src/registry.rs)逐条读取公开命令，为需要上下文的命令补足环境或参数。
数学命令分别交给 `parse` 和独占片段的行间公式，核对返回的节点和位置。正文命令在对应环境和分组中检查。
新增命令还要在对应模块写出预期节点和错误输入。
[字符分解测试](../src/unicode/accents.rs)的期望值按 Unicode 14.0 的 NFD 分组，
另列特殊基字符与组合标记。分解表有映射的字符，未必能把每个组合标记都转成数学重音。

安装了 cargo-llvm-cov 和 llvm-tools-preview 时，用下面的命令复测行覆盖率。
统计包括库的单元测试和集成测试对库源码的执行，不含文档示例。
打包和独立调用方的检查见[发布核对](RELEASE_PLAN.md)。

```sh
cargo llvm-cov --locked --lib --tests --summary-only --fail-under-lines 95
cargo llvm-cov report --html
```

## 文档示例

`cargo test --locked command_guide_examples_parse` 逐行解析[命令页](COMMANDS.md)各表第二列中用反引号括起的公式。
新增示例时，第二列只写一条完整公式。需要检查返回的节点或报错时，在对应语法模块补断言。
`cargo test --locked --doc` 运行 README 和公开接口的 Rust 示例。
[发布核对](RELEASE_PLAN.md)另用独立调用方验证接入指南，并将 README 的 Rust 代码块作为完整的 `main.rs` 运行。

## 两个项目共同采用的测试

两个或更多参考项目都采用的测试要在 HelixTeX 中覆盖。同一项目中的多份文件只计一次。
[共享输入](../tests/grammar/shared.rs)同时检查公式入口与数学模式片段。非空、未含美元符号的有效公式还会放进正文模式，
比较各顶层节点的种类和顺序。末尾的注释在关闭定界符之前换行。
RaTeX 的对照文件复用了部分 KaTeX 例子，两个项目都采用同一输入并不表示两者独立验证过结果。

在本地备齐下表七个仓库后，运行 `python3 tools/shared_cases.py --check`。
不带 `--check` 时逐条列出输入、各项目的文件名与行号。
更新参考源码后，按报告复核新增和失去来源的记录，保留仍有意义的回归测试。
检查器读取测试中的字面量、TeX 文件和对照清单，按完整的命令词元比较数学空白的差异。
动态拼接的公式、循环生成的用例和不同输入表达的同一规则仍需对照源码人工核对。

[共同输入清单](../tests/grammar/shared.tsv)每行依次写预期结果、项目名和输入，用制表符分开。
`␀` 表示空输入，`␊` 和 `␉` 表示换行和制表符。成功时核对顶层节点的顺序，`empty` 表示空树，
以 `!` 开头的预期核对错误信息中的关键字。白名单外的命令按拒绝输入检查。
初始清单以本项目解析结果为回归基线。涉及参数归属、错误位置和嵌套结构的共同规则，
另在[结构测试](../tests/grammar/shared.rs)和各语法模块中按参考断言检查。
运行 `cargo test --locked --test grammar shared::` 无需下载参考项目。

本次核对使用 KaTeX `2b6468e`、MathJax-src `df47dee`、RaTeX `f04aba5`、
latex2mathml `cc118d6`、MiTeX `4a5fefb`、tex2math `6f9a213` 和 texmath `688e348`。

## 分轮补充回归测试

每轮选择一组新的语法组合，先运行受影响的测试程序，再运行 `cargo test --locked`。
记录新增用例首次运行的结果。发现问题后保留复现用例，修复并复测，连续通过的轮数归零。
连续两轮新增测试都没有发现问题且全量测试通过，才考虑结束。重复执行已有测试不计入轮数。

比较等价写法时要检查节点内容。例如 `\dots ∑` 与 `\dots \sum` 应选用相同的省略号，
`\bm{+}` 要保留二元运算符的间距类别。检查嵌套时同时核对内外两层，例如内层矩阵的列对齐、
行距和横线各自独立，外层矩阵的下一行仍沿用外层设置。

## 修改解析器时查哪里

| 改动 | 实现位置 | 回归检查 |
| --- | --- | --- |
| 公开名称、参数类型和模式 | [白名单](../src/commands.txt)、[注册规则](../src/registry.rs) | 逐条解析公开命令，检查函数名是否被宏遮住 |
| 命令行为 | [按功能分组的处理函数](../src/functions/mod.rs) | 检查节点字段、缺失参数和非法上下文 |
| 表达式与分组 | [表达式循环](../src/parser.rs)、[参数](../src/parser/arguments.rs)、[上下标](../src/parser/atom.rs)、[符号](../src/parser/symbol.rs) | 检查中缀分式两侧、参数归属、嵌套上限和源码区间 |
| 环境与换行 | [环境入口](../src/functions/environment.rs)、[行列解析](../src/environments.rs) | 核对嵌套环境结束后恢复外层范围 |
| 随包的宏 | [入口检查](../src/package/input.rs)、[宏执行](../src/package/mod.rs)、[源位置](../src/package/positions.rs) | 用同一参数检查图注、公式和简写入口，比较分组、字形类别、命令作用域和展开限制 |
| 模板与资源限制 | [展开器](../src/macro_expander.rs)、[模板](../src/macro_expander/template.rs)、[预算](../src/macro_expander/budget.rs) | 核对模板内部操作不可直接输入，超限后新公式仍可解析 |

## 容易漏掉的边界

- 用原始输入的 UTF-8 字节区间取回宏生成的符号。`\iff` 的箭头指向整个 `\iff`，
  `\Braket{x|\R|β}` 中的两个参数字符仍指向各自的位置，展开出的 `R` 指向 `\R`。
- 在上下标之间插入含未知命令的注释，分别用 LF、CRLF 和 CR 结束该行。
  下一行的上标要保留，注释外的未知命令仍按原始位置报错。
- Unicode 上下标和组合重音共用一个词元。转换上下标时保留后面的标记；
  拉丁字母按重音解析，无法解析的带重音数字报错。

- 矩阵末尾的 `&` 增加一个空单元格。`a\\z&` 的两行分别有一格和两格，第二行仍含 `z`。
  `a\\` 只有一行。用 `smallmatrix` 和 `\substack` 复查末尾换行时，还要保留中间的空行和显式的 `{}`。
- `\sqrt[{i}{j}]x` 的根指数有两个独立的组。组内的 `]` 不结束可选参数。
  `\frac23^4` 的上标属于分式，`\frac2^34` 缺少合法的第二个参数。
- `\above` 的尺寸允许符号和数字之间、数字和单位之间有空白。`{- .5 pt}` 合法，
  `{1 2pt}` 不能拼成 `12pt`。同一规则也用于矩阵行距和 `\genfrac` 的横线宽度。
- `\Braket` 按 MathJax 的双线写法保留 `||` 与 `\|`，两者都生成一个 `\middle\Vert`。
  KaTeX 的 `\Braket` 模板将双线映成单线，不能直接用作这条断言的期望值。
  `\Set` 只替换第一个顶层分隔符，`\set` 只替换第一个顶层字面 `|`。

## 参考源码

本地的 `ref/` 由 Git 忽略。运行测试、构建和打包都无需下载这些仓库。
对照时先核对命令清单，再按 HelixTeX 的语法树写断言。排版快照和文档命令不属于这里的测试范围。
MathJax 与 RaTeX 共有 88 条含 `\ce` 的输入。用 mhchem 4.10 的 `version=4` 核对这批输入时，
84 条得到公式，两条用到了不支持的 `\ca`，另两条由宏包报告意外输入。

| GitHub 仓库 | 仓库内的入口 | 适合核对的内容 |
| --- | --- | --- |
| KaTeX/KaTeX | `test/katex-spec.ts` | 等价写法、上下标和错误输入 |
| mathjax/MathJax-src | `testsuite/tests/input/tex/Ams.test.ts`、`Braket.test.ts` 及其快照 | 分式参数、矩阵、对齐和双竖线 |
| mitex-rs/mitex | `crates/mitex-parser/tests/` | 参数归属和组合测试 |
| twn39/tex2math | `src/tests/depth_test.rs` | 嵌套上限 |
| erweixin/RaTeX | `crates/ratex-parser/src/tests.rs`、`crates/ratex-parser/tests/expansion_allocations.rs` | 重音嵌套深度、非拉丁字符和宏展开时的分配量 |
| jgm/texmath | `test/regression/` | 用短公式复现问题 |
| roniemartinez/latex2mathml | `tests/test_tokenizer.py`、`tests/test_walker.py`、`tests/test_converter.py` 的 `test_empty_cell_is_a_cell` | 词元边界、树结构和空单元格 |
