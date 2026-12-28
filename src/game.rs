use crate::engine::{Line, MATE, legal};
use serde::{Deserialize, Serialize};
use shakmaty::{
    CastlingMode, Chess, Color, Move, Position, Role, Square, fen::Fen, san::SanPlus, uci::UciMove,
};
use std::path::PathBuf;

pub const AUTO: usize = 4;
pub const ELO: usize = 5;
pub const RATINGS: &[u16] = &[
    400, 600, 800, 1000, 1200, 1320, 1400, 1500, 1600, 1700, 1800, 1900, 2000, 2100, 2200, 2300,
    2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3190,
];
fn default_elo() -> u16 {
    1500
}
pub fn levels() -> [&'static str; 5] {
    [
        tr!("Новичок", "Beginner"),
        tr!("Любитель", "Casual"),
        tr!("Опытный", "Advanced"),
        tr!("Мастер", "Master"),
        tr!("Адаптивный", "Adaptive"),
    ]
}
fn legacy_start() -> usize {
    usize::MAX
}
pub fn grades() -> [&'static str; 6] {
    [
        tr!("Лучший ход", "Best move"),
        tr!("Отличный ход", "Excellent"),
        tr!("Хороший ход", "Good move"),
        tr!("Неточность", "Inaccuracy"),
        tr!("Ошибка", "Mistake"),
        tr!("Зевок", "Blunder"),
    ]
}
pub const MARKS: [&str; 6] = ["★", "!", "✓", "?!", "?", "??"];
pub fn side(c: Color) -> &'static str {
    if c.is_white() {
        tr!("Белые", "White")
    } else {
        tr!("Чёрные", "Black")
    }
}
pub fn dest(m: Move) -> Square {
    UciMove::from_standard(m).to().unwrap()
}
pub fn piece(r: Role) -> &'static str {
    match r {
        Role::King => tr!("Король", "King"),
        Role::Queen => tr!("Ферзь", "Queen"),
        Role::Bishop => tr!("Слон", "Bishop"),
        Role::Knight => tr!("Конь", "Knight"),
        Role::Rook => tr!("Ладья", "Rook"),
        Role::Pawn => tr!("Пешка", "Pawn"),
    }
}
pub fn object(r: Role) -> &'static str {
    match r {
        Role::King => tr!("короля", "the king"),
        Role::Queen => tr!("ферзя", "the queen"),
        Role::Bishop => tr!("слона", "the bishop"),
        Role::Knight => tr!("коня", "the knight"),
        Role::Rook => tr!("ладью", "the rook"),
        Role::Pawn => tr!("пешку", "the pawn"),
    }
}
pub fn value(r: Role) -> i32 {
    match r {
        Role::Pawn => 1,
        Role::Knight | Role::Bishop => 3,
        Role::Rook => 5,
        Role::Queen => 9,
        Role::King => 100,
    }
}
pub fn fen(s: &str) -> Chess {
    s.parse::<Fen>()
        .unwrap()
        .into_position(CastlingMode::Standard)
        .unwrap()
}
pub fn puzzles() -> [(&'static str, &'static str); 10] {
    [
        (
            tr!("Последняя горизонталь", "Back rank"),
            "6k1/5ppp/8/8/8/8/8/4R1K1 w - - 0 1",
        ),
        (
            tr!("Под защитой короля", "Guarded by the king"),
            "7k/8/5K2/8/8/8/8/6Q1 w - - 0 1",
        ),
        (
            tr!("Открытая диагональ", "Open diagonal"),
            "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2",
        ),
        (
            tr!("Две ладьи", "Two rooks"),
            "k7/7R/3R4/8/8/8/8/6K1 w - - 0 1",
        ),
        (
            tr!("Спёртый мат", "Smothered mate"),
            "6rk/6pp/8/4N3/8/8/8/6K1 w - - 0 1",
        ),
        (
            tr!("На краю доски", "On the edge"),
            "7k/8/6K1/8/8/8/8/R7 w - - 0 1",
        ),
        (
            tr!("Чёрные атакуют", "Black attacks"),
            "4r1k1/8/8/8/8/8/5PPP/6K1 b - - 0 1",
        ),
        (
            tr!("Мат в дебюте", "An early mate"),
            "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
        ),
        (
            tr!("Превращение", "Promotion"),
            "6k1/3P1ppp/8/8/8/8/8/K7 w - - 0 1",
        ),
        (
            tr!("Конь и ладья", "Knight and rook"),
            "7k/6p1/5N2/8/8/8/8/R5K1 w - - 0 1",
        ),
    ]
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Record {
    pub black: bool,
    pub level: usize,
    #[serde(default = "default_elo")]
    pub elo: u16,
    pub two: bool,
    #[serde(default)]
    pub coach_off: bool,
    pub moves: Vec<String>,
    pub lines: Vec<Vec<Line>>,
    pub resigned: bool,
    #[serde(default)]
    pub agreed_draw: bool,
    #[serde(default)]
    pub assisted: Vec<usize>,
    #[serde(default = "legacy_start")]
    pub measured_from: usize,
    #[serde(default)]
    pub initial_level: usize,
}
impl Record {
    pub fn coached(&self) -> bool {
        self.two || !self.coach_off
    }
    pub fn rating(&self) -> u16 {
        if RATINGS.contains(&self.elo) {
            self.elo
        } else {
            default_elo()
        }
    }
    pub fn level_name(&self) -> String {
        if self.level == ELO {
            let n = self.rating();
            format!(
                "{}{n} {}",
                if n < 1320 { "≈" } else { "" },
                tr!("Эло", "Elo")
            )
        } else {
            levels()[self.level.min(AUTO)].to_owned()
        }
    }
    pub fn player(&self) -> Color {
        if self.black {
            Color::Black
        } else {
            Color::White
        }
    }
    pub fn label(&self) -> String {
        if self.two {
            tr!("Два игрока", "Two players").into()
        } else {
            format!("{} · {}", side(self.player()), self.level_name())
        }
    }
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Library {
    pub current: Record,
    pub past: Vec<Record>,
    pub palette: usize,
    pub hide_eval: bool,
    pub motion_off: bool,
    pub hide_dots: bool,
    pub solved: Vec<usize>,
    pub random_side: bool,
    pub english: bool,
    pub engine: crate::engine::Settings,
    pub disable_updates: bool,
}
impl Library {
    pub fn path() -> PathBuf {
        #[cfg(windows)]
        let data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        #[cfg(target_os = "macos")]
        let data = std::env::home_dir().map(|p| p.join("Library/Application Support"));
        #[cfg(not(any(windows, target_os = "macos")))]
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|p| p.join(".local/share")));
        data.unwrap_or_else(std::env::temp_dir)
            .join("GambitChess")
            .join("games.json")
    }
    pub fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        std::fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, serde_json::to_vec(self)?)?;
        std::fs::rename(temp, path)?;
        Ok(())
    }
    pub fn start(&mut self, mut game: Record, random: bool) {
        self.random_side = random;
        if random {
            game.black = fastrand::bool();
        }
        self.replace(game);
    }
    pub fn replace(&mut self, new: Record) {
        let old = std::mem::replace(&mut self.current, new);
        if !old.moves.is_empty() || old.resigned {
            self.past.insert(0, old)
        }
    }
}

