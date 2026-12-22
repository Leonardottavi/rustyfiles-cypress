---
source-title: rustls 0.23 API docs and advisories (incl. rustls-webpki 0.103)
source-url: https://docs.rs/rustls/0.23.49/rustls/
source-maintainer: rustls
source-version-coverage: "rustls 0.23.49, rustls-webpki 0.103.17"
retrieved: 2026-12-21
license: see source
raw: withheld — the fetch tool returns a model summary; no page was held to snapshot
reliability: official
---

# rustls 0.23.49

Other URLs: docs.rs/rustls/0.23.49 `client/danger/trait.ServerCertVerifier.html`,
`server/danger/trait.ClientCertVerifier.html`; https://rustsec.org/packages/rustls.html;
https://rustsec.org/packages/rustls-webpki.html

## Configuration
- Default features: `std`, `aws_lc_rs`, `logging`, `tls12`. `ring` is opt-in.
- Provider: a process default (`install_default()`) or passed explicitly per config builder.
- To forbid TLS 1.2, restrict versions in the builder: features are additive and another crate can
  re-enable `tls12`.
- MSRV 1.71. `prefer-post-quantum` is obsolete.

## Custom verifiers (`danger` traits): the implementor owns the checks
- `verify_server_cert` is contractually required to check name and chain to a trust anchor. A verifier
  that accepts any certificate gives no identity assurance by itself; identity must be enforced
  elsewhere (inference for pinned or fingerprint-based designs).
- Certificates arrive unparsed; handle malformed input (`CertificateError::BadEncoding`).
- Return `Ok` from `verify_tls1x_signature` only when the signature is valid; never assert it blindly.
  In TLS 1.3, ECDSA schemes bind the curve and the verifier is responsible for that check.
- `supported_verify_schemes` is a priority-ordered list matching what the signature methods handle.
- Server side: `offer_client_auth` defaults to true and `client_auth_mandatory` defaults to it.
  `root_hint_subjects` may be empty.
- The signature methods on both traits receive the unhashed message.

## Advisories
None found that leaves 0.23.49 / webpki 0.103.17 unpatched.

| ID | What | Patched |
|---|---|---|
| RUSTSEC-2026-0349 | ServerHello can downgrade later connections from X25519MLKEM768 to X25519 (needs resumption) | rustls >=0.23.46 |
| RUSTSEC-2026-0348 | brotli cert decompression allocates 1 GiB (only `brotli` feature) | >=0.23.46 |
| RUSTSEC-2026-0347 | early data sent to outer server after ECH rejection | >=0.23.46 |
| RUSTSEC-2026-0346 | `Debug` of client session values exposes secrets; never log them | >=0.23.46 |
| RUSTSEC-2026-0285 | TLS 1.3 handshake messages accepted at wrong encryption level | >=0.23.45 |
| RUSTSEC-2024-0399 | `Acceptor::accept` panic | >=0.23.18 |
| RUSTSEC-2024-0336 | `complete_io` infinite loop | >=0.23.5 |
| RUSTSEC-2026-0382 | webpki: may accept distrusted emSign intermediates | webpki >=0.103.16 |
| RUSTSEC-2026-0104 | webpki: CRL parsing panic | >=0.103.13 |
| RUSTSEC-2026-0098, -0099 | webpki: name constraint acceptance | >=0.103.12 |
| RUSTSEC-2026-0049 | webpki: CRL authority matching | >=0.103.10 |
| RUSTSEC-2023-0053 | webpki: path building CPU DoS | >=0.101.4 |

The RUSTSEC-2026-0285 page does not say whether QUIC is affected (moot at this pin).
