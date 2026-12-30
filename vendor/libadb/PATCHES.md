# Vendored `libadb` 0.6.0

Source: <https://crates.io/crates/libadb/0.6.0>, MIT (see `LICENSE`).

## Why it is vendored

No published `libadb` release (0.6.x through 0.10.0) is free of the two
advisories closed by SEC-R4/SEC-R5: every release depends on `rsa` 0.9
(`RUSTSEC-2023-0071`) and `curve25519-dalek` 4 (`RUSTSEC-2026-0620`). The
workspace patches this 0.6.0 copy in `Cargo.toml` so ADB host keys, TLS
identities, SPAKE2 pairing and key generation keep the same protocol behavior
while moving the crypto crates forward.

## Crypto migration (I-262)

- `Cargo.toml`:
  - `rsa` moves from `0.9` (`pem`) to `=0.10.0` with `encoding` +
    `pkcs1v15`. `tls` no longer needs `rsa/sha2`; `host-keys` keeps
    `rsa/getrandom`.
  - `curve25519-dalek` moves from `4` to `=5.1.1`; `hkdf` moves from `0.12`
    to `=0.13.0`; `sha1` moves from `0.10` to `=0.11.0` (`oid`); the crypto
    code uses the matching `digest`/`signature`/`pkcs8`/`spki` generation.
  - `rand_chacha` 0.3 is replaced by `chacha20 = "=0.10.2"` with the `rng`
    feature (`ChaCha12Rng` for key-operation blinding, `ChaCha8Rng` in
    tests).
  - `x509-cert` stays 0.2.5; `keys/cert.rs` converts the rsa 0.10 SPKI bytes
    into the crate's x509 SPKI type and reports failures with the new
    `CertError::PublicKey` variant.
- `src/keys.rs`, `src/keys/cert.rs`, `src/keys/store.rs`,
  `src/keys/pubkey.rs`, `src/pairing/client.rs`, `src/pairing/spake2.rs`,
  `src/tls/identity.rs`: `rsa::rand_core::{CryptoRngCore, RngCore}` becomes
  `rsa::rand_core::CryptoRng` (or `TryRng`/`TryCryptoRng` in tests), and
  `RsaPrivateKey`/`RsaPublicKey`/`BigUint` become
  `PrivateKey`/`PublicKey`/`BoxedUint`.
- `src/keys/pubkey.rs`: the mincrypt struct encoder computes the modulus bytes,
  `n0inv`, `R^2 mod n` and exponent field with `BoxedUint`,
  `bit_width_vartime`, `to_be_bytes_trimmed_vartime`/`to_le_bytes_trimmed_vartime`
  and `rem`, producing the same 524-byte ADB public-key blob. The modulus
  validation is split into `pub(crate) modulus_le_and_n0inv` so the
  even-modulus rejection remains testable even though `rsa` 0.10 refuses to
  construct a `PublicKey` with an even modulus.
- `src/keys/tests.rs`: ports the test fixtures to `PrivateKey`/`PublicKey`/
  `BoxedUint`, `chacha20::ChaCha8Rng`, `TryRng`/`TryCryptoRng`, and the
  `ParametersMalformed` PKCS#8 error variant for the display-message test.
- `src/tls/config.rs`: keeps the *ring* provider with `#[allow(deprecated)]`
  and the I-246 comment (rustls 0.23.48 deprecates ring in favour of
  aws-lc-rs, which would add a CMake/C native build).
- `src/keys/store.rs`: adds a non-unix `let _ = private;` for the
  owner-only-file parameter so Windows builds stay warning-free.
- `src/tls.rs`: the ignored connecting example no longer names a concrete
  `rand_core::OsRng` (rand_core 0.10 does not export it).
- `Cargo.toml` adds `tempfile` as a dev-dependency because the in-crate
  store tests use it; the published crate's examples/integration tests are
  not vendored.

`src/pairing/spake2.rs` keeps the ADB SPAKE2 protocol vectors pinned; the
wire output is unchanged.

## Android USB removal (I-265)

Impresario no longer uses ADB over USB (Android devices are reached over
TCP/wireless debugging only). `nusb` was removed from the vendored crate:

- `Cargo.toml`: deleted the `nusb` optional dependency and its `nusb`
  feature, deleted the `usb` convenience alias and removed `usb` from the
  docs.rs feature list. The upstream optional `rusb` feature remains declared
  but is never enabled by Impresario.
- `src/transport.rs` and `src/transport/nusb.rs`: deleted the `nusb` module
  and backend. `common::NoUsb`, `Transport`, `UsbBackend` and the `usb://`
  URI parser remain as upstream TCP-or-USB plumbing; Impresario passes
  `NoUsb` so USB targets cannot be opened.
- `src/lib.rs`, `src/transport/any.rs`, `src/transport/rusb.rs`: updated
  docs that referenced the removed `nusb` backend and dropped the
  nusb+rusb combination test.
- `README.md`: documents the removal and the `NoUsb`/TCP-only usage;
  upstream USB feature examples are removed.

Otherwise `src/` matches the published 0.6.0 sources. Re-check the patch on
every upstream release and switch back to the registry crate when it supports
`rsa` 0.10 and `curve25519-dalek` 5.
