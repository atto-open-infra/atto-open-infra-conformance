# Durable CI qualification: reference evidence

This supplements ci-reference-evidence.md. These are executed Rust/native reference tests on GitHub-hosted runners; not a deployed Atto CI service, real GitHub App authorization, or production security qualification.

| Component | Exact PR head | Run | Result |
| --- | --- | --- | --- |
| Scoped SQLite scheduler | d198e9683f1a778c25029921beffbdfd65d986f7 | https://github.com/atto-open-infra/atto-scheduler.rs/actions/runs/52332621080 | 5 passed |
| Durable release intent | c99aa15e0693a5f598f51fe7218f49de8a8d08b5 | https://github.com/atto-open-infra/atto-policy-engine.rs/actions/runs/52332201669 | 4 passed |
| Prior policy reference regression | c99aa15e0693a5f598f51fe7218f49de8a8d08b5 | https://github.com/atto-open-infra/atto-policy-engine.rs/actions/runs/52332201582 | 2 passed |
| CI cache/private log/DAG | 718c4d4d5e5705389580fb2269210bcbfb100533 | https://github.com/atto-open-infra/atto-cache-engine.rs/actions/runs/52332443950 | 6 passed |
| Integrated controller with fake VM + API | 23aedc55610e0c1e9ee824dc4a9f40d4cffec02c | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52332841005 | 3 passed |
| Previously merged GitHub broker | 7105bc80926369c7a83aca6601390dc49930ccab | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52198415838 | workflow success |

Logs inspected for first five rows. Integration test uses real HMAC and SQLite with mock hypervisor and network; no real code execution host or GitHub App. All qualifications below PARTIAL where noted, not VERIFIED in production.

| Gate | Additional evidence | Remaining |
| --- | --- | --- |
| CI-001 | signed-body ingress connected to scheduler | live HTTP and TLS, rate bounds, secure secret management |
| CI-002, CI-011 | SQLite atomic rollback, reopen and idempotent delivery | forced process kill, distributed failover and external idempotency |
| CI-003 | exact SHA in scoped job and fake check publish | live API and stale remote response reconciliation |
| CI-004, CI-005 | mock provider contract and separate QEMU worker fixture PR | real KVM isolation, cgroup crash reaper, secret/egress tests |
| CI-006 | isolated SQLite DB key space, digest mismatch and conflict rejection | real trust-policy auth, cache publication and eviction |
| CI-007 | Ed25519 signed evidence and tamper rejection | signed artifact collector, interoperable provenance and policy verification |
| CI-008, CI-009, CI-010, CI-014 | scope, separate signer roles, persistent nonce, monotonic epoch, wrong-target/role rejection | independent live authority and fenced deployment adapter |
| CI-012 | fake provider retirement ordering/failure and stale worker reject | live VM cancellation and orphan cleanup |
| CI-013 | private immutable per-job log chunks; sanitized mock check payload | actual tenant auth, quotas, encryption and egress review |

No production gate is VERIFIED. Hosted pilot baseline only: public atto-source.mini native stage-0, https://github.com/atto-lang/atto-source.mini/actions/runs/52005939094 (18 tests; 92.15s log span). No Atto-hosted benchmark yet. Maintain strict requirement distinction.

AI-assisted contribution.

## Real QEMU fixture evidence

Initial run https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52333324897 failed two unit tests because fixture directory lacked required private permissions. The fix explicitly provisions mode 0700; the boundary was not relaxed. Corrected head e0482d6265113d01233169dca8ac0d1e14dc44de, run https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52333589240 passed 2 unit tests and 1 separately invoked real TCG guest boot/timeout fixture (serial marker and unchanged image verified). CI-005 PARTIAL only: TCG executable fixture, not KVM isolation, real compiler job, tenant security or host crash qualification.
