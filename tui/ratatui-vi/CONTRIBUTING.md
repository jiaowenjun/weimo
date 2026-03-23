# 贡献指南

欢迎提交 Issue / PR。

## 开发环境

- Rust edition：2021（见 Cargo.toml）

## 开发与检查

```bash
cargo fmt --all
cargo clippy --all-targets --all-features
cargo test --all
```

建议额外跑一遍“纯内核”配置，确保关闭默认 features 也能通过：

```bash
cargo clippy --all-targets --no-default-features
cargo test --all --no-default-features
```

## 变更约定

- 新增/修改按键行为：优先补充或更新单元测试（主要集中在 `src/vi.rs` 的 tests）。
- 新增对外 API：需要更新 README 中的 “API 概览 / 快速开始”。
- 修改 demo 行为：需要同步更新 README 的 Demo 章节与按键说明。
