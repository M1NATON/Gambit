use crate::game::{Game, dest, explain, mate_in_one, side};
use shakmaty::{Chess, Color, Move, Position, Role};
use shakmaty_syzygy::{AmbiguousWdl as W, Tablebase};
use std::sync::OnceLock;

pub fn directory() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if exe.starts_with(base.join("target")) {
        base.join("engine/syzygy")
    } else {
        let dir = exe.with_file_name("syzygy");
        if cfg!(target_os = "macos") && !dir.is_dir() {
            exe.with_file_name("../Resources/syzygy")
        } else {
            dir
        }
    }
}

fn tables() -> &'static Tablebase<Chess> {
    static TABLES: OnceLock<Tablebase<Chess>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut t = Tablebase::new();
        let _ = t.add_directory(directory());
        t
    })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Draw,
    Winner(Color),
    Unclear,
}
#[derive(Debug)]
pub struct Probe {
    pub result: Verdict,
    pub best: Option<Move>,
    pub holds: usize,
}
fn verdict(pos: &Chess) -> Option<Verdict> {
    if pos.is_checkmate() {
        return Some(Verdict::Winner(!pos.turn()));
    }
    if pos.is_stalemate() || pos.is_insufficient_material() || pos.halfmoves() >= 100 {
        return Some(Verdict::Draw);
    }
    Some(match tables().probe_wdl(pos).ok()? {
        W::Win => Verdict::Winner(pos.turn()),
        W::Loss => Verdict::Winner(!pos.turn()),
        W::Draw | W::BlessedLoss | W::CursedWin => Verdict::Draw,
        W::MaybeWin | W::MaybeLoss => Verdict::Unclear,
    })
}
pub fn probe(pos: &Chess) -> Option<Probe> {
    if pos.board().occupied().count() > 4 || pos.is_game_over() {
        return None;
    }
    let result = verdict(pos)?;
    let mut best =
        mate_in_one(pos).or_else(|| tables().best_move(pos).ok().flatten().map(|(m, _)| m));
    let mut holds = 0;
    if result == Verdict::Draw {
        let mut safe = Vec::new();
        for m in pos.legal_moves() {
            let mut next = pos.clone();
            next.play_unchecked(m);
            if verdict(&next)? == Verdict::Draw {
                safe.push(m)
            }
        }
        holds = safe.len();
        if !best.is_some_and(|m| safe.contains(&m)) {
            best = safe.first().copied();
        }
    }
    Some(Probe {
        result,
        best,
        holds,
    })
}

impl Probe {
    pub fn label(&self) -> String {
        match self.result {
            Verdict::Draw => tr!("Ничья при точной игре", "Draw with best play").into(),
            Verdict::Winner(c) => tr_format!("{} выигрывают", "{} wins", side(c)),
            Verdict::Unclear => tr!("На границе 50 ходов", "50-move limit near").into(),
        }
    }
    pub fn advice(&self, pos: &Chess, show: bool) -> String {
        if let Some(m) = self.best {
            let mut next = pos.clone();
            next.play_unchecked(m);
            if next.is_checkmate() {
                return explain(pos, m, !show);
            }
        }
        let board = pos.board();
        let us = pos.turn();
        let goal = match self.result {
            Verdict::Draw if self.holds == 1 => tr!(
                "Только один ход сохраняет ничью.",
                "Only one move holds the draw."
            ),
            Verdict::Draw => tr!("Можно удержать ничью.", "You can hold the draw."),
            Verdict::Winner(c) if c == us => tr!(
                "При точной игре вы выигрываете.",
                "You can win with accurate play."
            ),
            Verdict::Winner(_) => tr!(
                "Соперник может выиграть при точной игре.",
                "Your opponent can win with accurate play."
            ),
            Verdict::Unclear => tr!(
                "Исход зависит от правила 50 ходов.",
                "The result depends on the 50-move rule."
            ),
        };
        let detail = if (board.knights() & board.by_color(us)).any() && board.rooks().any() {
            tr!(
                "Держите коня рядом с королём. Проверьте шахи ладьёй, после которых конь останется без защиты.",
                "Keep your knight close to your king. Watch for rook checks that could leave your knight undefended."
            )
        } else if (board.rooks() & board.by_color(us)).any() && board.knights().any() {
            tr!(
                "Отрезайте короля ладьёй и ищите возможность отделить его от коня. Следите за вилками.",
                "Cut off the king with your rook and try to separate it from the knight. Watch out for forks."
            )
        } else if board.pawns().any() {
            tr!(
                "Сравните, сколько ходов нужно пешке до превращения и успевает ли король её остановить.",
                "Count the moves to promotion. Can the king catch the pawn?"
            )
        } else if (board.queens() | board.rooks()).any() && self.result == Verdict::Winner(us) {
            tr!(
                "Ограничьте короля соперника и подведите своего. Следите, чтобы не получился пат.",
                "Restrict the enemy king and bring yours closer. Watch out for stalemate."
            )
        } else {
            tr!(
                "Проверяйте шахи и свободные поля для короля.",
                "Look for checks and count the king’s escape squares."
            )
        };
        if show && let Some(m) = self.best {
            let mut after = pos.clone();
            after.play_unchecked(m);
            if m.role() == Role::King
                && (after.board().rooks() & after.board().by_color(!us)).any()
                && (after.board().attacks_from(dest(m)) & board.knights() & board.by_color(us))
                    .any()
            {
                return tr_format!(
                    "{goal} С {} король защищает коня. Ладья не сможет забрать его без размена.",
                    "{goal} From {} your king guards the knight. The rook cannot take it without being captured.",
                    dest(m)
                );
            }
        }
        format!("{goal} {detail}")
    }
}

