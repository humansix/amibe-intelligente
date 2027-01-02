//! A small world of shapes and colours, seen with French sentences (experiment 51).
//!
//! A scene is a grid of 6 by 6 cells holding one to three shapes (a square, a cross, a bar, a triangle), each of one
//! of four colours, each in a quarter of the grid of its own. A sentence in French names one of them: "il y a une croix
//! verte en haut à gauche."
//!
//! The retina, given as genes, reads the coloured cells one by one, row after row, and hands over four marks for each:
//! its colour, which of its eight neighbours have the same colour, its row and its column. Each mark is a pseudo-word of
//! three consonants, drawn for each world, so that nothing passes through spelling: that "verte" goes with the mark of
//! green must be learned. The retina does not find shapes: it sees cells and their neighbours. Most patterns of
//! neighbours belong to one shape only (the middle of a cross, a corner of a square); the top of a triangle and the top
//! arm of a cross give the same one. Things of the same colour in quarters side by side may touch, and then give
//! patterns of both.

use rand::prelude::*;
use rand::rngs::StdRng;

/// Cells on a side of the grid; each quarter is 3 by 3.
pub const SIDE: usize = 6;
/// The shapes, with whether their name is feminine.
pub const SHAPES: [(&str, bool); 4] = [
    ("carré", false),
    ("croix", true),
    ("barre", true),
    ("triangle", false),
];
/// The cells of each shape, from the top left corner of the box that holds it.
const CELLS: [&[(usize, usize)]; 4] = [
    &[(0, 0), (0, 1), (1, 0), (1, 1)],
    &[(0, 1), (1, 0), (1, 1), (1, 2), (2, 1)],
    &[(0, 0), (0, 1), (0, 2)],
    &[(0, 1), (1, 0), (1, 1), (1, 2)],
];
/// The colours, said of a masculine and of a feminine name.
pub const COLOURS: [(&str, &str); 4] = [
    ("rouge", "rouge"),
    ("bleu", "bleue"),
    ("vert", "verte"),
    ("jaune", "jaune"),
];
/// The quarters of the grid: top left, top right, bottom left, bottom right.
pub const PLACES: [&str; 4] = [
    "en haut à gauche",
    "en haut à droite",
    "en bas à gauche",
    "en bas à droite",
];
/// Ways of saying what is seen.
pub const TEMPLATES: usize = 4;
/// Letters of the marks: consonants, with no "q" (the turn mark) and no "y" (a word of the sentences).
const CONSONANTS: &str = "bcdfghjklmnprstvwxz";
/// Marks: of colours, of patterns of neighbours, of rows, of columns.
const PATTERNS: usize = 256;
const MARKS: usize = 4 + PATTERNS + 2 * SIDE;
/// The eight neighbours of a cell, as steps in rows and columns.
const NEIGHBOURS: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// A shape of a colour in a quarter, its box moved within the quarter by `at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thing {
    pub shape: usize,
    pub colour: usize,
    pub place: usize,
    pub at: (usize, usize),
}

impl Thing {
    /// Its cells in the grid, as rows and columns.
    pub fn cells(&self) -> Vec<(usize, usize)> {
        let (top, left) = (
            3 * (self.place / 2) + self.at.0,
            3 * (self.place % 2) + self.at.1,
        );
        CELLS[self.shape]
            .iter()
            .map(|&(r, c)| (top + r, left + c))
            .collect()
    }

    /// The same thing said the `template`th way.
    pub fn said(&self, template: usize) -> String {
        said(self.shape, self.colour, self.place, template)
    }
}

/// Rows and columns a shape spans.
fn span(shape: usize) -> (usize, usize) {
    let cells = CELLS[shape];
    (
        cells.iter().map(|c| c.0).max().unwrap_or(0) + 1,
        cells.iter().map(|c| c.1).max().unwrap_or(0) + 1,
    )
}

/// A sentence naming a shape of a colour in a quarter, the `template`th way.
pub fn said(shape: usize, colour: usize, place: usize, template: usize) -> String {
    let (name, feminine) = SHAPES[shape];
    let colour = if feminine {
        COLOURS[colour].1
    } else {
        COLOURS[colour].0
    };
    let (a, the) = if feminine {
        ("une", "la")
    } else {
        ("un", "le")
    };
    let place = PLACES[place];
    match template % TEMPLATES {
        0 => format!("il y a {a} {name} {colour} {place}."),
        1 => format!("je vois {a} {name} {colour} {place}."),
        2 => format!("{place}, {a} {name} {colour}."),
        _ => format!("regarde {the} {name} {colour} {place}."),
    }
}

