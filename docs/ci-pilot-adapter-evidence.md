# Pilot adapter evidence — qualification increment

No production gate is VERIFIED. Public reference workloads only.

| Gate/evidence | Exact head | Observed result |
|---|---|---|
| Durable signed benchmark store | f02a56ff9648c2e0a16bbed56464e4577a74a5ee | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52622261118: 8 Cargo tests (4 base plus 4 new durable-store tests); standalone base 4 also passed |
| Offline source/toolchain/dependency/image staging | 69022338d93a11fa3ecbf20ebd8e0e91ffc851ed | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52622834859: 4 tests, locked dependencies |
| Independent host process retirement (CI-005, CI-012 partial) | 69022338d93a11fa3ecbf20ebd8e0e91ffc851ed | same run: actual systemd transient service; supervisor deadline, TERM-ignoring parent/child, timeout result, empty/removed cgroup |

The durable collector verifies Ed25519 signed exact study/slot, uses SQLite WAL transactions, and rejects replay, tampering and drift. It does not authenticate the measurement source by itself; trusted collector runtime, key custody, quota, and snapshot rollback protection remain. Staging validates opaque object digest and length and refuses incomplete or altered inputs; no real compiler-image construction, dependency extraction, verified Git-tree provenance or boot is implied.

The process retirement fixture does not execute a VM or use KVM. The systemd service template is not deployed and its verified-worker executable is still required. Host authorization, dedicated KVM tests, actual fencing, persistent crash reconciliation, source image, live GitHub App and first compiler run remain incomplete. No speedup measurement exists. Do not enable required checks or deployment.

AI-assisted: ChatGPT GPT-6.2.
