# 01 — Setup & init

2026-12-31

Install Rust:
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
→ rustc/cargo 1.101.0 + rustfmt, clippy.

Install Xcode (App Store), then Xcode → Settings → Components → Metal Toolchain → Download.

Init project:
```sh
cargo init
```
→ `Cargo.toml` (edition 2024) + `src/main.rs`.