/// What is in sight: things in quarters of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    pub things: Vec<Thing>,
}

impl Scene {
    /// The colour of each cell, if it holds one.
    pub fn grid(&self) -> [[Option<usize>; SIDE]; SIDE] {
        let mut grid = [[None; SIDE]; SIDE];
        for t in &self.things {
            for (r, c) in t.cells() {
                grid[r][c] = Some(t.colour);
            }
        }
        grid
    }

    /// Whether it holds this shape of this colour in this quarter.
    pub fn holds(&self, thing: &Thing) -> bool {
        self.things
            .iter()
            .any(|t| t.shape == thing.shape && t.colour == thing.colour && t.place == thing.place)
    }
}

/// The eyes: marks drawn for a world, and how a scene is handed over with them.
#[derive(Debug, Clone)]
pub struct Retina {
    marks: Vec<String>,
}

impl Retina {
    /// Marks of three consonants drawn at random, all different.
    pub fn drawn(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let letters: Vec<char> = CONSONANTS.chars().collect();
        let mut marks: Vec<String> = Vec::with_capacity(MARKS);
        while marks.len() < MARKS {
            let mark: String = (0..3)
                .map(|_| letters[rng.random_range(0..letters.len())])
                .collect();
            if !marks.contains(&mark) {
                marks.push(mark);
            }
        }
        Self { marks }
    }

    /// The mark of a colour.
    pub fn colour(&self, colour: usize) -> &str {
        &self.marks[colour]
    }

    /// The mark of a pattern of neighbours of the same colour, one bit for each of the eight.
    pub fn pattern(&self, pattern: usize) -> &str {
        &self.marks[4 + pattern]
    }

    /// The marks of a row and of a column.
    pub fn row(&self, row: usize) -> &str {
        &self.marks[4 + PATTERNS + row]
    }

    pub fn column(&self, column: usize) -> &str {
        &self.marks[4 + PATTERNS + SIDE + column]
    }

    /// All its marks.
    pub fn marks(&self) -> &[String] {
        &self.marks
    }

    /// What it hands over of a scene: for each coloured cell, row after row, the marks of its colour, of the pattern of
    /// its neighbours of the same colour, of its row and of its column; a full stop at the end.
    pub fn sees(&self, scene: &Scene) -> String {
        let grid = scene.grid();
        let mut marks: Vec<&str> = Vec::new();
        for (r, cells) in grid.iter().enumerate() {
            for (c, cell) in cells.iter().enumerate() {
                let Some(colour) = *cell else {
                    continue;
                };
                let mut pattern = 0;
                for (k, &(dr, dc)) in NEIGHBOURS.iter().enumerate() {
                    let (rr, cc) = (r as isize + dr, c as isize + dc);
                    if (0..SIDE as isize).contains(&rr)
                        && (0..SIDE as isize).contains(&cc)
                        && grid[rr as usize][cc as usize] == Some(colour)
                    {
                        pattern |= 1 << k;
                    }
                }
                marks.extend([
                    self.colour(colour),
                    self.pattern(pattern),
                    self.row(r),
                    self.column(c),
                ]);
            }
        }
        format!("{}.", marks.join(" "))
    }
}

/// Scenes drawn at random. One colour of each shape is never seen while learning, each colour once: the pairs held.
#[derive(Debug)]
pub struct World {
    rng: StdRng,
    /// The colour held for each shape.
    pub held: [usize; 4],
}

impl World {
    pub fn new(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut held = [0, 1, 2, 3];
        held.shuffle(&mut rng);
        Self { rng, held }
    }

    /// A number below `n`, at random.
    pub fn below(&mut self, n: usize) -> usize {
        self.rng.random_range(0..n)
    }

    /// Whether this shape of this colour is a pair held.
    pub fn is_held(&self, shape: usize, colour: usize) -> bool {
        self.held[shape] == colour
    }

    /// A thing in this quarter, of a pair held or not.
    fn thing(&mut self, place: usize, held: bool) -> Thing {
        let shape = self.below(SHAPES.len());
        let colour = if held {
            self.held[shape]
        } else {
            let others: Vec<usize> = (0..COLOURS.len())
                .filter(|&c| c != self.held[shape])
                .collect();
            others[self.below(others.len())]
        };
        let (rows, columns) = span(shape);
        let at = (self.below(4 - rows), self.below(4 - columns));
        Thing {
            shape,
            colour,
            place,
            at,
        }
    }

