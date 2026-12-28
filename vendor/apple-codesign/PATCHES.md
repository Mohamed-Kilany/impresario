# Vendored `apple-codesign` 0.29.0

Source: <https://crates.io/crates/apple-codesign/0.29.0>, MPL-2.0 (see
`LICENSE`). Upstream: <https://github.com/indygreg/apple-platform-rs>.

## Why it is vendored

The published 0.29.0 declares `zip 2.2.1` as an unconditional dependency even
though its only zip use is the `notarize` module, which this workspace disables
with `default-features = false`. That kept vulnerable zip 2.6.1 in
`Cargo.lock` (RUSTSEC-2026-0548/0367/0429/0545/0369/0368 and the Dependabot
critical/high/medium zip alerts). The latest upstream release and the
isideload fork still use zip 7/8, below the patched 9.0.5.

## Patch

- `Cargo.toml`: `zip` is optional, pinned to the workspace `=9.9.0` with
  `deflate-flate2`, and added to the `notarize` feature via `dep:zip`.
  `zip_structs` stays unconditional (no advisory). The `rcodesign` binary and
  `cli_tests` targets are removed because only the library is consumed.
- `Cargo.toml`: `object` keeps only its `write` feature and disables default
  features (`default-features = false`). The default `read` + `compression`
  features are unused by `apple-codesign` (parsing uses `goblin`) and pulled
  `ruzstd` 0.7.3 (RUSTSEC-2026-0344); the Mach-O builder uses only the object
  write types (`macho`, `endian`, `pod`, `bytes_of`).
- `Cargo.toml` + `src/cryptography.rs`: `p256` moves from 0.13.2 to 0.14.0
  and the direct `elliptic-curve` 0.13.8 dependency is removed. The vendored
  `InMemoryEcdsaKey` now stores a concrete `p256::SecretKey` instead of a
  generic `elliptic_curve::SecretKey<C>`; PKCS#8 parsing uses
  `p256::SecretKey::from_sec1_der(value.private_key)`, and PKCS#8 encoding
  delegates to p256 0.14's `EncodePrivateKey` before re-parsing the bytes into
  the crate's `pkcs8` 0.10 `SecretDocument` so `x509-certificate` 0.24
  interop and the emitted PKCS#8 bytes stay identical. This removes
  elliptic-curve 0.13.8 and crypto-bigint 0.5.5 (RUSTSEC-2026-0387, I-245).
- `src/error.rs`: the `ZipError` variant is gated on `notarize`, matching the
  module gate in `src/lib.rs`.

- Warning cleanup for current Rust: `src/cryptography.rs` uses `u32::MAX`
  instead of the deprecated `core::u32::MAX`; the unused private
  `ServerPayload` enum is removed from `src/remote_signing/mod.rs`; and explicit
  `'_` lifetimes are added to the elided return/iterator types in `src/dmg.rs`,
  `src/embedded_signature.rs`, `src/embedded_signature_builder.rs`,
  `src/macho.rs` and `src/remote_signing/mod.rs` to clear
  `mismatched_lifetime_syntaxes`. These are mechanical warning fixes with no
  behavior change.

- `Cargo.toml`, `src/cryptography.rs`,
  `src/remote_signing/session_negotiation.rs`, `src/certificate.rs`:
  SEC-R4/SEC-R5 crypto migration (I-262). `rsa` moves from 0.9.7 to
  `=0.10.0` and `spake2` from 0.4.0 to `=0.5.0-pre.0` with its `getrandom`
  feature; `getrandom = "=0.4.4"` with `sys_rng` is added for key generation.
  The crate keeps its existing `der` 0.7 / `pkcs1` 0.7 / `pkcs8` 0.10 /
  `spki` 0.7 / `signature` 2 / `sha2` 0.10 types for `x509-certificate`
  0.24 interop and converts at the RSA boundary:
  - `InMemoryRsaKey -> rsa::PrivateKey` parses the stored PKCS#1 DER with
    `PrivateKey::from_pkcs1_der` instead of assembling `BigUint` components.
  - `PublicKeyPeerDecrypt::decrypt` and `PublicKeyInitiator` use
    `oaep_decrypt::<rsa::sha2::Sha256>` / `oaep_encrypt::<rsa::sha2::Sha256>`
    instead of the removed `Oaep` padding struct; a `SubjectPublicKeyInfo`
    RSA key is parsed with `rsa::PublicKey::from_pkcs1_der`.
  - `InMemoryPrivateKey` gains `to_pkcs8_der_vec()` (using the crate's
    `pkcs8` 0.10 `EncodePrivateKey`) for callers/tests that need the PKCS#8
    bytes without naming the trait.
  - `create_self_signed_code_signing_certificate` and the cryptography tests
    generate RSA keys with `rsa::PrivateKey::new(&mut getrandom::SysRng, 2048)`
    and encode them with `rsa::pkcs8::EncodePrivateKey::to_pkcs8_der`.

Apart from `src/error.rs`, the ECDSA key wrapper change and the
SEC-R4/SEC-R5 crypto migration in `src/cryptography.rs` /
`src/remote_signing/session_negotiation.rs` / `src/certificate.rs`, and the
warning cleanup above, `src/` is byte-identical to the published crate. The
notarize feature still uses the same zip API surface (`ZipWriter`,
`SimpleFileOptions`, `CompressionMethod`, `ZipError`); it is not enabled in
this workspace, so it is not part of the CI build.

Re-check the patch on every upstream release and switch back to the registry
crate when it makes `zip` optional or supports zip >= 9.0.5.