#[derive(Clone)]
pub struct Frame {
    pub pos: Chess,
    pub played: Option<Move>,
    pub san: String,
    pub lines: Vec<Line>,
    pub ending: Option<String>,
}
impl Frame {
    pub fn close_alternative(&self) -> Option<&Line> {
        let best = self.lines.first()?;
        if best.score.abs() >= 19000 {
            return None;
        }
        self.lines
            .iter()
            .skip(1)
            .find(|line| line.depth == best.depth && close_scores(best.score, line.score))
    }

    // Compare candidates from the same search. A fresh search after the move
    // can shift the whole evaluation, especially after a longer hint search.
    pub fn scored_line(&self, next: &Frame) -> Option<&Line> {
        if next.ending.is_some() || next.evaluation()?.abs() > 29000 {
            return None;
        }
        let best = self.lines.first()?;
        self.lines
            .iter()
            .find(|line| line.depth == best.depth && line.first(&self.pos) == next.played)
    }

    pub fn played_score(&self, next: &Frame) -> Option<i32> {
        self.scored_line(next)
            .map(|l| l.score)
            .or_else(|| next.evaluation().map(|score| -score))
    }

    pub fn reply_line<'a>(&'a self, next: &'a Frame) -> &'a [String] {
        if next.ending.is_some() {
            &[]
        } else if let Some(scored) = self.scored_line(next).filter(|l| l.moves.len() > 1) {
            &scored.moves[1..]
        } else {
            next.lines.first().map_or(&[], |l| l.moves.as_slice())
        }
    }

    pub fn reply_move(&self, next: &Frame) -> Option<Move> {
        legal(&next.pos, self.reply_line(next).first()?)
    }

    pub fn move_note(&self, m: Move) -> String {
        if self.lines.first().and_then(|l| l.first(&self.pos)) == Some(m) {
            self.hint_text(false)
        } else {
            explain(&self.pos, m, false)
        }
    }

