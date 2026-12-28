# SQLite / conditional checkpoint integration

These tests exercise the real local file-backed SQLite implementation and the in-memory conditional object-store model through pinned published Rust components. They cover local state that is newer than the last published checkpoint, persisted local epoch rollover, stale local writer rejection, and a losing checkpoint publisher's conditional failure.

They are partial executable evidence for INFRA-003, INFRA-006 and checkpoint consistency. The object-store model survives only in the test process; no live cloud crash, OS power-loss, partitioned network, distributed authority, cross-machine restore, migration, or three-node deployment is tested. Do not mark the full platform conformance scenarios VERIFIED from this suite.

Run cargo test --all-targets.
