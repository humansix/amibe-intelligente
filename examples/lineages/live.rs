//! A page that follows a run, in a browser. It needs no network. Shared by the examples about lineages.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use amibe_intelligente::genes::lineage::{Genes, Lineage, World};
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::phrase::Upset;
use serde_json::{Value, json};

/// Steps between two images, generations between two bodies shown.
const EVERY: usize = 4;
const SHOWN: usize = 5;

/// Student's, for 95%, by number of values from 2.
const STUDENT: [f32; 9] = [12.71, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31, 2.26];

/// Mean and 95% margin.
pub fn mean(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0).max(1.0);
    let wide = STUDENT.get(values.len().wrapping_sub(2)).unwrap_or(&2.2);
    (mean, wide * (spread / n).sqrt())
}

/// A life of one body, to watch.
fn scene(genes: &Genes, lineage: &Lineage, generation: usize, seed: u64, steps: usize) -> Value {
    let land = shore();
    let mut path = Vec::new();
    let (mut items, mut moved): (Vec<[f32; 2]>, Vec<Value>) = (Vec::new(), Vec::new());
    let (mut kinds, mut step, mut open) = (Vec::new(), 0, None);
    let swapped = match lineage.world.upset(seed) {
        Upset::Swapped => true,
        Upset::Changed(changed) => changed.grips,
        _ => false,
    };
    let long = (1, steps);
    genes.live(lineage, &land, seed, long, |seen| {
        let foods = seen
            .foods
            .iter()
            .map(|i| (i.at, usize::from(i.food == swapped)));
        let all: Vec<_> = foods
            .chain(seen.poisons.iter().map(|i| (i.at, 2)))
            .collect();
        if items.is_empty() {
            items = all.iter().map(|&((x, y), _)| [x, y]).collect();
            kinds = all
                .iter()
                .map(|&((x, y), kind)| json!([x, y, kind]))
                .collect();
        }
        for (index, (&((x, y), kind), old)) in all.iter().zip(&mut items).enumerate() {
            if *old != [x, y] {
                *old = [x, y];
                let how = if kind == 2 {
                    2
                } else {
                    usize::from(open != Some(kind == 0))
                };
                moved.push(json!([step / EVERY, index, x, y, how]));
            }
        }
        if step % EVERY == 0 {
            path.push(json!([seen.at.0, seen.at.1, seen.open == Some(true)]));
        }
        // An item reached now is seen gone at the next step.
        open = seen.open;
        step += 1;
    });
    json!({"side": land.side, "generation": generation, "swapped": swapped, "items": kinds, "moved": moved, "path": path})
}

/// What a page shows of a row: its curves so far, and one body.
struct Shown {
    curves: Vec<Vec<f32>>,
    scene: Value,
}

pub struct Live {
    /// Without extension.
    pub file: &'static str,
    /// What this page says, if not what page.html says: a script.
    pub words: &'static str,
    /// Way, world, lineage, and the world where a body is shown.
    pub rows: Vec<(&'static str, &'static str, Lineage, World)>,
    /// Steps of the life shown.
    pub shown: usize,
}

impl Live {
    fn write(&self, shown: &[Mutex<Shown>], generations: usize) {
        let rows: Vec<Value> = self
            .rows
            .iter()
            .zip(shown)
            .map(|((way, world, ..), shown)| {
                let shown = shown.lock().expect("a page");
                json!({"way": way, "world": world, "curves": shown.curves, "scene": shown.scene})
            })
            .collect();
        let data = json!({"generations": generations, "rows": rows});
        // Whole at once: the page may be reading.
        let [part, whole] = ["tmp", "js"].map(|end| format!("{}.{end}", self.file));
        std::fs::write(&part, format!("lineages({data})"))
            .and_then(|()| std::fs::rename(&part, &whole))
            .expect("target/ can be written");
    }

    /// The last generation of each job, a row and the rank of a lineage. The page follows.
    pub fn run(&self, jobs: &[(usize, u64)], first: u64, generations: usize) -> Vec<Vec<Genes>> {
        let lineages = jobs.iter().map(|(_, l)| l + 1).max().unwrap_or(0) as usize;
        let empty = || Shown {
            curves: vec![Vec::new(); lineages],
            scene: Value::Null,
        };
        let shown: Vec<Mutex<Shown>> = self.rows.iter().map(|_| Mutex::new(empty())).collect();
        let page = include_str!("page.html").replace("/* words */", self.words);
        std::fs::write(format!("{}.html", self.file), page).expect("target/ can be written");
        let done = AtomicBool::new(false);
        let bodies = std::thread::scope(|scope| {
            scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    self.write(&shown, generations);
                    std::thread::park_timeout(Duration::from_secs(2));
                }
            });
            let bodies = in_parallel(jobs, |&(r, l)| {
                let (_, _, lineage, seen) = &self.rows[r];
                let mut generation = 0;
                lineage.run(&shore(), first + l, generations, |bodies, worth| {
                    let last = generation + 1 == generations;
                    let scene = (l == 0 && (generation % SHOWN == 0 || last)).then(|| {
                        let there = Lineage {
                            world: *seen,
                            ..*lineage
                        };
                        let seed = (generation / SHOWN) as u64;
                        scene(&bodies[0], &there, generation, seed, self.shown)
                    });
                    let mut shown = shown[r].lock().expect("a page");
                    shown.curves[l as usize].push(worth * 1_000.0 / lineage.steps as f32);
                    if let Some(scene) = scene {
                        shown.scene = scene;
                    }
                    generation += 1;
                })
            });
            done.store(true, Ordering::Relaxed);
            bodies
        });
        self.write(&shown, generations);
        bodies
    }
}
