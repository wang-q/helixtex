# HelixTeX 仓库工作准则

- 中文交流，中文编写 docs 和本文件。README、CHANGELOG、代码注释、错误、示例输出和 Git 提交信息用英文。
- 本包只解析数学公式。字体、排版、绘制和宿主语言留给调用方。只用标准库，不使用 unsafe。增加依赖前先征得同意。
- 开工前检查 git status。行为变更先用测试复现，再修改实现。公开接口测试放 tests，内部实现测试放相应模块。
- 公开命令登记在 src/commands.txt。扩充语法时同步核对命令检查、内置模板、语法树、错误位置和资源限制。未知语法报错。
- 提交前按 docs/RELEASE_PLAN.md 运行检查。版本由用户手工管理，开发变更记在 CHANGELOG 的 Unreleased 下。
- 核对暂存范围和 git diff --cached --check。用英文提交信息文件和 git commit -F 提交。不重写历史，未经授权不推送、不打标签、不发布。
