use std::time::Duration;

use amibe_intelligente::genes::lineage::{Lineage, Population, Way, World};
use amibe_intelligente::life::amibe::Amibe;
use amibe_intelligente::life::body::{Body, Physiology};
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{self, Living};
use amibe_intelligente::speech::phrase::both;
use amibe_intelligente::storage::persistence::{Keep, Store};
use amibe_intelligente::worlds::environment::{EnvironmentArgs, Stimulus, live};
use serde::{Deserialize, Serialize};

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
    sql.execute_batch("DROP TABLE organisms; DROP TABLE kept; PRAGMA user_version = 1")
        .unwrap();
    drop(sql);

    let store = Store::open(&db.0).unwrap();
    assert_eq!(json(&store.load("old").await.unwrap()), before);
    assert!(store.load_life("nobody").await.unwrap().is_none());
    assert!(store.wake::<Living>("nobody").await.unwrap().is_none());
}

#[tokio::test]
async fn what_was_learned_wakes_up_in_another_program() {
    let db = TempDb::new("kept");
    let (land, body) = (shore(), jobs::body());
    let mut whole = body.born(&land, 5);
    whole.live((1, 4_321), None, |_| {});
    let lineage = Lineage {
        phrase: both(12),
        way: Way {
            sketch: true,
            learns: true,
        },
        world: World::Stable,
        bodies: 4,
        parents: 2,
        lives: 1,
        steps: 100,
        mutates: 0.1,
        mutation: 0.5,
        shift: 0.1,
        settings: 0,
        selected: true,
    };
    let mut population = lineage.founded(6);
    population.reproduce(&land);

    let store = Store::open(&db.0).unwrap();
    // The same name for two kinds, and an older state replaced by the last one.
    store.keep("one", &body.born(&land, 5)).unwrap();
    store.keep("one", &whole).unwrap();
    store.keep("one", &population).unwrap();
    store.flush().await.unwrap();
    drop(store);

    let store = Store::open(&db.0).unwrap();
    let mut woken: Living = store.wake("one").await.unwrap().expect("a body");
    assert_eq!(woken.age(), 4_321);
    woken.live((1, 1_000), None, |_| {});
    whole.live((1, 1_000), None, |_| {});
    assert_eq!(woken, whole);
    let mut heirs: Population = store.wake("one").await.unwrap().expect("a lineage");
    heirs.reproduce(&land);
    population.reproduce(&land);
    assert_eq!(heirs, population);
    assert!(store.wake::<Living>("other").await.unwrap().is_none());
}

#[tokio::test]
async fn a_body_that_cannot_be_read_does_not_wake_up_as_a_newborn() {
    let db = TempDb::new("damaged");
    let store = Store::open(&db.0).unwrap();
    store.keep("one", &jobs::body().born(&shore(), 5)).unwrap();
    store.flush().await.unwrap();
    let other = rusqlite::Connection::open(&db.0).unwrap();
    let cut = "UPDATE kept SET state = substr(state, 1, 1000)";
    assert_eq!(other.execute(cut, []).unwrap(), 1);
    assert!(store.wake::<Living>("one").await.is_err());
}

#[tokio::test]
async fn a_body_whose_last_save_failed_does_not_wake_up() {
    let db = TempDb::new("not-kept");
    let store = Store::open(&db.0).unwrap();
    let body = jobs::body().born(&shore(), 5);
    store.keep("two", &body).unwrap();
    store.flush().await.unwrap();
    let other = rusqlite::Connection::open(&db.0).unwrap();
    other
        .execute_batch(
            "CREATE TRIGGER full BEFORE INSERT ON kept BEGIN SELECT RAISE(FAIL, 'full'); END",
        )
        .unwrap();
    store.keep("one", &body).unwrap();
    // Told each time, whatever else is asked in between.
    assert!(store.wake::<Living>("one").await.is_err());
    assert!(store.wake::<Living>("two").await.unwrap().is_some());
    assert!(store.flush().await.is_err());
    assert!(store.wake::<Living>("one").await.is_err());
    other.execute_batch("DROP TRIGGER full").unwrap();
    store.keep("one", &body).unwrap();
    assert!(store.wake::<Living>("one").await.unwrap().is_some());
}

#[tokio::test]
async fn what_could_not_be_read_again_does_not_replace_what_can() {
    #[derive(Serialize, Deserialize)]
    struct Number(f32);
    impl Keep for Number {
        const KIND: &'static str = "number";
        fn age(&self) -> u64 {
            0
        }
    }
    let db = TempDb::new("number");
    let store = Store::open(&db.0).unwrap();
    store.keep("one", &Number(2.0)).unwrap();
    assert!(store.keep("one", &Number(f32::NAN)).is_err());
    let woken: Number = store.wake("one").await.unwrap().expect("a number");
    assert_eq!(woken.0, 2.0);
}
