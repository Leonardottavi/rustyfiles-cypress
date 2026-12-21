---
source-title: TOML 1.0.0 and 1.1.0 specifications; toml-lang and toml-rs changelogs; toml 0.9.12 docs
source-url: https://toml.io/en/v1.0.0 ; https://toml.io/en/v1.1.0 ; https://github.com/toml-lang/toml/blob/main/CHANGELOG.md ; https://github.com/toml-rs/toml/blob/main/crates/toml/CHANGELOG.md ; https://docs.rs/toml/0.9.12+spec-1.1.0/toml/
source-maintainer: TOML project; toml-rs
source-version-coverage: "TOML 1.0.0 and 1.1.0; crate toml 0.9.12+spec-1.1.0 (workspace Cargo.lock)"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch returned summaries, no whole pages held
reliability: official
---

# TOML as used for settings and state

## Which spec
The locked crate for rf-settings, rf-win and rf-app is `toml 0.9.12+spec-1.1.0`: it **reads TOML
1.1**, not only 1.0 (parsing support added in 0.9.10). The lock also holds toml 0.8.23 and 1.2.3 for
other dependents. `crates/rf-mac/Cargo.lock` holds 1.2.1.

## Rules (both versions)
- UTF-8 only. A key or table defined twice is an error; bare and quoted spellings are one key.
- Integers: 64-bit signed is required in 1.0, recommended minimum in 1.1; lossy values must error.
- No null value. An absent key is how absence is written.
- Dotted keys and `[table]` headers must not redefine each other's tables.

## 1.1 additions (released 2025-12-18)
Multi-line inline tables with trailing comma; `\e` and `\xHH` escapes; optional seconds in times.
A file using these fails in a 1.0-only reader, including older copies of this program built on a
pre-0.9.10 parser.

## Crate pitfalls (0.9.x)
- Since 0.9.0 key order is not preserved by `from_str`/`Deserializer` without the `preserve_order`
  feature. A read-and-rewrite can reorder a hand-edited file.
- `impl FromStr for Value` parses a value, not a document; parse documents as `toml::Table`.
- 0.9.11 fixed full-range `u64` serialisation; 0.9.12 fixed a panic on a malformed radix integer.
- Comments are not kept by serde round-trips (general serde behaviour, not from these pages); format
  preservation is what `toml_edit` is for.

## Advisories
A web search found no RustSec advisory for `toml` or `toml_parser`. This is not a `cargo audit` run.
