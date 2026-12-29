# SBOM

Software bill of materials for the fork `Terminal-Clients/fresh`, generated for `INFOSEC-30776`
(information-security request of 2026-12-04: describe where the software is used and provide manifests that a
scanner can read).

Commit: `c900774`. Binary version: `fresh 0.5.9+INFOSEC-30776` (see `binary-manifest.json`).
Re-check 2026-12-28: removed `crates/syntect-compat/Cargo.toml.orig` (false `regex@1.0` / CVE-2022-24713)
and updated `plist` to `5.2.2` (CVE-2026-148718, fixed in >= 5.1.2).

| File | Contents |
|---|---|
| `sbom/cyclonedx-fresh-c900774.json` | 987 components (full repository graph: Rust workspace, npm, fixtures) |
| `sbom/cyclonedx-fresh-desktop-c900774.json` | 216 unique components (`desktop/package-lock.json`) |
| `sbom/cyclonedx-fresh-npm-root-c900774.json` | 183 unique components (`package-lock.json`) |
| `sbom/binary-manifest.json` | Hardened fork binary identity, build command and SHA-256 |
| `sbom/direct-dependencies.md` | 188 direct runtime declarations, 221 total (runtime, dev, build) |

## Reproduce

```sh
SYFT_CHECK_FOR_APP_UPDATE=false syft dir:. \
  -o cyclonedx-json@1.6=sbom/cyclonedx-fresh-c900774.json \
  --source-name fresh --source-version 8ea7aae \
  --exclude './.git/**' --exclude './target/**' --exclude './node_modules/**' \
  --exclude './sbom/**' --exclude './tmp-build/**'
```

Versions: syft 1.57.2, CycloneDX 1.6 JSON. The desktop and root-npm CycloneDX files validate
against `bom-1.6.schema.json` with 0 errors (python-jsonschema 4.26.0); the full-graph CycloneDX
file is produced by syft 1.57.2 and is parsed by `osv-scanner` 2.7.1 (913 packages, no issues).

## Why a scanner may fail on this repository

The repository carries six lockfiles in four ecosystems, and a scanner that walks the tree has to
parse all of them:

- `Cargo.lock` (format version 4) - the real Rust graph;
- `package-lock.json` at the root and in `desktop/` (npm lockfileVersion 3) - docs tooling and the Electron
  desktop app;
- `bun.lock` (Bun's own text format) - Bun is used for the documentation site;
- `crates/fresh-editor/tests/fixtures/syntax_highlighting/Pipfile.lock`, `.../yarn.lock`, `.../go.mod` -
  **test fixtures** for the syntax highlighter, not dependencies of the product.

A tool that does not support `Cargo.lock` v4, the Bun format, or that chokes on the fixture lockfiles reports a
parse error for the repository as a whole.

Recommendation for the information-security scanner: scan the CycloneDX file (or `direct-dependencies.md` for the
direct set) instead of walking the repository for lockfiles.

## Current findings (2026-12-25)

- `osv-scanner` 2.7.1 on `.`: **No issues found** (0 advisories across `Cargo.lock`, `package-lock.json`, `bun.lock`).
- `npm audit` in `/` and in `desktop/`: **0 vulnerabilities**.
- `cargo deny` advisory exceptions (`deny.toml`): `ignore = []` — no silenced findings.

### Local dependency patches

Two unmaintained transitive crates were replaced with maintained local forks via `[patch.crates-io]` in the root
`Cargo.toml`. They are part of this fork's source tree and appear in the SBOM under their original crate names:

| Original crate | Local fork | Replacement |
|---|---|---|
| `syntect 5.3.0` | `crates/syntect-compat` | `yaml-rust` → `yaml-rust2 0.13.2`, `bincode` → `bitcode 0.6.9` (bundled assets re-encoded) |
| `ratatui-wgpu 0.6.0` | `crates/ratatui-wgpu-compat` | `rustybuzz`/`ttf-parser` → `harfrust 0.16.2` + `skrifa 0.50.0` |

## Fork binary vs. official release

Official releases are published from `sinelaw/fresh` (latest `v0.5.13`), not from this fork. The binary built here
from `Terminal-Clients/fresh` is marked with the semver build metadata `+INFOSEC-30776` so it cannot be confused
with an upstream binary:

```sh
cargo build --release --features web --bin fresh
target/release/fresh --version   # fresh 0.5.9+INFOSEC-30776
```

Its SHA-256, commit, build flags and SBOM references are recorded in `sbom/binary-manifest.json`.
