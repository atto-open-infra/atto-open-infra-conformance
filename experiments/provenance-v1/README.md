# Check reproducible Rust artifacts and provider-bound signed provenance

Requires Git, sha256sum and OpenSSL with ML-DSA-65 and Ed25519 support. Missing provider fails the job. Two clean directories rebuild one tracked source at HEAD with the same toolchain. Each independently selected provider signs revision, policy, suite, key digest, toolchain and content digests. Keys are disposable. This proves fixture interoperability only. Release infrastructure still needs a separately managed trust root, builder attestation and enforced rotation policy.

Run from this directory with Rust 1.85.1 or newer.

```sh
sh provenance.sh
```
