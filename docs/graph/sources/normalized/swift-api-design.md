---
source-title: Swift API Design Guidelines
source-url: https://www.swift.org/documentation/api-design-guidelines/
source-maintainer: Swift project (swift.org)
source-version-coverage: "unversioned, as served 2026-12-21"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch returned a summary, no whole page held
reliability: official
---

# Swift API design

- Clarity at the point of use beats brevity. Judge a name by its call site.
- Omit words that repeat type information; name by role (`greeting`, not `string`); add a noun where
  the type is weak (`Any`, `String`).
- No side effects: noun phrase (`distance(to:)`). Side effects: imperative verb (`sort()`).
- Mutating pairs: `sort()`/`sorted()`, `stripNewlines()`/`strippingNewlines()`,
  `union()`/`formUnion()`.
- Booleans read as assertions (`isEmpty`). Capability protocols end `-able`/`-ible`/`-ing`.
- Factory methods start with `make`.
- UpperCamelCase types and protocols, lowerCamelCase everything else.
- Labels: omit when arguments are interchangeable; value-preserving conversions omit the first,
  narrowing ones label it; a prepositional phrase labels from the preposition; otherwise label.
- Prefer methods to free functions; prefer defaulted parameters (placed last) to method families.
- Every declaration gets a doc comment starting with a one-fragment summary. Document the
  complexity of any computed property that is not O(1).
- Do not: overload on return type only; use obscure terms or non-standard abbreviations; give a
  term of art a new meaning.
