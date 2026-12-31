# 03 — Package as .dmg

```sh
cargo install cargo-packager --locked
```

`Cargo.toml`:

```toml
[package.metadata.packager]
before-packaging-command = "cargo build --release"
```

```sh
cargo packager --release
```

→ `target/release/rust-taskdeck_0.1.0_aarch64.dmg`

## Sending it

The app is not signed with a Developer ID, so macOS blocks it on any machine that
downloads the file:

```sh
xattr -dr com.apple.quarantine /Applications/Taskdeck.app
```

Or: System Settings → Privacy & Security → Open Anyway.
