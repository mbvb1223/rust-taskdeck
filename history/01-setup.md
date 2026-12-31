# 01 — Setup & init

2026-12-31

## 1. Rust

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

→ rustc/cargo 1.101.0 + rustfmt, clippy

## 2. Xcode

Install from App Store, then: Xcode → Settings → Components → Metal Toolchain → Download

## 3. Project

```sh
cargo init
```

→ `Cargo.toml` (edition 2024) + `src/main.rs`

## 4. GPUI

```sh
cargo add gpui gpui_platform --features gpui_platform/font-kit
```

→ `gpui 0.3.0`, `gpui_platform 0.3.0`

`font-kit` = text rendering on macOS. Skipped `wayland`/`x11` from the docs — Linux only.
