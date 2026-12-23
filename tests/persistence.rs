use std::time::Duration;

use amibe_intelligente::amibe::Amibe;
use amibe_intelligente::body::{Body, Physiology};
use amibe_intelligente::environment::{EnvironmentArgs, Stimulus, live};
use amibe_intelligente::persistence::Store;

struct TempDb(std::path::PathBuf);

impl TempDb {
    fn new(name: &str) -> Self {
        let db = Self(std::env::temp_dir().join(format!("amibe-{}-{name}.db", std::process::id())));
        db.remove();
        db
    }
    fn remove(&self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
        }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        self.remove();
    }
}

fn json(bodies: &[Body]) -> Vec<serde_json::Value> {
    bodies
        .iter()
        .map(|b| serde_json::to_value(b).unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_amibe_wakes_up_as_it_fell_asleep() {
    let db = TempDb::new("wake");
    let p = Physiology::default();

    let amibe = Amibe::awaken("a", 6, p, Store::open(&db.0).unwrap())
        .await
        .unwrap();
    assert!(!amibe.resumed);
    let args = EnvironmentArgs {
        targets: amibe.actors(),
        scenario: Box::new(|_, _, _| [0, 3].map(|target| Stimulus::touch(target, "food")).into()),
        seed: 1,
        clock: 0,
        pace: Duration::from_millis(1),
    };
    live(args, 50).await.unwrap();
    let before = amibe.inspect().await.unwrap();
    assert!(
        before[0].links.contains_key(&before[3].id),
        "0 and 3 should have linked"
    );
    amibe.sleep().await.unwrap();

    let amibe = Amibe::awaken("a", 6, p, Store::open(&db.0).unwrap())
        .await
        .unwrap();
    assert!(amibe.resumed);
    assert_eq!(amibe.clock, 50);
    assert_eq!(json(&before), json(&amibe.inspect().await.unwrap()));
    amibe.sleep().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn two_amibes_share_a_base_without_mixing() {
    let store = Store::open(":memory:").unwrap();
    let p = Physiology::default();
    let a = Amibe::awaken("a", 3, p, store.clone()).await.unwrap();
    let b = Amibe::awaken("b", 4, p, store.clone()).await.unwrap();
    a.sleep().await.unwrap();
    b.sleep().await.unwrap();
    let ids = |bodies: Vec<Body>| bodies.iter().map(|b| b.id.0).collect::<Vec<_>>();
    assert_eq!(ids(store.load("a").await.unwrap()), [1, 2, 3]);
    assert_eq!(ids(store.load("b").await.unwrap()), [4, 5, 6, 7]);
}

#[tokio::test]
async fn a_version_1_database_is_upgraded_without_loss() {
    let db = TempDb::new("version-1");
    let store = Store::open(&db.0).unwrap();
    let amibe = Amibe::awaken("old", 3, Physiology::default(), store.clone())
        .await
        .unwrap();
    amibe.sleep().await.unwrap();
    let before = json(&store.load("old").await.unwrap());
    assert_eq!(before.len(), 3);
    drop(store);
    // Back to what version 1 wrote.
    let sql = rusqlite::Connection::open(&db.0).unwrap();
    sql.execute_batch("DROP TABLE organisms; PRAGMA user_version = 1")
        .unwrap();
    drop(sql);

    let store = Store::open(&db.0).unwrap();
    assert_eq!(json(&store.load("old").await.unwrap()), before);
    assert!(store.load_life("nobody").await.unwrap().is_none());
}
