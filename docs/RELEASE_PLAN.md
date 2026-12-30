# 发布核对

## 推送前

在 HelixTeX 仓库根目录执行下列检查。打包时工作区应干净。
`main` 的推送会触发 Build 和 Pages，发布工作流只在标签上创建 GitHub Release。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo +1.97.1 test --locked
cargo build --locked --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo package --locked
sh tools/consumer.sh
```

`tools/consumer.sh` 在临时目录中用打包产物编译独立调用方，核对命令清单和许可证，
核对 README 程序的输出，并编译运行[接入指南](GUIDE.md)中的 Rust 示例。

## 发布前

1. 确认注册表包名为 `helixtex`，源码仓库为 `wang-q/helixtex`。核对
   `Cargo.toml` 的最低 Rust 版本、README 与接入指南的安装说明。
2. 维护者选定版本后，核对 `release.toml` 的替换结果。README 的
   `Current release` 行应与包版本一致，CHANGELOG 应保留新的
   `Unreleased` 节，并在下一节以 `版本号 - YYYY-MM-DD` 开头列出发布说明。
3. 在待发布提交上重新执行上面的检查，再运行 `cargo publish --locked --dry-run`。
   核对 `cargo package --locked --list` 中的示例、文档、命令表和许可证。
   确认没有打入 `ref/` 或本地构建产物。

## 发布后

仅在维护者授权后发布和打标签。注册表中的包与 `v版本号` 标签必须来自同一个干净提交。
标签工作流用 `tools/release.py` 比对注册表压缩包里的提交号，提取 CHANGELOG
中首个已发布版本的说明。若工作流失败，先核对包、标签和工作流日志。

在空项目中用 `cargo add helixtex` 安装，运行 [README 示例](../README.md#parse-a-formula)，
核对实际解析到的版本、docs.rs 接口页和 GitHub Release。HelixLang 的依赖更新在它自己的仓库中处理。
