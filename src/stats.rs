use crate::{
    game::{Game, Library},
    training::Performance,
};
use shakmaty::Position;

#[derive(Default)]
pub struct Summary {
    // All games, then white and black separately.
    pub totals: [Totals; 3],
    pub games: Vec<Entry>,
    pub current: Option<Entry>,
}

#[derive(Default)]
pub struct Totals {
    pub result: [usize; 3],
    pub counts: [usize; 6],
    pub play: Performance,
    pub lessons: Vec<(Option<usize>, usize)>,
}

pub struct Entry {
    pub index: Option<usize>,
    pub black: bool,
    pub result: usize,
    pub label: String,
    pub moves: usize,
    pub quality: Option<usize>,
    pub errors: usize,
}

impl Summary {
    pub fn collect(library: &Library) -> Self {
        let mut out = Self::default();
        for (index, r) in std::iter::once((None, &library.current))
            .chain(library.past.iter().enumerate().map(|(i, r)| (Some(i), r)))
        {
            if r.two || (r.moves.is_empty() && !r.resigned) {
                continue;
            }
            let game = Game::load(r.clone());
            let finished = game.result().is_some();
            if !finished && index.is_some() {
                continue;
            }
            let p = game.performance();
            let result = if r.resigned || game.last().pos.is_checkmate() {
                if game.last().pos.turn() == r.player() {
                    2
                } else {
                    0
                }
            } else {
                1
            };
            let entry = Entry {
                index,
                black: r.black,
                result,
                label: r.label(),
                moves: game.len().div_ceil(2),
                quality: (!p.grades.is_empty()).then(|| p.quality_pct()),
                errors: p.critical.len(),
            };
            if !finished {
                out.current = Some(entry);
                continue;
            }
            let lessons: Vec<_> = p
                .critical
                .iter()
                .copied()
                .filter(|&i| {
                    i > game.settings.measured_from
                        && !game.settings.assisted.contains(&i)
                        && game.frames[i - 1]
                            .lines
                            .iter()
                            .any(|l| l.first(&game.frames[i - 1].pos) != game.frames[i].played)
                })
                .map(|i| (index, i))
                .collect();
            for i in [0, 1 + usize::from(r.black)] {
                let t = &mut out.totals[i];
                t.result[result] += 1;
                t.lessons.extend_from_slice(&lessons);
                for &grade in &p.grades {
                    t.counts[grade] += 1;
                }
                t.play.grades.extend_from_slice(&p.grades);
            }
            out.games.push(entry);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Record;
    fn record(moves: &str) -> Record {
        Record {
            moves: moves.split_whitespace().map(str::to_string).collect(),
            ..Default::default()
        }
    }
    #[test]
    fn results_by_color_and_mode() {
        let loss = record("f2f3 e7e5 g2g4 d8h4");
        let draw = record("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8");
        let lib = Library {
            current: record("e2e4"),
            past: vec![
                loss.clone(),
                Record {
                    black: true,
                    ..loss.clone()
                },
                draw,
                Record { two: true, ..loss },
                record("a2a3"),
                Record {
                    resigned: true,
                    black: true,
                    ..record("e2e4")
                },
            ],
            ..Default::default()
        };
        let s = Summary::collect(&lib);
        assert!(s.current.is_some());
        assert_eq!(s.totals[0].result, [1, 1, 2]);
        assert_eq!(s.totals[1].result, [0, 1, 1]);
        assert_eq!(s.totals[2].result, [1, 0, 1]);
        assert!(s.totals[0].play.grades.is_empty());
    }
    #[test]
    fn color_persists_without_rerolling_on_load() {
        let mut lib = Library::default();
        lib.start(Record::default(), true);
        let black = lib.current.black;
        let mut saved: Library =
            serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
        assert!(saved.random_side);
        assert_eq!(Game::load(saved.current.clone()).settings.black, black);
        saved.start(
            Record {
                black: !black,
                ..Default::default()
            },
            false,
        );
        assert!(!saved.random_side);
        assert_ne!(saved.current.black, black);
    }
}
