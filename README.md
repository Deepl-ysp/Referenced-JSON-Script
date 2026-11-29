# RJS — Referenced JSON Script

RJS is an independent scripting/data-description language and runtime. This standalone project reads plaintext UTF-8 `.rjs` and `.json` files. It does not depend on VLG, Tauri, an application framework, or a decryption layer.

> The encrypted RJS integration retained by VLG is a separate project/integration. This standalone crate does not replace it.

## Documentation

- [简体中文文档](docs/zh-CN/README.md)
- [English documentation](docs/en/README.md)
- [日本語ドキュメント](docs/ja/README.md)
- [Documentation index](docs/README.md)

## Quick start

```bash
cargo build --release
cargo run -- examples/character-list.rjs --pretty
```

For Rust library usage, supported syntax, import rules, type checking scope, VS Code support, and current limitations, see the language-specific documentation above.

## Project layout

- `src/` — Rust lexer, syntax parser, AST, evaluator, public library API, and CLI.
- `examples/` — plaintext RJS and JSON examples.
- `vscode/` — VS Code extension and its Language Server Protocol process.
- `docs/` — Chinese, English, and Japanese documentation.

## Requirements

- Rust toolchain supporting Edition 2024.
- Node.js 18+ and npm for the VS Code extension.

## Independence boundary

- Standalone uses ordinary filesystem paths and plaintext UTF-8 files.
- Standalone does not decrypt resources.
- VLG's existing encrypted RJS integration must keep its original resource-reading and decryption pipeline.
