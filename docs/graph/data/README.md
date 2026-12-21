# Data

What the project stores, and in which form. No database, dataset, pipeline or
migration framework was found: state is a set of local files.

- `local-state-files.md`: every persisted file found, its format, its version
  rule and what happens when it is broken. Owner: `subsystem.core-data`.

`data-contracts.md` (one entry per dataset, from
`templates/data-contract.template.md`) and `data-lineage.md` do not exist; add
them when the project gains a dataset or a derivation between stores.
