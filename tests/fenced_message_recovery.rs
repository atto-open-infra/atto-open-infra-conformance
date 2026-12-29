use atto_checkpoint::publication::{prepare, publish, restore, Error as CheckpointError};
use atto_object_store::MemoryStore;
use atto_storage_sqlite::{messaging::Receipt, Error, Store};
#[test]
fn committed_effect_survives_owner_handoff_and_checkpoint_cannot_rewrite_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("actor.db");
    let mut old = Store::open(&path).unwrap();
    let a = old.acquire("counter").unwrap();
    assert_eq!(
        old.apply_message("counter", a.epoch, 0, "increment", b"1", b"1", b"receipt")
            .unwrap(),
        Receipt::Applied(1)
    );
    let mut remote = MemoryStore::default();
    let s = old.load("counter").unwrap().unwrap();
    let p = prepare(
        &mut remote,
        "counter",
        s.epoch as u64,
        1,
        s.revision as u64,
        1,
        s.payload,
    )
    .unwrap();
    publish(&mut remote, p).unwrap();
    let mut next = Store::open(&path).unwrap();
    let b = next.acquire("counter").unwrap();
    assert!(matches!(
        old.acknowledge_message("counter", a.epoch, "increment"),
        Err(Error::StaleEpoch)
    ));
    assert!(matches!(
        old.apply_message("counter", a.epoch, 1, "late", b"2", b"3", b"bad"),
        Err(Error::StaleEpoch)
    ));
    assert!(matches!(
        prepare(
            &mut remote,
            "counter",
            b.epoch as u64,
            2,
            1,
            1,
            b"bad".to_vec()
        ),
        Err(CheckpointError::NonMonotonic)
    ));
    let p = prepare(&mut remote, "counter", b.epoch as u64, 2, 1, 1, b.payload).unwrap();
    publish(&mut remote, p).unwrap();
    drop(next);
    let mut next = Store::open(&path).unwrap();
    assert_eq!(
        next.apply_message(
            "counter",
            b.epoch,
            0,
            "increment",
            b"1",
            b"incorrect",
            b"incorrect"
        )
        .unwrap(),
        Receipt::Duplicate(1)
    );
    let pending = next.pending_messages("counter", b.epoch, 1).unwrap();
    assert_eq!(pending[0].payload, b"receipt");
    assert_eq!(restore(&remote, "counter").unwrap().unwrap().1, b"1");
    // The snapshot contains only actor state; it cannot restore the inbox/outbox.
    next.acknowledge_message("counter", b.epoch, "increment")
        .unwrap();
    assert!(next
        .pending_messages("counter", b.epoch, 1)
        .unwrap()
        .is_empty());
}
