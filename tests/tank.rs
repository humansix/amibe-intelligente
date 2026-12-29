use amibe_intelligente::base::link::{self, Frame};
use amibe_intelligente::lab::free_living;
use amibe_intelligente::life::organism::{Birth, Organism, OrganismMsg, live};
use amibe_intelligente::storage::persistence::Store;
use amibe_intelligente::worlds::tank::{Tank, TankMsg, Tanks};
use amibe_intelligente::worlds::world::Scents;
use ractor::Actor;
use tokio::net::{TcpListener, TcpStream};

/// Two tanks linked by TCP: an amibe that has not lived yet learns from the one across the network.
#[tokio::test(flavor = "multi_thread")]
async fn a_lesson_crosses_the_network() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (there, here) = tokio::join!(TcpStream::connect(address), listener.accept());
    let (to_there, _from_there) = link::open(here.unwrap().0).unwrap();
    let (_to_here, mut from_here) = link::open(there.unwrap()).unwrap();

    let store = Store::open(":memory:").unwrap();
    let birth = |seed| Birth {
        seed,
        scents: Scents::Informative,
        physiology: free_living(),
        swapped: false,
    };
    let (talker, _) = Organism::awaken("talker", store.clone(), birth(1))
        .await
        .unwrap();
    let (listening, _) = Organism::awaken("listener", store, birth(2)).await.unwrap();
    // What the far tank would send on, if it wrongly did.
    let (back, mut sent_back) = tokio::sync::mpsc::unbounded_channel();
    let (near, _) = Actor::spawn(None, Tank, (5, vec![to_there])).await.unwrap();
    let (far, _) = Actor::spawn(None, Tank, (5, vec![back])).await.unwrap();
    let organism = talker.clone();
    ractor::call!(near, |done| TankMsg::Join { organism, done }).unwrap();
    let organism = listening.clone();
    ractor::call!(far, |done| TankMsg::Join { organism, done }).unwrap();
    let tanks = Tanks::default();
    tanks.insert(5, far.clone());

    let life = live(&talker, 500).await.unwrap();
    let eaten = life.food + life.poison;
    assert!(eaten > 0, "pick a seed that meets something");
    let mut received = 0;
    while received < eaten {
        let Frame::Lessons { colony, lessons } = link::read_frame(&mut from_here).await.unwrap()
        else {
            panic!("only lessons were sent");
        };
        received += lessons.len() as u64;
        tanks.arrive(colony, lessons);
    }
    let heard = loop {
        let [near, heard] = ractor::call!(listening, OrganismMsg::Delays).unwrap();
        assert_eq!(near.lessons, 0);
        if heard.lessons >= eaten {
            break heard;
        }
        tokio::task::yield_now().await;
    };
    assert_eq!(heard.lessons, eaten);
    let listener = ractor::call!(listening, OrganismMsg::Inspect).unwrap();
    assert_eq!(listener.age, 0);
    let learned = (0..2).any(|scent| listener.engine.meaning(scent).iter().any(|&m| m != 0.0));
    assert!(learned, "it heard but learned nothing");

    let [own, _] = ractor::call!(talker, OrganismMsg::Delays).unwrap();
    assert_eq!(own.lessons, 0, "the talker heard itself");
    far.drain_and_wait(None).await.unwrap();
    assert!(
        sent_back.try_recv().is_err(),
        "a lesson goes round in circles"
    );
}

/// On a single thread, organisms that live at full speed must still let the tank pass the lessons.
#[tokio::test(flavor = "current_thread")]
async fn organisms_leave_room_for_the_tank() {
    let store = Store::open(":memory:").unwrap();
    let (tank, _) = Actor::spawn(None, Tank, (0, vec![])).await.unwrap();
    let mut members = Vec::new();
    for seed in 5..=6 {
        let birth = Birth {
            seed,
            scents: Scents::Informative,
            physiology: free_living(),
            swapped: false,
        };
        let (member, _) = Organism::awaken(&seed.to_string(), store.clone(), birth)
            .await
            .unwrap();
        let organism = member.clone();
        ractor::call!(tank, |done| TankMsg::Join { organism, done }).unwrap();
        members.push(member);
    }
    let (a, b) = tokio::join!(live(&members[0], 3_000), live(&members[1], 3_000));
    assert!(
        !a.unwrap().died && !b.unwrap().died,
        "pick seeds that survive"
    );
    for member in members {
        let [near, _] = ractor::call!(member, OrganismMsg::Delays).unwrap();
        assert!(near.lessons > 50, "only {} lessons", near.lessons);
        let mean = near.total_delay / near.lessons;
        assert!(mean < 200, "lessons arrive {mean} steps late");
    }
}
