use atto_checkpoint::publication::{prepare, publish, restore, Error as CheckpointError};
use atto_object_store::{Error as ObjectError, MemoryStore};
use atto_storage_sqlite::{Error as LocalError, Store};

#[test]
fn local_acknowledgement_is_not_remote_publication() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("actor.db");
    let mut db = Store::open(&path).unwrap();
    let mut objects = MemoryStore::default();
    let init = db.acquire("counter").unwrap();
    db.commit("counter", init.epoch, init.revision, b"one")
        .unwrap();
    let first = prepare(
        &mut objects,
        "counter",
        init.epoch as u64,
        1,
        1,
        1,
        b"one".to_vec(),
    )
    .unwrap();
    publish(&mut objects, first).unwrap();

    db.commit("counter", init.epoch, 1, b"two").unwrap();
    let pending = prepare(
        &mut objects,
        "counter",
        init.epoch as u64,
        2,
        2,
        1,
        b"two".to_vec(),
    )
    .unwrap();
    drop(pending); // modeled interruption before remote manifest publication
    drop(db);
    let db = Store::open(&path).unwrap();
    assert_eq!(db.load("counter").unwrap().unwrap().payload, b"two");
    let (manifest, bytes) = restore(&objects, "counter").unwrap().unwrap();
    assert_eq!(manifest.journal_position, 1);
    assert_eq!(bytes, b"one");
}

#[test]
fn new_owner_fences_local_writes_and_competing_checkpoint_publication() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("actor.db");
    let mut old = Store::open(&path).unwrap();
    let mut new = Store::open(&path).unwrap();
    let mut objects = MemoryStore::default();
    let a = old.acquire("counter").unwrap();
    old.commit("counter", a.epoch, 0, b"old").unwrap();
    let pending = prepare(
        &mut objects,
        "counter",
        a.epoch as u64,
        1,
        1,
        1,
        b"old".to_vec(),
    )
    .unwrap();

    let b = new.acquire("counter").unwrap();
    assert!(matches!(
        old.commit("counter", a.epoch, 1, b"stale"),
        Err(LocalError::StaleEpoch)
    ));
    new.commit("counter", b.epoch, b.revision, b"new").unwrap();
    let winning = prepare(
        &mut objects,
        "counter",
        b.epoch as u64,
        2,
        2,
        1,
        b"new".to_vec(),
    )
    .unwrap();
    publish(&mut objects, winning).unwrap();
    assert_eq!(
        publish(&mut objects, pending),
        Err(CheckpointError::Object(ObjectError::PreconditionFailed))
    );
    let (manifest, payload) = restore(&objects, "counter").unwrap().unwrap();
    assert_eq!(manifest.epoch, b.epoch as u64);
    assert_eq!(manifest.journal_position, 2);
    assert_eq!(payload, b"new");
}
