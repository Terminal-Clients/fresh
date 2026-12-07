# SBOM

Software bill of materials for the fork `Terminal-Clients/fresh`, generated for `INFOSEC-30776`
(information-security request of 2026-12-04: describe where the software is used and provide manifests that a
scanner can read).

Commit: `836272c`.

| File | Contents |
|---|---|
| `sbom/cyclonedx-fresh-836272c.json` | 898 components |
| `sbom/cyclonedx-fresh-desktop-836272c.json` | 223 components |
| `sbom/cyclonedx-fresh-npm-root-836272c.json` | 183 components |

`direct-dependencies.md` lists the direct declarations (runtime, dev, build) from `Cargo.toml` / `package.json`
at the same commit - the security report was about **direct** dependencies, and an SBOM alone mixes them with
transitive ones.

## Reproduce

```sh
syft dir:. -o cyclonedx-json@1.6=sbom/cyclonedx-fresh-836272c.json \
  --source-name fresh --source-version 836272c \
  --exclude './.git/**' --exclude './target/**' --exclude './node_modules/**' --exclude './sbom/**'
```

Versions: syft 1.57.2, CycloneDX 1.6 JSON. Every file validates against
`bom-1.6.schema.json` with 0 errors (python-jsonschema 4.26.0).

## Why a scanner may fail on this repository

The repository carries six lockfiles in four ecosystems, and a scanner that walks the tree has to
parse all of them:

- `Cargo.lock` (format version 4) - the real Rust graph;
- `package-lock.json` at the root and in `desktop/` (npm lockfileVersion 3) - docs tooling and the Electron
  desktop app;
- `bun.lock` (Bun's own text format) - Bun is used for the documentation site;
- `crates/fresh-editor/tests/fixtures/syntax_highlighting/Pipfile.lock` and `.../yarn.lock` - **test fixtures** for
  the syntax highlighter, not dependencies of the product.

A tool that does not support `Cargo.lock` v4, the Bun format, or that chokes on the fixture lockfiles reports a
parse error for the repository as a whole.

Recommendation for the information-security scanner: scan the CycloneDX file (or `direct-dependencies.md` for the
direct set) instead of walking the repository for lockfiles.

## Current findings (OSV database, 2026-12-07)

`osv-scanner` 2.7.1 parses the lockfiles of this repository without errors and reports **44** advisories in the
following packages:

| Package | Version | Advisories | Manifest |
|---|---|---|---|
| `tar` | `7.5.22` | 21 | `fresh/desktop/package-lock.json` |
| `requests` | `2.31.0` | 6 | `fresh/crates/fresh-editor/tests/fixtures/syntax_highlighting/Pipfile.lock` |
| `cross-spawn` | `7.0.6` | 3 | `fresh/desktop/package-lock.json` |
| `lodash` | `4.17.21` | 2 | `fresh/crates/fresh-editor/tests/fixtures/syntax_highlighting/yarn.lock` |
| `minimatch` | `11.0.1` | 2 | `fresh/desktop/package-lock.json` |
| `@vue/server-renderer` | `3.5.26` | 1 | `fresh/bun.lock` |
| `bincode` | `1.3.3` | 1 | `fresh/Cargo.lock` |
| `chrono` | `0.4.44` | 1 | `fresh/Cargo.lock` |
| `glob` | `7.2.3` | 1 | `fresh/desktop/package-lock.json` |
| `paste` | `1.0.15` | 1 | `fresh/Cargo.lock` |
| `rustybuzz` | `0.20.1` | 1 | `fresh/Cargo.lock` |
| `ttf-parser` | `0.25.1` | 1 | `fresh/Cargo.lock` |
| `vite` | `6.4.4` | 1 | `fresh/bun.lock` |
| `vite` | `6.4.4` | 1 | `fresh/package-lock.json` |
| `yaml-rust` | `0.4.5` | 1 | `fresh/Cargo.lock` |

Dev-only and test-fixture manifests are marked by their path; they are not part of the shipped artifact.

Two entries need a note for the security review:

- `paste 1.0.15` is **not** the upstream crate. `[patch.crates-io]` in `Cargo.toml` maps `paste` to the local shim
  `crates/paste-compat`, which wraps `pastey 0.2.3`; the lockfile keeps the old name and version so the dependents
  do not change.
- `tar`, `cross-spawn`, `minimatch` and `glob` come from `desktop/package-lock.json` (electron-builder and the
  Electron packaging toolchain). They run at build time and are not part of the shipped application.
