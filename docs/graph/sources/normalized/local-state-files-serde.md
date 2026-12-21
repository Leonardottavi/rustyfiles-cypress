---
source-title: serde.rs attribute and enum guides; serde_json 1.0.157 docs; RUSTSEC-2026-0649 and -0650
source-url: https://serde.rs/container-attrs.html ; https://serde.rs/field-attrs.html ; https://serde.rs/variant-attrs.html ; https://serde.rs/attr-flatten.html ; https://serde.rs/enum-representations.html ; https://docs.rs/serde_json/1.0.157/serde_json/fn.from_reader.html ; https://docs.rs/serde_json/1.0.157/serde_json/struct.Deserializer.html ; https://api.osv.dev/v1/vulns/RUSTSEC-2026-0649 ; https://api.osv.dev/v1/vulns/RUSTSEC-2026-0650
source-maintainer: serde-rs; RustSec
source-version-coverage: "serde 1.0.230, serde_json 1.0.157 (workspace lock); serde.rs unversioned"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch returned summaries, no whole pages held
reliability: official
---

# serde compatibility practice for persisted files

## Tolerating older and newer files
- Self-describing formats ignore unknown fields by default. `deny_unknown_fields` turns a newer
  file into a load failure for an older build; it cannot be used with `flatten`.
- Missing field: `#[serde(default)]` (field or struct) or `default = "path"`. Without it a new
  non-`Option` field makes old files fail to load.
- Renames: keep old spellings with `alias` (read only); `rename` changes what is written.
- Round-tripping unknown keys: a `#[serde(flatten)]` map captures and rewrites them. Without it a
  load-and-save by an older build drops them (follows from the default above).
- Enums: an unknown variant is a load error unless there is a unit variant marked `#[serde(other)]`,
  which works only on internally or adjacently tagged enums.
- `untagged` takes the first variant that fits and gives poor errors.
- `skip` fields load as their default; `skip_serializing_if` needs a matching `default`.
- `try_from` validates while loading.

## serde_json behaviour
- `from_reader` does not buffer; wrap a `File`, or read all and use `from_str`/`from_slice`, which
  the docs say is usually faster. It expects end of stream after the value.
- Nesting is limited to 128 levels; `disable_recursion_limit` (feature `unbounded_depth`) risks
  stack overflow, including later in `Drop`/`Debug`.

## Advisories (both published 2026-12-06, fixed in 1.0.157)
- RUSTSEC-2026-0649: `RawValue` deserialised from a `Map<String, Value>` holding untrusted data is
  not validated (JSON injection). Affects 1.0.131 to 1.0.156.
- RUSTSEC-2026-0650: parsing `Value` from untrusted input with the private RawValue key bypasses the
  depth limit (stack overflow). Affects 1.0.29 to 1.0.156. A third-party write-up
  (https://corgea.com/research/serde-json-1-0-157-rawvalue-stack-overflow-json-injection-december-2026)
  says it needs the `raw_value` feature; not confirmed from the advisory.

## Against the locks
- Workspace and `fuzz/`: serde_json 1.0.157, fixed.
- **`crates/rf-mac/Cargo.lock` (macOS build): serde_json 1.0.154, inside both affected ranges.**
  Whether `raw_value` is enabled in that graph was not checked. No manifest in the repository names
  it, but a dependency could enable it.