    pub fn hint_text(&self, partial: bool) -> String {
        let line = &self.lines[0];
        let pos = &self.pos;
        let m = line.first(pos).unwrap();
        let mut next = pos.clone();
        next.play_unchecked(m);
        if next.is_checkmate() {
            return explain(pos, m, partial);
        }
        if line.score < -29000 {
            if partial {
                return tr!(
                    "У соперника есть форсированный мат. Найдите самое упорное сопротивление.",
                    "Your opponent has a forced mate. Look for the most resilient defense."
                )
                .into();
            }
            return tr_format!(
                "При точной игре соперник ставит мат за {}. Вариант — {}.",
                "With best play your opponent mates in {}. One line is {}.",
                mate_distance(MATE + line.score),
                line.numbered(pos, 4)
            );
        }
        if line.score > 29000 {
            let distance = mate_distance(MATE - line.score);
            if partial {
                return tr_format!(
                    "Можно поставить мат за {distance}. Проверьте все ответы соперника.",
                    "You can force mate in {distance}. Check every defense."
                );
            }
            return tr_format!(
                "Мат за {distance} при точной игре. Вариант — {}.",
                "Mate in {distance} with best play. One line is {}.",
                line.numbered(pos, 5)
            );
        }
        if pos.legal_moves().len() == 1 {
            return if partial {
                tr!(
                    "Есть только один допустимый ход. Найдите его.",
                    "Only one move is legal. Can you find it?"
                )
                .into()
            } else {
                tr_format!(
                    "Единственный допустимый ход. {}",
                    "The only legal move. {}",
                    explain(pos, m, false)
                )
            };
        }
        if !pos.is_check() {
            // Look for immediate threats even if all three engine lines defend.
            if let Ok(their_turn) = pos.clone().swap_turn()
                && let Some(threat) = mate_in_one(&their_turn)
                && mate_in_one(&next).is_none()
            {
                let target = dest(threat);
                if partial {
                    return tr_format!(
                        "Соперник грозит матом на {target}. Как сорвать эту атаку?",
                        "Your opponent threatens mate on {target}. How can you prevent it?"
                    );
                }
                let san = SanPlus::from_move(their_turn, threat);
                if let Some(from) = threat.from()
                    && shakmaty::attacks::between(from, target).contains(dest(m))
                {
                    return tr_format!(
                        "Ход на {} перекрывает линию {from}–{target} и снимает угрозу мата {san}.",
                        "Moving to {} blocks the {from}–{target} line and stops the mate threat {san}.",
                        dest(m)
                    );
                }
                return tr_format!(
                    "Соперник грозил матом — {san}. Этот ход исключает мат в один ход.",
                    "Your opponent threatened {san}. This move rules out mate in one."
                );
            }
            if let Some(text) = follow_up(&next, line, partial) {
                return text;
            }
        }
        explain(pos, m, partial)
    }
    pub fn new(pos: Chess) -> Self {
        Self {
            pos,
            played: None,
            san: String::new(),
            lines: vec![],
            ending: None,
        }
    }
    pub fn evaluation(&self) -> Option<i32> {
        if self.pos.is_checkmate() {
            Some(-MATE)
        } else if self.ending.is_some() {
            Some(0)
        } else {
            self.lines.first().map(|l| l.score)
        }
    }
    pub fn white_score(&self) -> Option<i32> {
        self.evaluation()
            .map(|v| if self.pos.turn().is_white() { v } else { -v })
    }
}
pub struct Game {
    pub frames: Vec<Frame>,
    pub settings: Record,
}
impl Game {
    pub fn load(mut record: Record) -> Self {
        record.level = record.level.min(ELO);
        record.elo = record.rating();
        record.initial_level = record.initial_level.min(3);
        record.measured_from = record.measured_from.min(record.moves.len());
        let moves = std::mem::take(&mut record.moves);
        let lines = std::mem::take(&mut record.lines);
        let mut game = Self {
            frames: vec![Frame::new(Chess::default())],
            settings: record,
        };
        for token in moves {
            if game.last().ending.is_some() {
                break;
            }
            let Some(m) = legal(&game.last().pos, &token) else {
                break;
            };
            game.push(m);
        }
        for (frame, lines) in game.frames.iter_mut().zip(lines) {
            frame.lines = lines
                .into_iter()
                .filter(|l| l.first(&frame.pos).is_some())
                .collect()
        }
        game
    }
    pub fn record(&self) -> Record {
        Record {
            moves: self.moves().collect(),
            lines: self.frames.iter().map(|f| f.lines.clone()).collect(),
            ..self.settings.clone()
        }
    }
    pub fn moves(&self) -> impl Iterator<Item = String> + '_ {
        self.frames
            .iter()
            .filter_map(|f| f.played.map(|m| UciMove::from_standard(m).to_string()))
    }
    pub fn last(&self) -> &Frame {
        self.frames.last().unwrap()
    }
    pub fn len(&self) -> usize {
        self.frames.len() - 1
    }
    pub fn bot(&self) -> bool {
        !self.settings.two && self.last().pos.turn() != self.settings.player()
    }
    pub fn undo_at(&self) -> Option<usize> {
        (1..=self.len())
            .rev()
            .find(|&i| self.settings.two || self.frames[i - 1].pos.turn() == self.settings.player())
            .map(|i| i - 1)
    }
    pub fn result(&self) -> Option<String> {
        if self.settings.agreed_draw {
            Some(tr!("Ничья по соглашению", "Draw by agreement").into())
        } else if self.settings.resigned {
            Some(tr_format!(
                "{} выиграли. Сдача партии",
                "{} wins by resignation",
                side(!self.last().pos.turn())
            ))
        } else {
            self.last().ending.clone()
        }
    }
    pub fn push(&mut self, m: Move) {
        let mut pos = self.last().pos.clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut pos, m).to_string();
        let ending = if pos.is_checkmate() {
            Some(tr_format!(
                "Мат. {} выиграли",
                "Checkmate. {} wins",
                side(!pos.turn())
            ))
        } else if pos.is_stalemate() {
            Some(tr!("Ничья — пат", "Draw by stalemate").into())
        } else if pos.is_insufficient_material() {
            Some(
                tr!(
                    "Ничья — недостаточно материала",
                    "Draw by insufficient material"
                )
                .into(),
            )
        } else if pos.halfmoves() >= 100 {
            Some(tr!("Ничья — правило 50 ходов", "Draw by the 50-move rule").into())
        } else if self
            .frames
            .iter()
            .rev()
            .take(pos.halfmoves() as usize)
            .filter(|f| f.pos == pos)
            .count()
            >= 2
        {
            Some(tr!("Ничья — повторение позиции", "Draw by repetition").into())
        } else {
            None
        };
        self.frames.push(Frame {
            pos,
            played: Some(m),
            san,
            ending,
            lines: vec![],
        });
    }
    pub fn grade(&self, i: usize) -> Option<usize> {
        if i == 0 {
            return None;
        }
        let (a, b) = (&self.frames[i - 1], &self.frames[i]);
        let best = a.lines.first()?;
        let after = a.played_score(b)?;
        if best.first(&a.pos) == b.played || b.pos.is_checkmate() {
            return Some(0);
        }
        let before = best.score;
        if close_scores(before, after)
            && a.lines
                .iter()
                .any(|l| l.depth == best.depth && l.first(&a.pos) == b.played)
        {
            return Some(0);
        }
        if after < -29000 && before >= -29000 {
            return Some(5);
        }
        if before > 29000 && after <= 29000 {
            return Some(if after < 200 { 5 } else { 3 });
        }
        let win = |n: i32| (n as f32 / 600.).tanh();
        let penalty = ((before - after) as f32).min(1100. * (win(before) - win(after)));
        Some(match penalty as i32 {
            ..25 => 1,
            25..65 => 2,
            65..140 => 3,
            140..275 => 4,
            _ => 5,
        })
    }
    pub fn pause_for_coach(&self) -> bool {
        self.settings.coached() && self.grade(self.len()).is_some_and(|g| g >= 3)
    }
    pub fn choose(&self) -> Option<Move> {
        let f = self.last();
        let best = f.lines.first()?;
        let level = self.strength();
        if level == 3 || (best.score == MATE - 1 && level > 0) {
            return best.first(&f.pos);
        }
        let (chance, margin) = if self.settings.level == ELO {
            // Local training presets below Stockfish's native minimum.
            let fraction = (self.settings.rating().saturating_sub(400) as f32 / 920.).min(1.);
            (0.72 - 0.60 * fraction, (650. - 550. * fraction) as i32)
        } else {
            match level {
                0 => (0.50, 450),
                1 => (0., 160),
                _ => (0., 50),
            }
        };
        if fastrand::f32() < chance {
            let options = f.pos.legal_moves();
            let captures = options
                .iter()
                .copied()
                .filter(|m| m.capture().is_some_and(|r| value(r) >= value(m.role())))
                .collect::<Vec<_>>();
            if !captures.is_empty() && fastrand::bool() {
                return Some(captures[fastrand::usize(..captures.len())]);
            }
            return Some(options[fastrand::usize(..options.len())]);
        }
        let choices = f
            .lines
            .iter()
            .filter(|l| best.score - l.score <= margin)
            .collect::<Vec<_>>();
        choices[fastrand::usize(..choices.len())].first(&f.pos)
    }
    pub fn pgn(&self) -> String {
        let result = if self.last().pos.is_checkmate() || self.settings.resigned {
            if self.last().pos.turn().is_white() {
                "0-1"
            } else {
                "1-0"
            }
        } else if self.result().is_some() {
            "1/2-1/2"
        } else {
            "*"
        };
        let mut s = format!("[Event \"Gambit\"]\n[Result \"{result}\"]\n\n");
        for (i, f) in self.frames.iter().skip(1).enumerate() {
            if i % 2 == 0 {
                s.push_str(&format!("{}. ", i / 2 + 1))
            }
            s.push_str(&f.san);
            s.push(' ');
        }
        s + result
    }
}

