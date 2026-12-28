# Private CI/CD qualification gates

Status: NOT_EXECUTED. Reference-model tests are not production security evidence. A green build is neither proof of sandbox isolation nor production authorization.

| Obligation | Reference coverage | Production acceptance gate |
| --- | --- | --- |
| CI-001 forged webhook | none | Raw-body HMAC SHA-256 check before parsing; reject missing/invalid headers |
| CI-002 duplicate delivery | workflow duplicate delivery test | Transactional inbox + outbox replay after crash |
| CI-003 stale SHA | immutable repository/revision model | Check run belongs only to the exact tested SHA; superseded jobs cannot update latest check |
| CI-004 fork secrets | none | Fork job cannot read credentials, other tenant artifacts or secrets |
| CI-005 isolation | none | Disposable VM/microVM; no host filesystem/socket; egress allowlist; teardown verified |
| CI-006 cache poisoning | none | Trust domain + immutable inputs + toolchain + policy; untrusted writes cannot promote |
| CI-007 tampered artifact | evidence binding model | Digest measured by trusted collector; verified signatures and policy |
| CI-008 wrong target/policy | policy target/policy mismatch tests | Independent authority validates authenticated identities and exact deployment request |
| CI-009 replay/expiry | policy replay/expiry model | Atomic persistent nonce consumption + idempotent deployment intent |
| CI-010 stale epoch | workflow lease and policy epoch models | Reject stale distributed writer at the effect sink |
| CI-011 crash recovery | none | Kill controller between database commit, enqueue and check reporting; reconcile idempotently |
| CI-012 cancellation | workflow cancel model | Terminate VM, revoke credentials, retire lease; cannot report success |
| CI-013 privacy | none | Inspect check payloads and logs for forbidden data; default export only sanitized summaries |
| CI-014 unauthorized agent | policy distinct identity model | Real GitHub App permissions, scoped workload tokens, separate release credentials |

Reference crates: atto-workflow-engine.rs and atto-policy-engine.rs. Their Rust unit tests are intentionally dependency-free. The production suite also requires VM boundary integration tests, signed evidence, fault injection, policy version transitions, tenant separation, and load/latency measurements. Record NOT_EXECUTED/FAILED/PARTIAL/VERIFIED per gate, evidence digest and revision. Never infer verification from existence of a fixture.

AI-assisted contribution.
