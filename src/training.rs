use crate::game::{AUTO, Game};
use shakmaty::Position;

#[derive(Default)]
pub struct Performance {
    pub grades: Vec<usize>,
    pub assisted: usize,
    pub forced: usize,
    pub earlier: usize,
    pub critical: Vec<usize>,
}

impl Performance {
    // Training index, not a population-calibrated matchmaking rating.
    fn quality(grades: &[usize]) -> f32 {
        grades
            .iter()
            .map(|&g| [100., 96., 85., 60., 30., 0.][g])
            .sum::<f32>()
            / grades.len().max(1) as f32
    }
    pub fn quality_pct(&self) -> usize {
        Self::quality(&self.grades).round() as usize
    }
    pub fn estimate(&self) -> Option<(i32, i32)> {
        let n = self.grades.len() as f32;
        if n == 0. {
            return None;
        }
        // Four neutral observations temper very short games.
        let q = (Self::quality(&self.grades) * n + 4. * 75.) / (n + 4.);
        let mid = (1000. + (q - 75.) * if q >= 75. { 50. } else { 18. }).clamp(300., 2250.);
        let spread = (1100. / n.sqrt()).clamp(180., 700.);
        let round = |x: f32| ((x / 50.).round() as i32 * 50).clamp(200, 2500);
        Some((round(mid - spread), round(mid + spread)))
    }
    pub fn adapt(&self, start: usize) -> usize {
        // Filter isolated mistakes. A sequence of independent decisions changes
        // the search policy by at most one tier every three eligible moves.
        let mut level = start;
        for end in (3..=self.grades.len()).step_by(3) {
            let recent = &self.grades[end.saturating_sub(6)..end];
            let q = Self::quality(recent);
            let up = [78., 86., 93., 101.][level];
            let down = [0., 67., 76., 86.][level];
            if q >= up && !recent.contains(&5) {
                level = (level + 1).min(3)
            } else if q < down {
                level = level.saturating_sub(1)
            }
        }
        level
    }
}

impl Game {
    pub fn performance(&self) -> Performance {
        let mut out = Performance::default();
        for i in 1..=self.len() {
            let before = &self.frames[i - 1];
            if before.pos.turn() != self.settings.player() {
                continue;
            }
            let Some(g) = self.grade(i) else { continue };
            if g >= 3 {
                out.critical.push(i)
            }
            if i <= self.settings.measured_from {
                out.earlier += 1
            } else if self.settings.assisted.contains(&i) {
                out.assisted += 1
            } else if before.pos.legal_moves().len() == 1 {
                out.forced += 1
            } else {
                out.grades.push(g)
            }
        }
        out.critical
            .sort_by_key(|&i| std::cmp::Reverse(self.grade(i)));
        out
    }
    pub fn strength(&self) -> usize {
        if self.settings.level == crate::game::ELO {
            0
        } else if self.settings.level == AUTO {
            self.performance().adapt(self.settings.initial_level)
        } else {
            self.settings.level
        }
    }
    pub fn note_help(&mut self) {
        if !self.settings.two && !self.bot() && self.result().is_none() {
            let next = self.len() + 1;
            if !self.settings.assisted.contains(&next) {
                self.settings.assisted.push(next)
            }
        }
    }
    pub fn rewind(&mut self, at: usize) {
        self.frames.truncate(at + 1);
        self.settings.measured_from = self.settings.measured_from.min(at);
        self.settings.resigned = false;
        self.settings.agreed_draw = false;
        self.settings.assisted.retain(|i| *i <= at);
        self.note_help();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::{Line, legal},
        game::Record,
    };
    #[test]
    fn adjusts_in_both_directions() {
        let mut profile = Performance::default();
        assert_eq!(profile.estimate(), None);
        profile.grades = vec![0, 1, 1, 1, 0, 1];
        assert_eq!(profile.adapt(1), 3);
        let strong = profile.estimate().unwrap();
        profile.grades = vec![4, 5, 4, 3, 4, 5];
        assert_eq!(profile.adapt(2), 0);
        assert!(profile.estimate().unwrap().1 < strong.1);
    }
    #[test]
    fn older_games_and_retries_do_not_change_level() {
        let record: Record = serde_json::from_str(
            r#"{"black":false,"level":1,"two":false,
            "moves":["e2e4","e7e5","g1f3","b8c6"],"lines":[],"resigned":false}"#,
        )
        .unwrap();
        let mut game = Game::load(record);
        assert_eq!(game.settings.measured_from, 4);
        game.rewind(2);
        assert_eq!(game.settings.measured_from, 2);
        game.settings.initial_level = 1;
        game.settings.level = AUTO;
        for u in ["b1c3", "b8c6", "g1f3", "g8f6", "f1b5", "f8b4", "e1g1"] {
            game.push(legal(&game.last().pos, u).unwrap());
        }
        let moves: Vec<_> = game.moves().chain(std::iter::once("e8g8".into())).collect();
        for (frame, u) in game.frames.iter_mut().zip(moves) {
            frame.lines.push(Line {
                score: 0,
                depth: 12,
                moves: vec![u],
            });
        }
        let game = Game::load(game.record());
        let p = game.performance();
        assert_eq!((p.earlier, p.assisted, p.grades.len()), (1, 1, 3));
        assert_eq!(game.strength(), 2);
    }
    #[test]
    fn exclude_help_and_replayed_moves() {
        let mut g = Game::load(Record::default());
        let line = |u: &str| Line {
            score: 0,
            depth: 12,
            moves: vec![u.to_string()],
        };
        g.frames[0].lines.push(line("e2e4"));
        g.push(legal(&g.last().pos, "e2e4").unwrap());
        g.frames[1].lines.push(line("c7c5"));
        assert_eq!(g.performance().grades, vec![0]);
        g.rewind(0);
        g.push(legal(&g.last().pos, "d2d4").unwrap());
        g.frames[1].lines.push(line("d7d5"));
        let profile = Game::load(g.record()).performance();
        assert_eq!(profile.assisted, 1);
        assert!(profile.estimate().is_none())
    }
}
