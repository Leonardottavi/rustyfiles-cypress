---
source-title: Safe archive extraction - CWE-22, CWE-409, OWASP file upload, zip bomb paper, Python pitfalls
source-url: https://cwe.mitre.org/data/definitions/22.html
source-maintainer: MITRE; OWASP; USENIX (D. Fifield); Python Software Foundation
source-version-coverage: CWE pages labelled 5.1; OWASP cheat sheet and Python docs as served 2026-12-21; WOOT 2019
retrieved: 2026-12-21
license: see source
raw: withheld — the fetch tool returns a model summary of the page, not the page itself
reliability: official
---

# Safe file operations and archive extraction

Sources:
- https://cwe.mitre.org/data/definitions/22.html
- https://cwe.mitre.org/data/definitions/409.html
- https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html
- https://www.usenix.org/conference/woot19/presentation/fifield (abstract only)
- https://docs.python.org/3/library/zipfile.html ("Decompression pitfalls"; used as a generic list)

## Path traversal (CWE-22)
External input builds a path that leaves the intended directory. Impacts: code execution through
overwritten files, file modification, disclosure, denial of service.
- Decode first, then validate; prefer an allowlist; do not rely on a denylist alone.
- Canonicalize with the platform function (resolving `..` and links) and check the result.
- Use a vetted library; run with least privilege; a sandbox limits impact but does not fix it.
- OWASP: character rules alone do not stop traversal, so validate the final resolved path too.
  Reject colons (NTFS alternate data streams). On Windows, 8.3 short names can alias an existing
  file. Generate names yourself where the design allows it.

## Decompression amplification (CWE-409)
Very high compression ratio consumes CPU, memory or disk. The entry offers no mitigation section;
its example is a zip bomb.
- OWASP: apply the size limit to the decompressed content.
- Fifield, WOOT 2019: a non-recursive zip bomb built from overlapping entries grows quadratically
  and exceeds a 28-million ratio (10 MB to 281 TB) with plain DEFLATE, accepted by most parsers.
  Consequence: forbidding nested archives is not enough, and per-entry limits are not enough;
  bound the total output and check overlap.

## Other failure modes to design for (Python docs' list, applies generally)
Wrong password or CRC or unsupported method; file-system limits on characters, name and path
length, file size and file count; exhausted memory or disk; interruption leaving partial output;
silent overwrite on repeated extraction.

## Checklist derived from the above (scout synthesis, not quoted from one source)
1. Validate every entry name; reject rather than silently rewrite where rewriting can collide.
2. Re-check the resolved destination against existing links/junctions before writing.
3. Bound total bytes, entry count and memory by what is actually written, not by declared sizes.
4. Check free space; handle cancel and errors by reporting or removing partial output.
5. Never overwrite without a decided policy.

## Gaps
CERT IDS04-J was not opened. The paper's full text and the author's page (403) were not read.
Nothing was retrieved on atomic copy/move or time-of-check/time-of-use for ordinary file
operations.