fn attacked(pos: &Chess, square: Square, by: Color) -> bool {
    pos.board()
        .attacks_to(square, by, pos.board().occupied())
        .any()
}

fn mate_distance(n: i32) -> String {
    if crate::locale::english() {
        return n.to_string();
    }
    let word = match (n % 100, n % 10) {
        (11..=14, _) => "ходов",
        (_, 1) => "ход",
        (_, 2..=4) => "хода",
        _ => "ходов",
    };
    format!("{n} {word}")
}

pub fn mate_in_one(pos: &Chess) -> Option<Move> {
    pos.legal_moves().into_iter().find(|&m| {
        let mut next = pos.clone();
        next.play_unchecked(m);
        next.is_checkmate()
    })
}

// Describe a tactic in the actual continuation, including the opponent's reply.
fn follow_up(next: &Chess, line: &Line, partial: bool) -> Option<String> {
    let reply = legal(next, line.moves.get(1)?)?;
    let mut after = next.clone();
    let san = SanPlus::from_move_and_play_unchecked(&mut after, reply);
    let plan = legal(&after, line.moves.get(2)?)?;
    let mut end = after.clone();
    let continuation = SanPlus::from_move_and_play_unchecked(&mut end, plan);
    let to = dest(plan);
    let targets = targets(&end, to);
    if targets.len() >= 2 && !plan.is_castle() && !end.is_checkmate() {
        return Some(if partial {
            tr!(
                "Посчитайте на ход дальше. После ответа соперника ищите двойное нападение.",
                "Look one move ahead. Can you set up a double attack after the reply?"
            )
            .into()
        } else {
            tr_format!(
                "На {san} есть {continuation}. С {to} вы атакуете {} на {} и {} на {}.",
                "Meet {san} with {continuation}. From {to} you attack {} on {} and {} on {}.",
                object(end.board().role_at(targets[0])?),
                targets[0],
                object(end.board().role_at(targets[1])?),
                targets[1]
            )
        });
    }
    if reply.is_capture() && plan.is_capture() && dest(reply) == to {
        return Some(if partial {
            tr_format!(
                "Просчитайте размен на {to}. Чем вы сможете взять в ответ?",
                "Calculate the exchange on {to}. What can you recapture with?"
            )
        } else {
            tr_format!(
                "Если соперник сыграет {san}, ответьте {continuation} и заберите {} на {to}.",
                "If your opponent plays {san}, reply with {continuation} to take {} on {to}.",
                object(plan.capture()?)
            )
        });
    }
    None
}

pub(crate) fn targets(next: &Chess, to: Square) -> Vec<Square> {
    let board = next.board();
    let them = next.turn();
    let attacker = value(board.role_at(to).unwrap());
    (board.attacks_from(to) & board.by_color(them))
        .into_iter()
        .filter(|&sq| value(board.role_at(sq).unwrap()) > attacker || !attacked(next, sq, them))
        .collect()
}

