use amibe_intelligente::lab::{self, Trial, free_living};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::life::organism::{Birth, Organism, SAVE_EVERY, live};
use amibe_intelligente::storage::persistence::Store;
use amibe_intelligente::worlds::world::Scents;

fn physiology() -> Physiology {
    Physiology {
        surprise: 1.0,
        ..free_living()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_organism_lives_exactly_like_in_the_lab() {
    let store = Store::open(":memory:").unwrap();
    let limit = SAVE_EVERY - 1;
    let mut deaths = 0;
    for seed in 0..12 {
        let trial = Trial {
            scents: Scents::Reversing { every: 1_000 },
            physiology: physiology(),
            innate_knowledge: false,
            limit,
            check_every: 1,
        };
        let expected = lab::live(seed, &trial);
        let birth = Birth {
            swapped: false,
            seed,
            scents: trial.scents,
            physiology: trial.physiology,
        };
        let name = format!("amibe {seed}");
        let (actor, _) = Organism::awaken(&name, store.clone(), birth).await.unwrap();
        let life = live(&actor, limit).await.unwrap();
        assert_eq!((life.age, life.died), (expected.age, expected.died));
        let food = expected.eaten.iter().filter(|&&food| food).count() as u64;
        assert_eq!(
            (life.food, life.food + life.poison),
            (food, expected.eaten.len() as u64)
        );
        deaths += u32::from(life.died);
    }
    assert!(deaths > 0, "no death was compared");
}

/// Being killed after a periodic save and waking up from it must change nothing at all.
#[tokio::test(flavor = "multi_thread")]
async fn a_life_interrupted_goes_on_as_if_it_never_stopped() {
    let path = std::env::temp_dir().join(format!("amibe-organism-{}.db", std::process::id()));
    let birth = Birth {
        swapped: false,
        seed: 7,
        scents: Scents::Informative,
        physiology: physiology(),
    };

    let store = Store::open(":memory:").unwrap();
    let (actor, _) = Organism::awaken("a", store, birth).await.unwrap();
    let whole = live(&actor, 3 * SAVE_EVERY + 500).await.unwrap();
    assert!(!whole.died, "pick a seed that survives");

    // Same life in two parts, killed without warning after its second save.
    let store = Store::open(&path).unwrap();
    let (actor, resumed) = Organism::awaken("a", store.clone(), birth).await.unwrap();
    assert!(!resumed);
    live(&actor, 2 * SAVE_EVERY + 777).await.unwrap();
    actor.kill_and_wait(None).await.unwrap();
    store.flush().await.unwrap();
    drop(store);

    let store = Store::open(&path).unwrap();
    let (actor, resumed) = Organism::awaken("a", store, birth).await.unwrap();
    assert!(resumed);
    let rest = live(&actor, SAVE_EVERY + 500).await.unwrap();
    assert_eq!(rest, whole);

    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_request_is_refused_without_harm() {
    let birth = Birth {
        seed: 7,
        scents: Scents::Informative,
        physiology: physiology(),
        swapped: false,
    };
    let store = Store::open(":memory:").unwrap();
    let (actor, _) = Organism::awaken("a", store, birth).await.unwrap();
    // Polled in order: the long life is asked first.
    let (long, second) = tokio::join!(biased; live(&actor, 20_000), live(&actor, 10));
    assert!(second.is_err());
    assert_eq!(long.unwrap().age, 20_000);
    assert_eq!(live(&actor, 10).await.unwrap().age, 20_010);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_organism_does_not_wake_up_from_a_failed_save() {
    let path = std::env::temp_dir().join(format!("amibe-failed-{}.db", std::process::id()));
    let birth = Birth {
        seed: 7,
        scents: Scents::Informative,
        physiology: physiology(),
        swapped: false,
    };
    let store = Store::open(&path).unwrap();
    let (actor, _) = Organism::awaken("a", store.clone(), birth).await.unwrap();
    live(&actor, 100).await.unwrap();
    // Someone else breaks the table: the save on stop fails.
    let other = rusqlite::Connection::open(&path).unwrap();
    other
        .execute_batch("ALTER TABLE organisms RENAME TO away")
        .unwrap();
    actor.stop_and_wait(None, None).await.unwrap();
    assert!(Organism::awaken("a", store.clone(), birth).await.is_err());
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}
