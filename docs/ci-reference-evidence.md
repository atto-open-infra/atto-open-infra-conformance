# CI reference qualification evidence

All three listed GitHub Actions runs completed successfully and their cargo test log lines were inspected. These are reference-model results, not end-to-end security qualification.

| Reference | Immutable PR head | Workflow run | Tests passed |
| --- | --- | --- | --- |
| Workflow engine | 7a69ebfc815f984475cf269dad5e8539a304fb1f | https://github.com/atto-open-infra/atto-workflow-engine.rs/actions/runs/52194512273 | 4 |
| Policy engine | 3674c461a1a1a775dc9b6059618c6a7b9fd32280 | https://github.com/atto-open-infra/atto-policy-engine.rs/actions/runs/52194510348 | 2 |
| GitHub ingress example | 082bc77f0e34100f4a5c72f6868a11d6ea4b4343 | https://github.com/atto-open-infra/atto-open-infra-examples/actions/runs/52194713496 | 4 |

The GitHub ingress tests cover valid HMAC, altered body, wrong secret, missing signature, wrong event, wrong scope, invalid payload and bounded input. These support partial evidence for CI-001 and CI-002, not real HTTP admission or durable deduplication.

Workflow-model tests cover duplicate delivery and mismatched delivery, expired and stale lease, cancellation, invalid claim, immutable revision. Policy-model tests cover distinct identities, evidence mismatch, target/policy mismatch, expiry, epoch and nonce replay. These support reference-only partial evidence for CI-002, CI-003, CI-008, CI-009, CI-010, CI-012 and CI-014. CI-007 cryptographic integrity remains NOT_EXECUTED.

All production gates described in ci-reference-qualification.md remain NOT_EXECUTED. No local execution, sandbox, durable state, secret boundary, real GitHub App, network check publisher or deployment has been verified. Ingress direct dependency versions are specified but a reviewed transitive lockfile is outstanding.

AI-assisted contribution.
