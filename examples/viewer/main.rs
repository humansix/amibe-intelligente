//! Records a few lives and writes a page that replays them. Open it in a browser: it needs no network.
//!
//!     cargo run --release --example viewer -- [file] [seed]

use amibe_intelligente::life::bodies::{Bodies, Calling, Look, Pasture, Scene, Tie, Trades};
use amibe_intelligente::worlds::commons::sociable;
use serde_json::{Value, json};

/// One frame every so many steps: the page draws what is in between.
const EVERY: u64 = 4;
const PAGE: &str = include_str!("page.html");

fn main() {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or("target/viewer.html".into());
    let seed = args.next().map_or(1, |n| n.parse().expect("a number"));
    let hunt = Bodies {
        size: 16,
        group: 4,
        tie: Tie::Bond,
        sharing: true,
        in_step: false,
        knowing: false,
        physiology: sociable(),
        limit: 4_000,
        pasture: Pasture::default(),
        trades: None,
    };
    let lean = Pasture {
        foods: 25,
        preys: 0,
        ..Pasture::default()
    };
    let trades = |nerves, calling| {
        Some(Trades {
            gain: 1.5,
            born: &[],
            calling,
            nerves,
        })
    };
    let alone = Bodies {
        tie: Tie::Nothing,
        sharing: false,
        pasture: lean,
        trades: trades(false, None),
        ..hunt
    };
    // The rule of experiment 14.
    let rule = Calling {
        rate: 0.2,
        habit: 0.0,
        brake: 1.0,
        spreads: true,
        hunger: 0.5,
        leaning: 0.0,
    };
    let divided = Bodies {
        pasture: lean,
        trades: trades(true, Some(rule)),
        ..hunt
    };
    let scenes = [("trades", divided), ("alone", alone), ("hunt", hunt)];
    let lives: Vec<Value> = scenes
        .iter()
        .map(|(name, bodies)| record(name, bodies, seed))
        .collect();
    let data = json!({ "every": EVERY, "seed": seed, "lives": lives });
    assert!(PAGE.contains("/*DATA*/null"));
    let page = PAGE.replace("/*DATA*/null", &data.to_string());
    std::fs::write(&file, page).expect("cannot write the page");
    println!("Open {file} in a browser.");
}

fn record(name: &str, bodies: &Bodies, seed: u64) -> Value {
    let mut frames = Vec::new();
    let mut last = None;
    bodies.watch(seed, |scene| {
        if scene.step % EVERY == 1 {
            frames.push(frame(&scene));
        }
        last = Some(scene);
    });
    // The end is always shown: it may be when the last ones die.
    if let Some(scene) = last.filter(|scene| scene.step % EVERY != 1) {
        frames.push(frame(&scene));
    }
    let land = &bodies.pasture;
    json!({
        "name": name,
        "side": land.side,
        "limit": bodies.limit,
        "plenty": land.plenty,
        "famine": land.famine,
        "full": bodies.physiology.max_energy,
        "nerves": bodies.trades.is_some_and(|trades| trades.nerves),
        "sharing": bodies.sharing,
        "frames": frames,
    })
}

/// Short lists rather than names: there are thousands of them.
fn frame(scene: &Scene) -> Value {
    let points = |all: &[(f32, f32)]| -> Vec<i32> {
        all.iter()
            .flat_map(|at| [tenths(at.0), tenths(at.1)])
            .collect()
    };
    let amibes: Vec<Value> = scene
        .amibes
        .iter()
        .map(|look| look.as_ref().map_or(Value::Null, amibe))
        .collect();
    json!([
        points(&scene.foods),
        points(&scene.preys),
        amibes,
        scene.step
    ])
}

fn amibe(look: &Look) -> Value {
    let round = |all: &[f32]| -> Vec<i32> { all.iter().map(|x| x.round() as i32).collect() };
    let active = look
        .active
        .iter()
        .rev()
        .fold(0, |all, &on| all * 2 + u16::from(on));
    let percent = |x: &f32| (100.0 * x).round() as i32;
    json!([
        tenths(look.at.0),
        tenths(look.at.1),
        round(&look.energy),
        active,
        look.smells.iter().map(percent).collect::<Vec<_>>(),
        round(&look.pushes),
        round(&look.follows),
        round(&look.expects),
        look.shares.iter().map(percent).collect::<Vec<_>>(),
        look.stuck_to,
        look.foods + look.meals,
        look.received.round() as i32,
    ])
}

fn tenths(x: f32) -> i32 {
    (10.0 * x).round() as i32
}
