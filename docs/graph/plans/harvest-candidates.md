# Harvest candidates

The lessons this plant has flagged as possibly belonging in the seed. Each
row links to the rule's home here; harvest triages the rows.

**Admission test.** Before adding a row, ask: would this still make sense in
a repository with none of this project's services or domain? If not, it is a
project rule: it stays in its home here and gets no row. A lesson bound to a
stack still gets a row, because harvest keys it by stack. The test is a first
filter only; harvest's agnosticism gate still decides.

| # | Candidate | Home in the plant (the rule lives here) | Provenance and trigger | First guess at class |
|---|---|---|---|---|
| H-1 | The Python tools need `os.O_NOFOLLOW` and descriptor-relative calls, which native Windows lacks: `source-index.py` stops with an `AttributeError`, `code-anchor.py --record` refuses, the route hook keeps no session ledger, and the source-index build of `growth-audit.py` does not answer | `runbooks/local-development.md`, "CYPRESS tools on Windows": "No source index", "No code anchor" | session record 2026-12-21, first growth; reproduced at close-out the same day | tool |
| H-2 | `graph-lint.py --show` writes through the console code page and stops with a `UnicodeEncodeError` on cp1252 unless `PYTHONUTF8=1` is set | `runbooks/local-development.md`, "CYPRESS tools on Windows": "Text encoding" | session record 2026-12-21; reproduced at close-out | tool |
| H-3 | The installer reads a corpus skill page as raw bytes, so from a CRLF checkout it refuses the page ("no node frontmatter"): `render` in `install.sh` matches LF only | `runbooks/local-development.md`, "CYPRESS tools on Windows": "Placing a corpus page" | session record 2026-12-21; the pattern was read in `install.sh` at close-out, the refusal was seen when the owner-chosen pages were placed | tool |
| H-4 | After placing a page from a CRLF checkout, the installer writes raw carriage returns into `.cypress/seed.json` (a `files` entry whose path is a CR), which is invalid JSON | `runbooks/local-development.md`, "CYPRESS tools on Windows": "Placing a corpus page" | session record 2026-12-21; the invalid file was kept in growth scratch and read at close-out. Expected again on the next re-install | tool |
| H-5 | `graft-ready.py` compares line endings as content: a CRLF seed checkout, or a CRLF working copy of an engine, blocks readiness although the text is the same | `runbooks/local-development.md`, "CYPRESS tools on Windows": "Readiness check" | found at the growth close-out, 2026-12-21: with line endings evened out, the three engines matched the seed but for `TEST_GLOBS` | tool |
| H-6 | The router needs two distinct terms and drops `add` and `new`, so short everyday task lines ("add a new setting", "add a theme") load nothing even where one node plainly owns the word | `runbooks/local-development.md`, "CYPRESS tools on Windows": "Short task lines" | session record 2026-12-21; reproduced at close-out | tool |
| H-7 | `worth-check.py` exits 0 after reading 0 files when the tests are in a language it cannot read (57 Rust files here): a green that checked nothing | `runbooks/verification.md`, row `worth-check` | growth validation finding F6, 2026-12-21; reproduced at close-out | tool |