impl Game {
    pub fn occurrences(&self) -> usize {
        let p = &self.last().pos;
        self.frames
            .iter()
            .rev()
            .take(p.halfmoves() as usize + 1)
            .filter(|f| f.pos == *p)
            .count()
    }
    pub fn accepts_draw(&self, probe: Option<&Probe>) -> bool {
        if self.result().is_some() || self.bot() || self.len() == 0 {
            return false;
        }
        if self.settings.two {
            return true;
        }
        if let Some(tb) = probe {
            return tb.result == Verdict::Draw;
        }
        // Outside the tables, require stable equality late in a game.
        self.len() >= 40
            && self.last().pos.halfmoves() >= 8
            && self
                .frames
                .iter()
                .rev()
                .take(6)
                .all(|f| f.evaluation().is_some_and(|v| v.abs() <= 25))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Frame, Record, fen};
    #[test]
    fn only_one_move_saves_the_knight() {
        let pos = fen("3N1K2/8/5k2/8/8/8/r7/8 w - - 63 115");
        let p = probe(&pos).unwrap();
        assert_eq!(p.result, Verdict::Draw);
        assert_eq!(p.holds, 1);
        assert_eq!(p.best, crate::engine::legal(&pos, "f8e8"));
        let mut g = Game::load(Record::default());
        g.frames.push(Frame::new(pos));
        assert!(g.accepts_draw(Some(&p)));
        let win = probe(&fen("8/8/8/8/8/4k3/8/R3K3 w - - 0 1")).unwrap();
        assert_eq!(win.result, Verdict::Winner(Color::White));
        assert!(!g.accepts_draw(Some(&win)));
    }
}

#[cfg(test)]
mod agreement_tests {
    use crate::engine::Line;
    use crate::game::{Game, Record};
    #[test]
    fn agreement_roundtrip_pgn_and_undo() {
        let mut g = Game::load(Record {
            moves: vec!["e2e4".into(), "e7e5".into()],
            ..Default::default()
        });
        assert!(!g.accepts_draw(None));
        g.settings.agreed_draw = true;
        let mut loaded = Game::load(g.record());
        assert_eq!(
            loaded.result().as_deref(),
            Some(tr!("Ничья по соглашению", "Draw by agreement"))
        );
        assert!(loaded.pgn().ends_with("1/2-1/2"));
        loaded.rewind(0);
        assert!(loaded.result().is_none());
    }
    #[test]
    fn stable_evaluations_required_without_tables() {
        let mut g = Game::load(Record::default());
        let mut frame = g.last().clone();
        frame.pos = crate::game::fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 8 21");
        frame.lines.push(Line {
            depth: 15,
            score: 10,
            moves: vec!["e2e4".into()],
        });
        g.frames.resize(41, frame);
        assert!(g.accepts_draw(None));
        g.frames[38].lines[0].score = 150;
        assert!(!g.accepts_draw(None));
    }
}
