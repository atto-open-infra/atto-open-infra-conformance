# Pilot adapter evidence — qualification increment

No production gate is VERIFIED. Public reference workloads only.

| Gate/evidence | Exact head | Observed result |
|---|---|---|
| Durable signed benchmark store | f02a56ff9648c2e0a16bbed56464e4577a74a5ee | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52622261118: 8 Cargo tests (4 base plus 4 new durable-store tests); standalone base 4 also passed |
| Offline source/toolchain/dependency/image staging | 69022338d93a11fa3ecbf20ebd8e0e91ffc851ed | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52622834859: 4 tests, locked dependencies |
| Independent host process retirement (CI-005, CI-012 partial) | 69022338d93a11fa3ecbf20ebd8e0e91ffc851ed | same run: actual systemd transient service; supervisor deadline, TERM-ignoring parent/child, timeout result, empty/removed cgroup |

The durable collector verifies Ed25519 signed exact study/slot, uses SQLite WAL transactions, and rejects replay, tampering and drift. It does not authenticate the measurement source by itself; trusted collector runtime, key custody, quota, and snapshot rollback protection remain. Staging validates opaque object digest and length and refuses incomplete or altered inputs; no real compiler-image construction, dependency extraction, verified Git-tree provenance or boot is implied.

The process retirement fixture does not execute a VM or use KVM. The systemd service template remains undeployed. Host authorization, dedicated KVM tests, actual fencing, persistent crash reconciliation, production image and live GitHub App remain incomplete. No speedup measurement exists. Do not enable required checks or deployment.

AI-assisted: ChatGPT GPT-6.2.

## Mini Linux guest diagnostic

[GitHub Actions run 52624858672](https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52624858672) passed at head 05585853ef9ff508115cfeb1306a3f6fad0a87a2. The first kernel lookup failed when it descended into protected boot directories. The successful revision scans only top-level regular kernel files.

The runner checked out public atto-lang/atto-source.mini at 8346d52ca4a96c716888a9938409db211b616981 and verified the tree and lock digest. It built Mini on the host. With a scoped SQLite claim and software-emulated QEMU Linux guest, Mini emitted an x86-64 object from Atto addition source. The guest linked and executed the probe and reported the same object SHA-256 as the host reference, 55e7b5fad072c248c2daf08512590e50e026ec932beebd5f96aa27802539982c. The scheduler retired the claim and refused stale completion.

The fixture uses synthetic admission, a host-built kernel/initramfs environment and a self-reported digest. It provides no independent provenance, production KVM isolation, live GitHub App publication, full compiler rebuild in the VM or comparative performance evidence.
