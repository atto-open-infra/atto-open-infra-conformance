use atto_fencing::authority::{self, Error, Phase};
use atto_hibernation::Resident;
use atto_inbox_outbox::{Ledger, Receipt};
use atto_infra_simulation::network::{Network, Outcome, Step};
use atto_storage_sqlite::cas::SqliteCas;

#[test]
fn delayed_old_writer_after_partition_heals_is_rejected() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("authority.db");
    let mut store = SqliteCas::open(&path).unwrap();
    // Node 3 models the reachable authoritative storage endpoint.
    let mut net = Network::new(&[1, 2, 3], 4, 64).unwrap();
    let a = authority::create(&mut store, "actor", "n1", b"before".to_vec()).unwrap();
    let stale_guard = a.guard();
    // A pre-partition packet is delayed in the modeled network.
    assert_eq!(
        net.step(Step::Send {
            from: 1,
            to: 3,
            body: b"stale".to_vec()
        })
        .unwrap(),
        Outcome::Queued(1)
    );
    net.step(Step::Partition(1, 3)).unwrap();
    assert_eq!(
        net.step(Step::Send {
            from: 1,
            to: 3,
            body: b"blocked".to_vec()
        })
        .unwrap(),
        Outcome::Dropped
    );
    // Coordinator authorizes n2 after local quiescence in this model.
    let intent = atto_migration::prepare(&store, "actor", &stale_guard, "n2", 0, |_| true).unwrap();
    let b = atto_migration::cutover(&mut store, &intent).unwrap();
    let b = authority::commit(&mut store, "actor", &b.guard(), b"after".to_vec()).unwrap();
    drop(store);
    let mut store = SqliteCas::open(&path).unwrap();
    net.step(Step::Heal(1, 3)).unwrap();
    match net.step(Step::Deliver).unwrap() {
        Outcome::Delivered { body, .. } => assert_eq!(
            authority::commit(&mut store, "actor", &stale_guard, body),
            Err(Error::Stale)
        ),
        other => panic!("expected delayed packet, got {other:?}"),
    };
    assert_eq!(authority::read(&store, "actor").unwrap(), b);
}
#[test]
fn hibernation_rejects_active_ticket_and_preserves_local_durable_state() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("authority.db");
    let mut store = SqliteCas::open(&path).unwrap();
    let a = authority::create(&mut store, "actor", "n1", b"old".to_vec()).unwrap();
    let mut resident = Resident::attach(&a, b"updated".to_vec(), 2).unwrap();
    let t = resident.admit().unwrap();
    resident.drain();
    assert!(resident.sleep(&mut store, |v| v.clone()).is_err());
    resident.retire(t).unwrap();
    resident.sleep(&mut store, |v| v.clone()).unwrap();
    assert!(!resident.is_resident());
    drop(store);
    let mut store = SqliteCas::open(&path).unwrap();
    let sleeping = authority::read(&store, "actor").unwrap();
    assert_eq!(sleeping.phase, Phase::Hibernated);
    assert_eq!(sleeping.payload, b"updated");
    resident.wake(&mut store, "n2", |b| Ok(b.to_vec())).unwrap();
    let active = authority::read(&store, "actor").unwrap();
    assert_eq!(active.epoch, 2);
    assert_eq!(active.payload, b"updated");
}
#[test]
fn independent_local_outbox_replays_receipt_without_second_effect() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("ledger.db");
    let mut ledger = Ledger::open(&path).unwrap();
    assert_eq!(
        ledger
            .apply("a", "m", b"request", 0, b"state", b"effect")
            .unwrap(),
        Receipt::Applied(1)
    );
    drop(ledger);
    let mut ledger = Ledger::open(&path).unwrap();
    assert_eq!(
        ledger
            .apply("a", "m", b"request", 1, b"duplicate", b"duplicate")
            .unwrap(),
        Receipt::Duplicate(1)
    );
    assert_eq!(ledger.pending(10).unwrap().len(), 1);
    assert_eq!(ledger.pending(10).unwrap()[0].payload, b"effect");
    ledger.acknowledge("a", "m").unwrap();
    assert!(ledger.pending(10).unwrap().is_empty());
}