pub fn explain(pos: &Chess, m: Move, hint: bool) -> String {
    let mut next = pos.clone();
    next.play_unchecked(m);
    let from = m.from().unwrap();
    let to = dest(m);
    let us = pos.turn();
    let name = if crate::locale::english() {
        piece(m.role()).to_ascii_lowercase()
    } else {
        piece(m.role()).to_owned()
    };
    let board = next.board();
    let reach = board.attacks_from(to);
    let targets = targets(&next, to);
    let center = [Square::D4, Square::D5, Square::E4, Square::E5]
        .into_iter()
        .filter(|s| reach.contains(*s))
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(tr!(" и ", " and "));
    let answer = |idea: &str, why: String| if hint { idea.to_string() } else { why };
    if next.is_checkmate() {
        return answer(
            tr!(
                "Есть мат в один ход. Какие поля рядом с королём уже перекрыты?",
                "There is a mate in one. Which squares around the king are already covered?"
            ),
            tr_format!(
                "Мат! После хода на {to} король не может отойти, закрыться или взять атакующую фигуру.",
                "Checkmate! After the move to {to}, the king cannot escape, block or capture the attacker."
            ),
        );
    }
    if m.is_castle() {
        return answer(
            tr!("Как укрыть короля и одновременно включить в игру ладью?", "How can you shelter the king and activate a rook at the same time?"),
            tr!("Рокировка уводит короля из центра и приближает ладью к центральным линиям.", "Castling takes the king away from the center and brings a rook closer to the central files.").into(),
        );
    }
    if let Some(r) = m.promotion() {
        return answer(
            tr!(
                "Проведите пешку на последнюю горизонталь. Какую фигуру выбрать?",
                "Push your pawn to the last rank. What should it become?"
            ),
            tr_format!(
                "Превращение на {to} даёт вам новую фигуру — {}.",
                "Promotion on {to} gives you a new piece — {}.",
                piece(r).to_lowercase()
            ),
        );
    }
    if pos.is_check() {
        if let Some(checker) = pos.checkers().first() {
            if m.is_capture() && !next.board().by_color(!us).contains(checker) {
                return answer(
                    tr!(
                        "Можно ли взять фигуру, которая даёт шах?",
                        "Can you capture the checking piece?"
                    ),
                    tr_format!(
                        "{name} с {from} берёт {} и снимает шах.",
                        "The {name} from {from} captures {} to get out of check.",
                        object(m.capture().unwrap())
                    ),
                );
            }
            if m.role() != Role::King {
                return answer(
                    &tr_format!(
                        "Шах с {checker}. Чем можно закрыть линию атаки?",
                        "Check from {checker}. How can you block the attack?"
                    ),
                    tr_format!(
                        "{name} на {to} перекрывает линию шаха с {checker}.",
                        "The {name} on {to} blocks the check from {checker}."
                    ),
                );
            }
        }
        return answer(
            tr!(
                "Куда король может уйти из-под шаха?",
                "Where can the king escape the check?"
            ),
            tr_format!(
                "Король уходит из-под шаха на {to}.",
                "The king escapes check on {to}."
            ),
        );
    }
    if targets.len() >= 2 {
        let describe = |sq| {
            tr_format!(
                "{} на {sq}",
                "{} on {sq}",
                object(board.role_at(sq).unwrap())
            )
        };
        return answer(
            tr!(
                "Найдите двойное нападение. Какая фигура может атаковать сразу две цели?",
                "Look for a double attack. Which piece can attack two targets at once?"
            ),
            tr_format!(
                "Вилка! {name} на {to} атакует {} и {}.",
                "Fork! The {name} on {to} attacks {} and {}.",
                describe(targets[0]),
                describe(targets[1])
            ),
        );
    }
    if let Some(r) = m.capture() {
        let detail = if next.is_check() {
            tr!("К тому же это шах.", "It also gives check.")
        } else if !attacked(&next, to, !us) {
            tr!(
                "Соперник не может сразу взять в ответ.",
                "Your opponent cannot recapture immediately."
            )
        } else if value(r) > value(m.role()) {
            tr!(
                "Вы берёте более ценную фигуру.",
                "You capture a more valuable piece."
            )
        } else {
            tr!(
                "Посчитайте материал после ответного взятия.",
                "Count the material after the recapture."
            )
        };
        return answer(
            &tr_format!(
                "Проверьте взятия. Чем можно забрать {}?",
                "Look at captures. How can you take {}?",
                object(r)
            ),
            tr_format!(
                "{name} забирает {}{}. {detail}",
                "The {name} takes {}{}. {detail}",
                object(r),
                if m.is_en_passant() {
                    tr!(" на проходе", " en passant")
                } else {
                    ""
                }
            ),
        );
    }
    if next.is_check() {
        return answer(
            tr!(
                "Рассмотрите все шахи. Какой из них ограничит возможности соперника?",
                "Consider all checks. Which one limits your opponent’s options?"
            ),
            tr_format!(
                "Шах вынуждает соперника защищать короля. Число возможных ответов — {}.",
                "Check forces your opponent to defend the king. Legal replies — {}.",
                next.legal_moves().len()
            ),
        );
    }
    if attacked(pos, from, !us) && !attacked(&next, to, !us) {
        return answer(
            &tr_format!(
                "{name} на {from} под ударом. Найдите безопасное поле.",
                "The {name} on {from} is under attack. Find a safe square."
            ),
            tr_format!(
                "{name} уходит из-под удара. Соперник не контролирует поле {to}.",
                "The {name} escapes the attack. Your opponent does not control {to}."
            ),
        );
    }
    if let Some(&sq) = targets.first() {
        let target = object(board.role_at(sq).unwrap());
        return answer(
            &tr_format!(
                "Как создать угрозу, напав на {target} на {sq}?",
                "How can you threaten {target} on {sq}?"
            ),
            tr_format!(
                "{name} на {to} нападает на {target} на {sq}. Посмотрите, куда эта фигура может отойти.",
                "The {name} on {to} attacks {target} on {sq}. Where can that piece move?"
            ),
        );
    }
    if m.role() == Role::Pawn && [Square::D4, Square::D5, Square::E4, Square::E5].contains(&to) {
        let targets = reach
            .into_iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(tr!(" и ", " and "));
        return answer(
            tr!(
                "Попробуйте занять центр одной из пешек на линиях d или e.",
                "Try taking the center with your d- or e-pawn."
            ),
            tr_format!(
                "Пешка на {to} занимает центр и контролирует {targets}. Это мешает сопернику разместить там фигуру.",
                "The pawn on {to} occupies the center and controls {targets}, making it harder for enemy pieces to use those squares."
            ),
        );
    }
    if matches!(m.role(), Role::Knight | Role::Bishop)
        && from.rank() == us.backrank()
        && pos.fullmoves().get() < 14
    {
        let effect = if center.is_empty() {
            tr_format!("освобождает поле {from}", "frees {from}")
        } else {
            tr_format!("контролирует {center}", "controls {center}")
        };
        return answer(
            &tr_format!(
                "Выведите в игру {} с {from}. Найдите для него активное поле.",
                "Develop {} from {from}. Look for an active square.",
                object(m.role())
            ),
            tr_format!(
                "{name} выходит с начальной горизонтали и {effect}.",
                "The {name} leaves the back rank and {effect}."
            ),
        );
    }
    for sq in reach & board.by_color(us) {
        if attacked(&next, sq, !us) && board.role_at(sq) != Some(Role::King) {
            return answer(
                &tr_format!(
                    "Фигура на {sq} под ударом. Как добавить защитника?",
                    "The piece on {sq} is under attack. How can you add a defender?"
                ),
                tr_format!(
                    "{name} с {to} защищает {} на {sq}.",
                    "From {to}, the {name} protects {} on {sq}.",
                    object(board.role_at(sq).unwrap())
                ),
            );
        }
    }
    if !center.is_empty() {
        return answer(
            tr!(
                "Как усилить контроль над центральными полями?",
                "How can you improve control of the central squares?"
            ),
            tr_format!(
                "{name} с {to} контролирует {center}. Это ограничивает возможности соперника в центре.",
                "From {to}, the {name} controls {center}. This limits your opponent’s options in the center."
            ),
        );
    }
    let advice = if attacked(&next, to, !us) {
        tr!(
            "Поле под ударом. Рассчитайте продолжение после взятия.",
            "This square is under attack. Calculate what happens after a capture."
        )
    } else {
        tr!(
            "Соперник не атакует это поле. Проверьте его шахи и взятия.",
            "Your opponent does not attack this square. Check for possible checks and captures."
        )
    };
    answer(
        &tr_format!(
            "Обратите внимание на {} на {from}. Сравните возможные ходы этой фигуры.",
            "Look at {} on {from}. Compare its possible moves.",
            object(m.role())
        ),
        tr_format!(
            "{name} переходит на {to}. {advice}",
            "The {name} moves to {to}. {advice}"
        ),
    )
}
pub fn close_scores(a: i32, b: i32) -> bool {
    a == b || (a.abs() < 19000 && b.abs() < 19000 && (a - b).abs() <= 10)
}

