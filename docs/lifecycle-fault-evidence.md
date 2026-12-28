# Lifecycle/fault conformance

These tests compose real file-backed local SQLite CAS with deterministic network events and executable lifecycle primitives. INFRA-006: a delayed packet sent before a partition is delivered after healing, but the authoritative old guard is rejected after migration and authority reopen. INFRA-008: hibernation waits for logical invocation retirement; persisted payload and new epoch survive reopen. INFRA-009: an independent SQLite inbox/outbox ledger retains deduplication and pending effect state across reopen.

These scopes are PARTIAL for the full platform requirements. The partition is simulated, the authority is a single local SQLite file, and the outbox ledger is a separate local transaction boundary (not atomically integrated with the remote fencing record). No actual distributed consensus, external exactly-once delivery, OresVM heap reclamation, or multi-host failover is qualified. Run cargo test --all-targets.
