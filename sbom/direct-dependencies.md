# Direct dependencies

Generated for issue `INFOSEC-30776` (information-security request of 2026-12-04: usage description and
manifests for the fork). Transitive dependencies are not listed here - see the CycloneDX SBOM next to this
file.

- Commit: `836272c`
- Direct runtime dependencies: **189**
- All direct declarations (runtime, dev, build): **222**

- Counts are declarations: one package can be declared by several workspace crates and is counted once per declaration.

## Rust

| Package | Requirement | Kind | Declared in | Workspace |
|---|---|---|---|---|
| `anyhow` | `1.0.100` | runtime | `fresh-core` | yes |
| `fresh-js` | `0.5.9` | runtime | `fresh-core` | yes |
| `fresh-plugin-api-macros` | `0.5.9` | runtime | `fresh-core` | yes |
| `lsp-types` | `0.97` | runtime | `fresh-core` | yes |
| `regex` | `1.12` | runtime | `fresh-core` |  |
| `schemars` | `1.2` | runtime | `fresh-core` | yes |
| `serde` | `1.0` | runtime | `fresh-core` | yes |
| `serde_json` | `1.0` | runtime | `fresh-core` | yes |
| `ts-rs` | `12.0` | runtime | `fresh-core` | yes |
| `unicode-width` | `0.2` | runtime | `fresh-core` |  |
| `proptest` | `1.9` | dev | `fresh-core` |  |
| `anyhow` | `1.0.100` | runtime | `fresh-editor-core` | yes |
| `chardetng` | `0.1` | runtime | `fresh-editor-core` |  |
| `chrono` | `0.4.44` | runtime | `fresh-editor-core` |  |
| `crossterm` | `0.29.0` | runtime | `fresh-editor-core` |  |
| `dirs` | `6.0` | runtime | `fresh-editor-core` |  |
| `encoding_rs` | `0.8` | runtime | `fresh-editor-core` |  |
| `fresh-core` | `0.5.9` | runtime | `fresh-editor-core` | yes |
| `fresh-i18n` | `0.5.9` | runtime | `fresh-editor-core` | yes |
| `fresh-languages` | `0.5.9` | runtime | `fresh-editor-core` | yes |
| `jsonc-parser` | `0.34` | runtime | `fresh-editor-core` | yes |
| `libc` | `0.2` | runtime | `fresh-editor-core` |  |
| `nix` | `>=0.30, <0.32` | runtime | `fresh-editor-core` |  |
| `once_cell` | `1.20` | runtime | `fresh-editor-core` | yes |
| `pulldown-cmark` | `0.13` | runtime | `fresh-editor-core` |  |
| `ratatui` | `0.30.0` | runtime | `fresh-editor-core` |  |
| `regex` | `1.12` | runtime | `fresh-editor-core` |  |
| `regex-syntax` | `0.8` | runtime | `fresh-editor-core` |  |
| `schemars` | `1.2` | runtime | `fresh-editor-core` | yes |
| `serde` | `1.0` | runtime | `fresh-editor-core` | yes |
| `serde_json` | `1.0` | runtime | `fresh-editor-core` | yes |
| `sha2` | `0.10` | runtime | `fresh-editor-core` |  |
| `syntect` | `5.3` | runtime | `fresh-editor-core` |  |
| `tempfile` | `3.25` | runtime | `fresh-editor-core` |  |
| `tokio` | `1.51.6` | runtime | `fresh-editor-core` |  |
| `tracing` | `0.1` | runtime | `fresh-editor-core` | yes |
| `unicode-segmentation` | `1.12` | runtime | `fresh-editor-core` |  |
| `unicode-width` | `0.2` | runtime | `fresh-editor-core` |  |
| `windows-sys` | `0.61` | runtime | `fresh-editor-core` |  |
| `xattr` | `1.6` | runtime | `fresh-editor-core` |  |
| `onig` | `6.5` | dev | `fresh-editor-core` |  |
| `proptest` | `1.9` | dev | `fresh-editor-core` |  |
| `tempfile` | `3.25` | dev | `fresh-editor-core` |  |
| `serde_json` | `1.0` | build | `fresh-editor-core` | yes |
| `syntect` | `5.3` | build | `fresh-editor-core` |  |
| `alacritty_terminal` | `0.26` | runtime | `fresh-editor` |  |
| `anyhow` | `1.0.100` | runtime | `fresh-editor` | yes |
| `arboard` | `3.6` | runtime | `fresh-editor` |  |
| `async-trait` | `0.1` | runtime | `fresh-editor` |  |
| `base64` | `0.22` | runtime | `fresh-editor` |  |
| `chardetng` | `0.1` | runtime | `fresh-editor` |  |
| `chrono` | `0.4.44` | runtime | `fresh-editor` |  |
| `clap` | `4.5` | runtime | `fresh-editor` |  |
| `crossterm` | `0.29.0` | runtime | `fresh-editor` |  |
| `dirs` | `6.0` | runtime | `fresh-editor` |  |
| `encoding_rs` | `0.8` | runtime | `fresh-editor` |  |
| `fresh-core` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-editor-core` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-gui` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-i18n` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-input-parser` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-languages` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-plugin-runtime` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-ui` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-update` | `0.5.9` | runtime | `fresh-editor` | yes |
| `fresh-winterm` | `0.5.9` | runtime | `fresh-editor` | yes |
| `ignore` | `0.4` | runtime | `fresh-editor` |  |
| `include_dir` | `0.7` | runtime | `fresh-editor` |  |
| `interprocess` | `2.2` | runtime | `fresh-editor` |  |
| `jsonc-parser` | `0.34` | runtime | `fresh-editor` | yes |
| `libc` | `0.2` | runtime | `fresh-editor` |  |
| `lsp-types` | `0.97` | runtime | `fresh-editor` | yes |
| `nix` | `>=0.30, <0.32` | runtime | `fresh-editor` |  |
| `notify` | `8.2` | runtime | `fresh-editor` |  |
| `once_cell` | `1.20` | runtime | `fresh-editor` | yes |
| `open` | `5.3` | runtime | `fresh-editor` |  |
| `portable-pty` | `0.9` | runtime | `fresh-editor` |  |
| `pulldown-cmark` | `0.13` | runtime | `fresh-editor` |  |
| `ratatui` | `0.30.0` | runtime | `fresh-editor` |  |
| `regex` | `1.12` | runtime | `fresh-editor` |  |
| `schemars` | `1.2` | runtime | `fresh-editor` | yes |
| `serde` | `1.0` | runtime | `fresh-editor` | yes |
| `serde_json` | `1.0` | runtime | `fresh-editor` | yes |
| `sha1` | `0.11` | runtime | `fresh-editor` |  |
| `sha2` | `0.10` | runtime | `fresh-editor` |  |
| `syntect` | `5.3` | runtime | `fresh-editor` |  |
| `tempfile` | `3.25` | runtime | `fresh-editor` |  |
| `thiserror` | `2.0` | runtime | `fresh-editor` |  |
| `tokio` | `1.51.6` | runtime | `fresh-editor` |  |
| `tracing` | `0.1` | runtime | `fresh-editor` | yes |
| `tracing-subscriber` | `0.3.20` | runtime | `fresh-editor` |  |
| `trash` | `5.2.5` | runtime | `fresh-editor` |  |
| `unicode-segmentation` | `1.12` | runtime | `fresh-editor` |  |
| `unicode-width` | `0.2` | runtime | `fresh-editor` |  |
| `ureq` | `3.1.4` | runtime | `fresh-editor` |  |
| `uuid` | `1` | runtime | `fresh-editor` |  |
| `vt100` | `0.16` | runtime | `fresh-editor` |  |
| `vte` | `0.15` | runtime | `fresh-editor` |  |
| `which` | `8` | runtime | `fresh-editor` |  |
| `windows-sys` | `0.61` | runtime | `fresh-editor` |  |
| `ctor` | `>=0.6.3, <2` | dev | `fresh-editor` |  |
| `fresh-update` | `0.5.9` | dev | `fresh-editor` | yes |
| `insta` | `1.46` | dev | `fresh-editor` |  |
| `proptest` | `1.9` | dev | `fresh-editor` |  |
| `tempfile` | `3.25` | dev | `fresh-editor` |  |
| `tiny_http` | `0.12` | dev | `fresh-editor` |  |
| `unicode-segmentation` | `1.12` | dev | `fresh-editor` |  |
| `vt100` | `0.16` | dev | `fresh-editor` |  |
| `fresh-parser-js` | `0.5.9` | build | `fresh-editor` | yes |
| `winresource` | `0.1` | build | `fresh-editor` |  |
| `anyhow` | `1.0.100` | runtime | `fresh-gui` | yes |
| `block2` | `0.5` | runtime | `fresh-gui` |  |
| `crossterm` | `0.29.0` | runtime | `fresh-gui` |  |
| `fresh-core` | `0.5.9` | runtime | `fresh-gui` | yes |
| `muda` | `0.17` | runtime | `fresh-gui` |  |
| `objc2-foundation` | `0.2` | runtime | `fresh-gui` |  |
| `png` | `0.18` | runtime | `fresh-gui` |  |
| `ratatui` | `0.30.0` | runtime | `fresh-gui` |  |
| `ratatui-wgpu` | `0.5.0` | runtime | `fresh-gui` |  |
| `serde_json` | `1.0` | runtime | `fresh-gui` | yes |
| `tokio` | `1.51.6` | runtime | `fresh-gui` |  |
| `tracing` | `0.1` | runtime | `fresh-gui` | yes |
| `windows-sys` | `0.60` | runtime | `fresh-gui` |  |
| `winit` | `0.30` | runtime | `fresh-gui` | yes |
| `once_cell` | `1.20` | runtime | `fresh-i18n` | yes |
| `serde_json` | `1.0` | runtime | `fresh-i18n` | yes |
| `crossterm` | `0.29` | runtime | `fresh-input-parser` | yes |
| `fresh-winterm` | `0.5.9` | runtime | `fresh-input-parser` | yes |
| `libloading` | `>=0.8, <0.10` | runtime | `fresh-input-parser` |  |
| `nix` | `>=0.30, <0.32` | runtime | `fresh-input-parser` |  |
| `tracing` | `0.1` | runtime | `fresh-input-parser` | yes |
| `proptest` | `1.9` | dev | `fresh-input-parser` |  |
| `proc-macro2` | `1.0` | runtime | `fresh-js-macros` |  |
| `quote` | `1.0` | runtime | `fresh-js-macros` |  |
| `syn` | `2.0` | runtime | `fresh-js-macros` |  |
| `fresh-js-macros` | `0.5.9` | runtime | `fresh-js` | yes |
| `fresh-quickjs-sys` | `0.5.9` | runtime | `fresh-js` | yes |
| `rquickjs` | `0.11` | runtime | `fresh-js` | yes |
| `rquickjs-serde` | `0.5` | runtime | `fresh-js` | yes |
| `serde` | `1.0` | runtime | `fresh-js` | yes |
| `serde_json` | `1.0` | runtime | `fresh-js` | yes |
| `serde` | `1.0` | dev | `fresh-js` | yes |
| `tree-sitter` | `0.26.5` | runtime | `fresh-languages` | yes |
| `tree-sitter-go` | `0.25.0` | runtime | `fresh-languages` |  |
| `tree-sitter-highlight` | `0.26.3` | runtime | `fresh-languages` | yes |
| `tree-sitter-javascript` | `0.25.0` | runtime | `fresh-languages` |  |
| `tree-sitter-json` | `0.24.8` | runtime | `fresh-languages` |  |
| `tree-sitter-templ` | `2.2.0` | runtime | `fresh-languages` |  |
| `tree-sitter-typescript` | `0.23.2` | runtime | `fresh-languages` |  |
| `anyhow` | `1.0.100` | runtime | `fresh-parser-js` | yes |
| `oxc_allocator` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_ast` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_codegen` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_isolated_declarations` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_parser` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_semantic` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_span` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `oxc_transformer` | `0.128.0` | runtime | `fresh-parser-js` | yes |
| `serde_json` | `1.0` | runtime | `fresh-parser-js` | yes |
| `tempfile` | `3.25` | runtime | `fresh-parser-js` |  |
| `proc-macro2` | `1.0` | runtime | `fresh-plugin-api-macros` |  |
| `quote` | `1.0` | runtime | `fresh-plugin-api-macros` |  |
| `syn` | `2.0` | runtime | `fresh-plugin-api-macros` |  |
| `anyhow` | `1.0.100` | runtime | `fresh-plugin-runtime` | yes |
| `fresh-core` | `0.5.9` | runtime | `fresh-plugin-runtime` | yes |
| `fresh-js` | `0.5.9` | runtime | `fresh-plugin-runtime` | yes |
| `fresh-parser-js` | `0.5.9` | runtime | `fresh-plugin-runtime` | yes |
| `fresh-plugin-api-macros` | `0.5.9` | runtime | `fresh-plugin-runtime` | yes |
| `jsonc-parser` | `0.34` | runtime | `fresh-plugin-runtime` | yes |
| `lsp-types` | `0.97` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_allocator` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_ast` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_codegen` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_diagnostics` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_parser` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `oxc_span` | `0.128.0` | runtime | `fresh-plugin-runtime` | yes |
| `rquickjs` | `0.11` | runtime | `fresh-plugin-runtime` | yes |
| `serde` | `1.0` | runtime | `fresh-plugin-runtime` | yes |
| `serde_json` | `1.0` | runtime | `fresh-plugin-runtime` | yes |
| `tokio` | `1.51.6` | runtime | `fresh-plugin-runtime` | yes |
| `tracing` | `0.1` | runtime | `fresh-plugin-runtime` | yes |
| `ts-rs` | `12.0` | runtime | `fresh-plugin-runtime` | yes |
| `bindgen` | `0.72` | build | `fresh-quickjs-sys` |  |
| `cc` | `1.2` | build | `fresh-quickjs-sys` |  |
| `unicode-linebreak` | `0.1` | runtime | `fresh-ui` |  |
| `unicode-segmentation` | `1.12` | runtime | `fresh-ui` |  |
| `unicode-width` | `0.2` | runtime | `fresh-ui` |  |
| `crossterm` | `0.29` | dev | `fresh-ui` | yes |
| `proptest` | `1.9` | dev | `fresh-ui` |  |
| `base64` | `0.22` | runtime | `fresh-update` |  |
| `flate2` | `1` | runtime | `fresh-update` |  |
| `libc` | `0.2` | runtime | `fresh-update` |  |
| `serde` | `1.0` | runtime | `fresh-update` | yes |
| `serde_json` | `1.0` | runtime | `fresh-update` | yes |
| `sha2` | `0.10` | runtime | `fresh-update` |  |
| `tar` | `0.4.46` | runtime | `fresh-update` |  |
| `toml` | `0.8` | runtime | `fresh-update` |  |
| `tracing` | `0.1` | runtime | `fresh-update` | yes |
| `ureq` | `3.1.4` | runtime | `fresh-update` |  |
| `xz2` | `0.1` | runtime | `fresh-update` |  |
| `zip` | `9.0.5` | runtime | `fresh-update` |  |
| `tempfile` | `3.25` | dev | `fresh-update` |  |
| `tiny_http` | `0.12` | dev | `fresh-update` |  |
| `crossterm` | `0.29` | runtime | `fresh-winterm` | yes |
| `tracing` | `0.1` | runtime | `fresh-winterm` | yes |
| `windows-sys` | `0.61` | runtime | `fresh-winterm` |  |
| `pastey` | `0.2.3` | runtime | `paste` |  |
| `rquickjs` | `=0.11.0` | runtime | `compat-ng` |  |
| `serde_json` | `1.0` | runtime | `compat-ng` | yes |
| `bindgen` | `0.72` | build | `fresh-quickjs-sys` |  |
| `cc` | `1.2` | build | `fresh-quickjs-sys` |  |
| `fresh-quickjs-sys` | `path:../fresh-quickjs-sys` | runtime | `fresh-quickjs` |  |
| `serde_json` | `1.0` | runtime | `fresh-quickjs` | yes |

## npm

| Package | Requirement | Kind | Declared in | Workspace |
|---|---|---|---|---|
| `playwright` | `1.61.1` | dev | `fresh-web-ui-test` |  |
| `electron` | `44.9.1` | dev | `fresh-desktop` |  |
| `electron-builder` | `26.15.3` | dev | `fresh-desktop` |  |
| `playwright-core` | `1.61.1` | dev | `fresh-desktop` |  |
| `feed` | `^4.2.2` | dev | `fresh-docs` |  |
| `vitepress` | `^1.6.4` | dev | `fresh-docs` |  |
| `express` | `^4.19.2` | runtime | `inventory-api` |  |
| `pg` | `^8.11.5` | runtime | `inventory-api` |  |
| `supertest` | `^7.0.0` | dev | `inventory-api` |  |