pub fn reply_feedback(before: &Frame, actual: &Frame) -> String {
    let reply = actual.played.unwrap();
    let played = &actual.san;
    if let Some(result) = &actual.ending {
        return tr_format!(
            "Ответ компьютера — {played}. {result}",
            "Computer reply — {played}. {result}"
        );
    }
    let lead = if let Some(line) = before
        .lines
        .first()
        .filter(|l| l.first(&before.pos) != Some(reply))
    {
        tr_format!(
            "Компьютер сыграл {played}. Первый вариант анализа — {}.",
            "The computer played {played}. The top line was {}.",
            line.san(&before.pos, 1)
        )
    } else {
        tr_format!(
            "Компьютер ответил {played}.",
            "The computer replied with {played}."
        )
    };
    if actual.pos.is_check() {
        return tr_format!(
            "{lead} Ваш король под шахом.",
            "{lead} Your king is in check."
        );
    }
    let to = dest(reply);
    if !reply.is_castle()
        && let Some(target) = targets(&actual.pos, to)
            .into_iter()
            .max_by_key(|sq| value(actual.pos.board().role_at(*sq).unwrap()))
    {
        return tr_format!(
            "{lead} С {to} соперник атакует {} на {target}.",
            "{lead} From {to}, your opponent attacks {} on {target}.",
            object(actual.pos.board().role_at(target).unwrap())
        );
    }
    if let Some(victim) = reply.capture() {
        return tr_format!(
            "{lead} Соперник забрал {}. Проверьте ответные взятия.",
            "{lead} Your opponent took {}. Check for recaptures.",
            object(victim)
        );
    }
    lead
}

