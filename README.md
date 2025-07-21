# rust-web-app
Rust Axum 生产级编程

# Rust Axum 完整课程源代码

代码已更新至 AXUM 0.7 [标签: axum-06-to-07](https://github.com/jeremychone-channel/rust-axum-course/releases/tag/axum-06-to-07)

本仓库包含 Rust Axum 完整课程的源代码，课程可在 [YouTube](https://youtube.com/watch?v=XZtlD_m59sM&list=PL7r-PXl6ZPcCIOFaL7nVHXZvBmHNhrh_Q) 上观看。代码采用 MIT 或 Apache 许可证，可免费使用。

完整的 Rust Web 应用生产蓝图课程和仓库位于 https://rust10x.com/web-app（YouTube 视频：[第01集 - Rust Web 应用 - 从课程到生产编程](https://youtube.com/watch?v=3cA_mk4vdWY&list=PL7r-PXl6ZPcCIOFaL7nVHXZvBmHNhrh_Q)）

重要提示：请确保刷新此仓库。我为 `AUTH_TOKEN` 的 `cookie.add` 实现了一个修复（详见下方注释部分）。

这里有一个由 [@FloWi](https://github.com/FloWi) 制作的[按章节分叉版本](https://github.com/FloWi/rust-axum-course)。非常感谢！

## 启动数据库

```sh
# 启动 postgresql 服务器 docker 镜像：
docker run --rm --name pg -p 5432:5432 \
   -e POSTGRES_PASSWORD=welcome \
   postgres:17

# （可选）在 pg 上启动 psql 终端。
# 在另一个终端（标签页）中运行 psql：
docker exec -it -u postgres pg psql

# （可选）让 pg 打印所有 sql 语句。
# 在上面启动的 psql 命令行中执行。
ALTER DATABASE postgres SET log_statement = 'all';
```

## 开发（REPL）

```sh
# 终端 1 - 运行服务器。
cargo watch -q -c -w src/ -x "run"

# 终端 2 - 运行测试。
cargo watch -q -c -w examples/ -x "run --example quick_dev"
```

## 运行应用
```bash
RUST_LOG=info cargo watch -q -c -w src/ -x "run"
```

## 运行测试
```bash
cargo watch -q -c -w examples/ -x "run --example quick_dev"
```

## 开发

```sh
# 终端 1 - 运行服务器。
cargo run

# 终端 2 - 运行测试。
cargo test quick_dev -- --nocapture
```

## 开发（监视模式）

> 注意：使用 `cargo install cargo-watch` 安装 cargo watch。

```sh
# 终端 1 - 运行服务器。
cargo watch -q -c -w crates/services/web-server/src/ -w crates/libs/ -w .cargo/ -x "run -p web-server"

# 终端 2 - 运行 quick_dev。
cargo watch -q -c -w crates/services/web-server/examples/ -x "run -p web-server --example quick_dev"
```

## 开发（替代方案）

```sh
# 终端 1 - 运行服务器。
cargo run -p web-server

# 终端 2 - 运行测试。
cargo run -p web-server --example quick_dev
```

## 单元测试（监视模式）

```sh
cargo watch -q -c -x "test -- --nocapture"

# 使用过滤器的特定测试。
cargo watch -q -c -x "test -p lib-core test_create -- --nocapture"
```

## 单元测试

```sh
cargo test -- --nocapture

cargo watch -q -c -x "test -p lib-core model::task::tests::test_create -- --nocapture"

# 测试 : async fn test_create_ok() -> Result<()> 
cargo watch -q -c -x "test test_create_ok -- --nocapture"
```

## 工具

```sh
cargo run -p gen-key
```

## 注释

- 重要 - 对于 `AUTH_TOKEN` cookie，请确保调用 `cookie.set_path("/");`。参见提交 [- 修复 AUTH_TOKEN cookie 问题](https://github.com/jeremychone-channel/rust-axum-course/commit/0bcde6fd1e49e605e9352031538cceda9e4287eb)
- `tests/quick_dev.rs` 文件已移动到 `examples/quick_dev.rs`（代码相同），因为这样更合适，并且似乎解决了在 Windows 上同时运行 `test` 和 `run` 的限制。
- 在我的 Fedora Linux 环境中，对于 cargo watch（最新版本 8.4.0）需要使用 `--poll` 标志 - 服务器和测试都需要。
没有它就不会更新。[参见 #1](https://github.com/jeremychone-channel/rust-axum-course/issues/1)
- 确保使用 `axum` 版本 `0.6.16` 或更高版本，因为版本 `0.6.15` 在静态路由方面有一个错误。
- 这里有一个由 [@FloWi](https://github.com/FloWi) 制作的[按章节分叉版本](https://github.com/FloWi/rust-axum-course)。非常感谢！

此仓库可在 [GitHub](https://github.com/jeremychone-channel/rust-axum-course) 上找到。