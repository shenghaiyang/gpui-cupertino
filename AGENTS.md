# AGENTS.md

Guidance for coding agents working in this repository.

## What this is

`gpui-cupertino` is a Cupertino (macOS) design library for [GPUI](https://gpui.rs), following Apple's Human Interface Guidelines. It ships a component library plus a Gallery app that renders every component for visual review.

## Layout

| Path | Purpose |
|---|---|
| `crates/gpui-cupertino/` | The library: one file per component in `src/`, all re-exported flat from `lib.rs` |
| `crates/gpui-cupertino-gallery/` | Gallery app; one page per component under `src/pages/` |

## Commands

```sh
cargo build
cargo run -p gpui-cupertino-gallery
cargo clippy --all-targets
cargo fmt
```
