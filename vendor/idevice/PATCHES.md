# Vendored `idevice` 0.1.68

Source: <https://crates.io/crates/idevice/0.1.68>, MIT (see `LICENSE`).

## Why it is vendored

I-150 requires a physical tvOS XCUITest session over the direct outer-RSD
connection (`com.apple.dt.testmanagerd.remote` +
`com.apple.instruments.dtservicehub`) while the RemotePairing control
connection stays alive. The published `idevice` 0.1.68 only exposes
`XCUITestService::run`, which always builds a `CoreDeviceProxy` tunnel.

## Patch

`src/services/dvt/xctest/mod.rs` adds 238 lines:

- `XCUITestService::run_with_rsd(cfg, listener, timeout, outer_handle,
  outer_handshake, ios_major_version)`.
- The private `run` body is shared so both entry points perform the same DTX
  handshake, test-plan execution and teardown.
- The direct path opens `com.apple.dt.testmanagerd.remote` and
  `com.apple.instruments.dtservicehub` on an existing `AdapterHandle` and does
  not create a `CoreDeviceProxy`. It is the default; set
  `IMPRESARIO_XCTEST_DIRECT=0` only for an A/B diagnostic of the older
  from-outer stack.

## Dependency bump (I-225)

`Cargo.toml` raises `rustls-rustcrypto` from `0.0.2-alpha` to `0.1.0-pre.0`.
The only call site, `rustls_rustcrypto::provider()` in `src/lib.rs`, has the
same signature and still returns a `rustls` 0.23 `CryptoProvider`; the bump
moves the pure-Rust TLS backend off `rustls-webpki` 0.102.8 (five RUSTSEC
advisories) to 0.103.16. No source file differs for this bump.

## Bounded RSD DTX handshake retries (I-261)

Issue #154 showed a wedged on-device `testmanagerd` leaving fresh inspectors
stuck for minutes: `rsd_connect` retried the `testmanagerd-ctrl` handshake 5
times at a 30 s timeout each. The retry loop now makes 2 attempts with a 15 s
handshake timeout (bounded ~31 s total) and returns a clear error naming the
service/label, attempt count, timeout and reconnect/retry guidance instead of a
bare timeout. The successful handshake path and capabilities exchange are
unchanged.

## Warning cleanup

`src/http.rs` and `src/sni.rs` use `ClientConfig::builder_with_provider` and
`WebPkiServerVerifier::builder_with_provider` with the process-default provider
installed by `ensure_default_crypto_provider()`; rustls 0.23.49 deprecated the
implicit-provider builders. The selected provider and TLS behavior are
unchanged.

## RSA/Ed25519/X25519 migration (I-262, SEC-R4/SEC-R5)

- `Cargo.toml`: `rsa` moves from `0.9` (`sha2`) to `=0.10.0` (`pkcs1v15`);
  `ed25519-dalek` moves from `2` to `3` and `x25519-dalek` from `2` to `3`
  (both use `curve25519-dalek` 5.1.1).
- `src/ca.rs`: keeps generating the root and device certificates with the same
  fields and `x509-cert` 0.2.5. Because `rsa` 0.10 emits `spki` 0.8 while the
  x509 builder uses `spki` 0.7, the certificate TBS is assembled directly with
  the same `Profile::Root` contents: v3, serial 1, `sha256WithRSAEncryption`,
  SPKI `rsaEncryption` with the RSA PKCS#1 DER key in a BIT STRING, subject key
  identifier (SHA-1 of the key bits), basic constraints `CA:TRUE` and key usage
  `keyCertSign | cRLSign`, signed with RSA PKCS#1 v1.5/SHA-256. The old
  `RsaPublicKey::from(&private_key)` key generation now uses
  `private_key.to_public_key()` and `rand::rng()` replaces `OsRng`.
- `src/remote_pairing/{mod,responder,rp_pairing_file}.rs`: use the dalek 3
  `Signer`/`to_bytes` APIs and `rand::rng()` for X25519/Ed25519 key
  generation. The pairing wire format is unchanged.

Apart from the XCUITest module, the `rustls-rustcrypto` bump, the
explicit-provider calls, the RSA/Ed25519/X25519 migration and the warning
cleanup above, no other file differs from the published crate. Keep the source
patch small and re-check all hunks against each upstream release.