    /// A scene of `count` things (one to four), each in a quarter of its own, none of a pair held.
    pub fn scene(&mut self, count: usize) -> Scene {
        let mut places = [0, 1, 2, 3];
        places.shuffle(&mut self.rng);
        Scene {
            things: places[..count.clamp(1, 4)]
                .iter()
                .map(|&p| self.thing(p, false))
                .collect(),
        }
    }

    /// A scene of one thing, of a pair held.
    pub fn held_scene(&mut self) -> Scene {
        let place = self.below(PLACES.len());
        Scene {
            things: vec![self.thing(place, true)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_consonants_no_word_said_and_none_begins_another() {
        let retina = Retina::drawn(3);
        let marks = retina.marks();
        assert_eq!(marks.len(), MARKS);
        let words: Vec<String> = (0..4)
            .flat_map(|s| (0..4).flat_map(move |c| (0..4).map(move |p| (s, c, p))))
            .flat_map(|(s, c, p)| (0..TEMPLATES).map(move |t| said(s, c, p, t)))
            .flat_map(|s| {
                s.split([' ', ',', '.'])
                    .filter(|w| !w.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect();
        for (k, m) in marks.iter().enumerate() {
            assert_eq!(m.chars().count(), 3);
            assert!(m.chars().all(|ch| CONSONANTS.contains(ch)), "{m}");
            assert!(!m.starts_with('q'));
            assert!(!words.iter().any(|w| w.starts_with(m.as_str())), "{m}");
            assert!(
                !marks
                    .iter()
                    .enumerate()
                    .any(|(j, o)| j != k && o.starts_with(m.as_str())),
                "{m}"
            );
        }
        // Drawn again for another world, they differ.
        assert_ne!(Retina::drawn(4).marks(), marks);
    }

    #[test]
    fn scenes_keep_quarters_apart_and_never_show_a_pair_held_while_learning() {
        let mut world = World::new(5);
        for k in 0..2_000 {
            let scene = world.scene(1 + k % 3);
            assert_eq!(scene.things.len(), 1 + k % 3);
            let mut places: Vec<usize> = scene.things.iter().map(|t| t.place).collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!(places.len(), scene.things.len());
            for t in &scene.things {
                assert!(!world.is_held(t.shape, t.colour));
                for (r, c) in t.cells() {
                    assert_eq!((r / 3) * 2 + c / 3, t.place, "{t:?}");
                }
            }
            let held = world.held_scene();
            assert!(world.is_held(held.things[0].shape, held.things[0].colour));
        }
        // Each colour is held with one shape, so every colour is still said of a masculine and of a feminine name.
        let mut held = world.held;
        held.sort_unstable();
        assert_eq!(held, [0, 1, 2, 3]);
    }

    #[test]
    fn the_retina_hands_over_four_marks_for_each_coloured_cell() {
        let retina = Retina::drawn(7);
        let cross = Thing {
            shape: 1,
            colour: 2,
            place: 0,
            at: (0, 0),
        };
        let seen = retina.sees(&Scene {
            things: vec![cross],
        });
        let marks: Vec<&str> = seen.trim_end_matches('.').split(' ').collect();
        assert_eq!(marks.len(), 5 * 4);
        // The middle of the cross, the third cell read, has its four neighbours up, left, right and down.
        let middle = (1 << 1) | (1 << 3) | (1 << 4) | (1 << 6);
        assert_eq!(marks[8], retina.colour(2));
        assert_eq!(marks[9], retina.pattern(middle));
        assert_eq!(marks[10], retina.row(1));
        assert_eq!(marks[11], retina.column(1));
        // The top of a triangle and the top arm of a cross give the same pattern; no other is shared.
        let patterns = |shape: usize| -> Vec<String> {
            let thing = Thing {
                shape,
                colour: 0,
                place: 0,
                at: (0, 0),
            };
            let seen = retina.sees(&Scene {
                things: vec![thing],
            });
            let marks: Vec<String> = seen
                .trim_end_matches('.')
                .split(' ')
                .map(str::to_string)
                .collect();
            marks.chunks(4).map(|m| m[1].clone()).collect()
        };
        let all: Vec<Vec<String>> = (0..4).map(patterns).collect();
        let mut shared = Vec::new();
        for a in 0..4 {
            for b in a + 1..4 {
                for p in &all[a] {
                    if all[b].contains(p) {
                        shared.push((a, b));
                    }
                }
            }
        }
        assert_eq!(shared, vec![(1, 3)]);
        assert_eq!(cross.said(0), "il y a une croix verte en haut à gauche.");
        assert_eq!(
            said(3, 1, 3, 3),
            "regarde le triangle bleu en bas à droite."
        );
        assert_eq!(said(0, 2, 1, 2), "en haut à droite, un carré vert.");
    }
}