pub fn feedback(a: &Frame, b: &Frame, grade: usize) -> String {
    let played = b.played.unwrap();
    if grade < 3 {
        if let Some(draw) = &b.ending
            && !b.pos.is_checkmate()
        {
            return draw.clone();
        }
        return a.move_note(played);
    }
    let Some(m) = a.reply_move(b) else {
        if b.ending.is_none() {
            return tr!(
                "Продолжение недоступно. Сравните ход с первым вариантом тренера.",
                "No continuation is available. Compare the move with the coach’s top choice."
            )
            .into();
        }
        return tr!(
            "Этот ход приводит к ничьей. Сравните его с лучшим вариантом.",
            "This move leads to a draw. Compare it with the best line."
        )
        .into();
    };
    let san = SanPlus::from_move(b.pos.clone(), m);
    if b.evaluation().is_some_and(|s| s > 29000) && a.lines[0].score >= -29000 {
        return tr_format!(
            "Теперь соперник может поставить мат. Первый ход — {san}. Проверьте, как перекрыть угрозу заранее.",
            "Your opponent can now force mate, starting with {san}. How could you have prevented this threat?"
        );
    }
    if a.lines[0].score > 29000 {
        return tr!("Упущен форсированный мат. Сравните свой ход с лучшим и проверьте все ответы на шах.", "You missed a forced mate. Compare your move with the best one and check every reply to check.").into();
    }
    if let Some(r) = m.capture()
        && !m.is_en_passant()
    {
        let victim = object(r);
        let sq = dest(m);
        if !attacked(&b.pos, sq, a.pos.turn()) {
            return tr_format!(
                "После {san} соперник заберёт {victim} на {sq}. Эту фигуру никто не защищает.",
                "After {san}, your opponent takes {victim} on {sq}. No piece defends it."
            );
        }
        if value(r) > value(m.role()) {
            return tr_format!(
                "{san} выигрывает материал при размене. За {victim} на {sq} соперник отдаёт менее ценную фигуру.",
                "{san} wins material. Your opponent trades a less valuable piece for {victim} on {sq}."
            );
        }
    }
    if let Some(r) = m.capture() {
        return tr_format!(
            "После {san} соперник забирает {}. Перед ходом проверьте ответные взятия.",
            "After {san}, your opponent takes {}. Check for recaptures before moving.",
            object(r)
        );
    }
    if a.pos == Chess::default() {
        let why = match UciMove::from_standard(played).to_string().as_str() {
            "f2f3" => tr!(
                "Пешка на f3 закрывает выход коню и открывает диагональ e1–h4 к королю.",
                "The pawn on f3 blocks the knight and opens the e1–h4 diagonal towards your king."
            ),
            "g2g4" => tr!(
                "Пешка далеко от центра, а на королевском фланге стало меньше защиты.",
                "The pawn is far from the center and your kingside has less protection."
            ),
            "a2a3" | "a2a4" | "h2h3" | "h2h4" => {
                tr!(
                    "Крайняя пешка не борется за центр. Соперник может занять его первым.",
                    "A rook pawn does little to control the center. Your opponent can take it first."
                )
            }
            "g1h3" | "b1a3" => {
                tr!(
                    "На краю доски конь контролирует меньше полей, чем на c3 или f3.",
                    "On the edge, your knight controls fewer squares than on c3 or f3."
                )
            }
            _ => "",
        };
        if !why.is_empty() {
            return tr_format!(
                "{why} Сильный ответ — {san}.",
                "{why} A strong reply is {san}."
            );
        }
    }
    if let Some(best) = a.lines[0].first(&a.pos)
        && let Some(r) = best.capture()
        && !best.is_en_passant()
        && !attacked(&a.pos, dest(best), b.pos.turn())
    {
        return tr_format!(
            "Можно было взять незащищённую фигуру — {} на {}. Теперь у соперника есть {san}.",
            "You could have taken an undefended piece — {} on {}. Now your opponent has {san}.",
            object(r),
            dest(best)
        );
    }
    tr_format!(
        "Сильный ответ — {san}. {}",
        "A strong reply is {san}. {}",
        explain(&b.pos, m, false)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(token: &str, score: i32) -> Line {
        Line {
            score,
            depth: 18,
            moves: vec![token.to_owned()],
        }
    }
    #[test]
    fn played_reply_is_distinct_from_the_engine_line() {
        let mut game = Game::load(Record::default());
        game.frames[0].lines.push(line("e2e4", 25));
        game.push(legal(&game.last().pos, "e2e4").unwrap());
        game.frames[1].lines.push(line("c7c5", -20));
        game.push(legal(&game.last().pos, "e7e5").unwrap());
        let [_, b, c] = &game.frames[..] else {
            unreachable!()
        };
        let text = reply_feedback(b, c);
        assert!(text.contains("e5") && text.contains("c5"));
    }
    #[test]
    fn quiet_game_keeps_settings_and_does_not_pause_after_blunder() {
        let mut r = serde_json::to_value(Record::default()).unwrap();
        assert!(Record::default().coached());
        r["coach_off"] = true.into();
        let mut g = Game::load(serde_json::from_value(r).unwrap());
        g.frames[0].lines.push(line("e2e4", 15));
        g.push(legal(&g.last().pos, "f2f3").unwrap());
        g.frames[1].lines.push(line("e7e5", 320));
        let mut restored = Game::load(g.record());
        assert!(restored.bot());
        assert_eq!(restored.grade(1), Some(5));
        assert!(!restored.pause_for_coach());
        assert!(!restored.settings.coached());
        restored.settings.two = true;
        assert!(restored.settings.coached());
    }
    #[test]
    fn grades_use_same_search_for_close_alternatives() {
        let mut g = Game::load(Record::default());
        g.frames[0].lines = vec![line("e2e4", 35), line("d2d4", 32)];
        g.push(legal(&g.last().pos, "d2d4").unwrap());
        g.frames[1].lines.push(line("d7d5", 68));
        assert_eq!(g.grade(1), Some(0));
        g.frames[0].lines[1].score = 4;
        assert_eq!(g.grade(1), Some(2));
        g.frames[1].lines[0].score = MATE - 2;
        assert_eq!(g.grade(1), Some(5));
    }
    #[test]
    fn casual_and_advanced_stay_within_evaluated_choices() {
        let mut g = Game::load(Record::default());
        g.frames[0].lines = vec![line("e2e4", 35), line("d2d4", 33), line("f2f3", -300)];
        for level in [1, 2] {
            g.settings.level = level;
            for _ in 0..250 {
                let m = g.choose().unwrap();
                assert!(matches!(dest(m), Square::E4 | Square::D4));
            }
        }
    }
    fn example(moves: &str, pv: &str, score: i32) -> Frame {
        let mut game = Game::load(Record {
            moves: moves.split_whitespace().map(str::to_string).collect(),
            ..Default::default()
        });
        let mut frame = game.frames.pop().unwrap();
        frame.lines.push(Line {
            depth: 20,
            score,
            moves: pv.split_whitespace().map(str::to_string).collect(),
        });
        frame
    }
    #[test]
    fn hint_explains_the_tactic_after_a_recapture() {
        let f = example(
            "e2e4 e7e5 g1f3 g8f6 b1c3 b8c6 f1b5 a7a6 b5c6 d7c6 f3e5",
            "f6e4 c3e4 d8d4 e1g1 d4e5",
            -31,
        );
        let idea = f.hint_text(true);
        assert!(!idea.contains("Nxe4"));
        assert!(idea.contains("двойн"));
        let detail = f.hint_text(false);
        assert!(detail.contains("Nxe4") && detail.contains("Qd4"));
        assert!(detail.contains("e4") && detail.contains("e5"));
        let mut played = Frame::new(f.pos.clone());
        played.played = legal(&f.pos, "f6e4");
        played.pos.play_unchecked(played.played.unwrap());
        assert!(feedback(&f, &played, 0).contains("Qd4"));
        assert_eq!(
            f.lines[0].numbered(&f.pos, 5),
            "6…Nxe4 7.Nxe4 Qd4 8.O-O Qxe5"
        );
    }
    #[test]
    fn hint_warns_about_a_real_mating_reply_without_giving_away_the_defense() {
        let f = example("e2e4 e7e5 f1c4 b8c6 d1h5", "g7g6 h5f3 g8f6", 12);
        let idea = f.hint_text(true);
        assert!(idea.contains("f7") && !idea.contains("g6"));
        assert!(f.hint_text(false).contains("Qxf7#"));
        assert!(f.hint_text(false).contains("h5"));
        let f = example("e2e4 e7e5 b1c3 b8c6 d1h5", "g7g6 h5f3 g8f6", 12);
        assert!(!f.hint_text(false).contains("Qxf7#"));
    }
    #[test]
    fn checkmate_in_a_tablebase_is_explained_as_mate() {
        let pos = fen(puzzles()[1].1);
        let tb = crate::endgame::probe(&pos).unwrap();
        assert!(tb.advice(&pos, true).contains("Мат!"));
    }
    #[test]
    fn losing_mate_is_not_presented_as_a_rescue() {
        let f = example("f2f3 e7e5 g2g4", "d8h4", MATE - 1);
        assert!(f.hint_text(false).contains("Мат!"));
        let f = example("f2f3 e7e5", "g2g4 d8h4", -MATE + 1);
        assert!(f.hint_text(false).contains("соперник"));
        assert!(f.hint_text(false).contains("Qh4#"));
    }
    #[test]
    fn hint_names_the_legal_response_to_check() {
        let f = example("e2e4 d7d5 f1b5", "c7c6 b5e2", 0);
        assert!(f.hint_text(true).contains("закры"));
        assert!(f.hint_text(false).contains("b5"));
    }
    #[test]
    fn special_moves_and_castle_target() {
        let c = fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let castle = legal(&c, "e1g1").unwrap();
        assert_eq!(dest(castle), Square::G1);
        assert!(explain(&c, castle, false).contains("Рокировка"));
        let ep = fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2");
        assert!(legal(&ep, "e5d6").unwrap().is_en_passant());
        let p = fen(puzzles()[8].1);
        assert_eq!(
            p.legal_moves().iter().filter(|m| m.is_promotion()).count(),
            4
        );
    }
    #[test]
    fn old_settings_and_elo_roundtrip() {
        let mut data: Library = serde_json::from_str("{}").unwrap();
        assert_eq!(data.current.rating(), 1500);
        assert!(!data.disable_updates);
        data.current.level = ELO;
        data.current.elo = 800;
        data.engine.depth = 12;
        data.disable_updates = true;
        let saved: Library = serde_json::from_slice(&serde_json::to_vec(&data).unwrap()).unwrap();
        assert_eq!(saved.engine.depth, 12);
        assert!(saved.disable_updates);
        assert_eq!(Game::load(saved.current).settings.rating(), 800);
    }
    #[test]
    fn puzzles_have_mates() {
        for (name, s) in puzzles() {
            let p = fen(s);
            assert!(
                p.legal_moves()
                    .iter()
                    .any(|&m| p.clone().play(m).unwrap().is_checkmate()),
                "{name}"
            )
        }
    }
    #[test]
    fn repeat_and_restore() {
        let mut g = Game::load(Record::default());
        for u in ["g1f3", "g8f6", "f3g1", "f6g8"].repeat(2) {
            g.push(legal(&g.last().pos, u).unwrap())
        }
        assert!(g.result().unwrap().contains("повторение"));
        assert_eq!(Game::load(g.record()).pgn(), g.pgn());
        assert_eq!(g.undo_at(), Some(6))
    }
    #[test]
    fn blunder_and_mate() {
        let mut g = Game::load(Record::default());
        for u in ["f2f3", "e7e5", "g2g4", "d8h4"] {
            g.push(legal(&g.last().pos, u).unwrap())
        }
        for (i, u, score) in [(2, "e2e4", -75), (3, "d8h4", MATE - 1)] {
            g.frames[i].lines.push(Line {
                depth: 12,
                score,
                moves: vec![u.into()],
            })
        }
        assert_eq!(g.grade(3), Some(5));
        assert_eq!(g.grade(4), Some(0));
        assert!(g.pgn().ends_with("Qh4# 0-1"));
    }
}

pub fn input_matches(m: Move, from: Square, to: Square) -> bool {
    (m.from() == Some(from) && dest(m) == to)
        || matches!(m,Move::Castle{king,rook} if (from==king && to==rook)||(from==rook && to==king))
}

// Called only after legal move matching failed. This never grants a right to castle.
pub fn castle_obstacle(pos: &Chess, from: Square, to: Square) -> Option<String> {
    use shakmaty::{CastlingSide, File};
    let us = pos.turn();
    let home = us.backrank();
    let king = Square::from_coords(File::E, home);
    if pos.board().king_of(us) != Some(king) || from.rank() != home || to.rank() != home {
        return None;
    }
    let target = if from == king {
        to
    } else if to == king && pos.board().piece_at(from) == Some(us.rook()) {
        from
    } else {
        return None;
    };
    let short = match target.file() {
        File::G | File::H => true,
        File::C | File::A => false,
        _ => return None,
    };
    let side = CastlingSide::from_king_side(short);
    if !pos.castles().has(us, side) {
        return Some(tr!("Право на эту рокировку потеряно. Король или ладья уже ходили, либо исходная ладья взята.", "Castling rights are lost. The king or rook has moved or the original rook was captured.").into());
    }
    if pos.is_check() {
        return Some(
            tr!(
                "Король под шахом. Сначала защититесь от шаха.",
                "You are in check. Get your king out of check first."
            )
            .into(),
        );
    }
    let blocked = pos.castles().path(us, side) & pos.board().occupied();
    if blocked.any() {
        let squares = blocked
            .into_iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Some(tr_format!(
            "Путь между королём и ладьёй занят. Нужно освободить {squares}.",
            "Pieces block the path between the king and rook. Clear {squares}."
        ));
    }
    for sq in [side.rook_to(us), side.king_to(us)] {
        let attacks = pos
            .board()
            .attacks_to(sq, !us, pos.board().occupied().without(king));
        if let Some(attacker) = attacks.first() {
            return Some(tr_format!(
                "Фигура с {attacker} атакует {sq}. Королю нельзя проходить через битое поле или останавливаться на нём.",
                "The piece on {attacker} attacks {sq}. Your king cannot cross or land on an attacked square."
            ));
        }
    }
    None
}

#[cfg(test)]
mod castling_tests {
    use super::*;
    #[test]
    fn both_colors_both_wings_and_gestures() {
        for turn in ["w", "b"] {
            let pos = fen(&format!("r3k2r/8/8/8/8/8/8/R3K2R {turn} KQkq - 0 1"));
            let moves: Vec<_> = pos
                .legal_moves()
                .into_iter()
                .filter(|m| m.is_castle())
                .collect();
            assert_eq!(moves.len(), 2);
            for m in moves {
                let Move::Castle { king, rook } = m else {
                    unreachable!()
                };
                let side = shakmaty::CastlingSide::from_king_side(rook > king);
                for (from, to) in [(king, rook), (king, dest(m)), (rook, king)] {
                    assert!(input_matches(m, from, to));
                }
                let mut next = pos.clone();
                next.play_unchecked(m);
                assert_eq!(
                    next.board().piece_at(side.king_to(pos.turn())),
                    Some(pos.turn().king())
                );
                assert_eq!(
                    next.board().piece_at(side.rook_to(pos.turn())),
                    Some(pos.turn().rook())
                );
            }
        }
    }
    #[test]
    fn cannot_castle_through_check_or_after_moving() {
        for (fen_str, reason) in [
            ("4kr2/8/8/8/8/8/8/4K2R w K - 0 1", "f1"),
            ("4k1r1/8/8/8/8/8/8/4K2R w K - 0 1", "g1"),
            ("k3r3/8/8/8/8/8/8/4K2R w K - 0 1", "шахом"),
            ("4k3/8/8/8/8/8/8/4KB1R w K - 0 1", "f1"),
            ("4k3/8/8/8/8/8/8/4K2R w - - 0 1", "потеряно"),
        ] {
            let pos = fen(fen_str);
            assert!(
                !pos.legal_moves()
                    .iter()
                    .any(|&m| input_matches(m, Square::E1, Square::H1))
            );
            assert!(
                castle_obstacle(&pos, Square::E1, Square::H1)
                    .unwrap()
                    .contains(reason)
            );
        }
    }
}
