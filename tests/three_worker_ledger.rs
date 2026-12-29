//! Three sequential worker processes on a single machine with a shared local
//! SQLite authority. Controlled process exit simulates loss after cutover.
use atto_sqlite_replication::ledger::handoff;
use atto_storage_sqlite::{cas::SqliteCas, messaging::Receipt, Store};
use quorum_fencing::authority;
use std::{env, path::Path, process::Command};

// Test-only signers share the host, with separate durable vote journals.
fn majority(
    root: &Path,
    local: &mut Store,
    control: &mut SqliteCas,
    guard: &authority::Guard,
    destination: &str,
) {
    use ed25519_dalek::SigningKey;
    let keys = [10u8, 20, 30].map(|n| SigningKey::from_bytes(&[n; 32]));
    let config =
        atto_consensus::Membership::new([1; 32], keys.each_ref().map(|k| k.verifying_key()))
            .unwrap();
    let start = if guard.epoch == 1 { 0 } else { 1 };
    let owner = handoff::transfer_quorum(
        local,
        control,
        "counter",
        guard,
        destination,
        &config,
        |p| {
            let mut votes = Vec::new();
            for index in [start, start + 1] {
                let mut journal = SqliteCas::open(root.join(format!("voter-{index}.db"))).unwrap();
                votes.push(
                    config
                        .vote(
                            &mut journal,
                            &keys[index],
                            guard.epoch,
                            &p.parent,
                            &p.transition,
                        )
                        .unwrap(),
                );
            }
            Ok(votes)
        },
    )
    .unwrap();
    assert_eq!(owner.owner, destination);
    assert_eq!(owner.epoch, guard.epoch + 1);
}
fn worker(root: &Path, node: &str) {
    let mut authority = SqliteCas::open(root.join("control.db")).unwrap();
    let mut local = Store::open(root.join(format!("{node}.db"))).unwrap();
    if node == "a" {
        let first = authority::create(&mut authority, "counter", "a", vec![]).unwrap();
        local.acquire("counter").unwrap();
        local
            .apply_message("counter", 1, 0, "first", b"in", b"1", b"acknowledged")
            .unwrap();
        local.acknowledge_message("counter", 1, "first").unwrap();
        local
            .apply_message("counter", 1, 1, "second", b"in", b"2", b"pending")
            .unwrap();
        majority(root, &mut local, &mut authority, &first.guard(), "b");
        std::process::exit(17);
    }
    let record = authority::read(&authority, "counter").unwrap();
    assert_eq!(record.owner, node);
    handoff::install(&mut local, &mut authority, "counter", &record.guard()).unwrap();
    let epoch = i64::try_from(record.epoch).unwrap();
    let pending = local.pending_messages("counter", epoch, 10).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].message, "second");
    assert_eq!(
        local
            .apply_message("counter", epoch, 0, "first", b"in", b"bad", b"bad")
            .unwrap(),
        Receipt::Duplicate(1)
    );
    // Downstream commits the effect before the sender records acknowledgement.
    let mut sink = Store::open(root.join("sink.db")).unwrap();
    let sink_epoch = sink.acquire("sink").unwrap().epoch;
    let receipt = sink
        .apply_message(
            "sink",
            sink_epoch,
            0,
            "counter/second",
            &pending[0].payload,
            b"effect",
            b"reply",
        )
        .unwrap();
    if node == "b" {
        assert_eq!(receipt, Receipt::Applied(1));
        majority(root, &mut local, &mut authority, &record.guard(), "c");
        std::process::exit(18);
    }
    assert_eq!(receipt, Receipt::Duplicate(1));
    local
        .acknowledge_message("counter", epoch, "second")
        .unwrap();
    assert!(local
        .pending_messages("counter", epoch, 10)
        .unwrap()
        .is_empty());
    assert_eq!(local.load("counter").unwrap().unwrap().payload, b"2");
    assert_eq!(sink.load("sink").unwrap().unwrap().revision, 1);
}
#[test]
fn three_worker_ledger_recovery() {
    if let Some(root) = env::var_os("ATTO_CHILD_RECOVERY_DIR") {
        worker(Path::new(&root), &env::var("ATTO_CHILD_NODE").unwrap());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for (node, expected) in [("a", 17), ("b", 18), ("c", 0)] {
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", "three_worker_ledger_recovery", "--nocapture"])
            .env("ATTO_CHILD_RECOVERY_DIR", dir.path())
            .env("ATTO_CHILD_NODE", node)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(expected));
    }
    for old in ["a", "b"] {
        let mut retired = Store::open(dir.path().join(format!("{old}.db"))).unwrap();
        assert!(matches!(
            retired.acquire("counter"),
            Err(atto_storage_sqlite::Error::Retired)
        ));
    }
    let mut target = Store::open(dir.path().join("c.db")).unwrap();
    assert!(target
        .pending_messages("counter", 3, 10)
        .unwrap()
        .is_empty());
}
