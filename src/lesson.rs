use crate::{
    engine::{legal, score},
    game::*,
};
use shakmaty::{Chess, Color, Move, Position, Role, Square, san::SanPlus, uci::UciMove};

pub struct Lesson {
    pub ply: usize,
    pub grade: usize,
    pub branches: [Vec<Frame>; 2],
    pub titles: [String; 2],
    pub notes: [String; 2],
    pub contrast: String,
    pub choice: usize,
    pub step: usize,
}

fn path(root: &Frame, first: Move, tail: &[String]) -> Vec<Frame> {
    let mut positions = vec![root.clone()];
    let mut pos = root.pos.clone();
    for token in std::iter::once(UciMove::from_standard(first).to_string())
        .chain(tail.iter().take(4).cloned())
    {
        let Some(m) = legal(&pos, &token) else { break };
        let san = SanPlus::from_move_and_play_unchecked(&mut pos, m).to_string();
        let mut frame = Frame::new(pos.clone());
        frame.san = san;
        frame.played = Some(m);
        positions.push(frame);
    }
    positions
}

fn defended(pos: &Chess, sq: Square, by: Color) -> bool {
    let b = pos.board();
    b.attacks_to(sq, by, b.occupied()).any()
}
fn controls(pos: &Chess, by: Color) -> Vec<Square> {
    [Square::D4, Square::D5, Square::E4, Square::E5]
        .into_iter()
        .filter(|&s| defended(pos, s, by) || pos.board().color_at(s) == Some(by))
        .collect()
}
fn response_delta(actual: &[Frame], better: &[Frame]) -> Option<String> {
    let reply = actual.get(2)?;
    let threat = reply.played?;
    let after = &better[1].pos;
    let san = &reply.san;
    let sq = dest(threat);
    let us = !after.turn();
    let target = threat.capture();
    let same = legal(after, &UciMove::from_standard(threat).to_string());
    if let Some(r) = target
        && !threat.is_en_passant()
    {
        if after.board().role_at(sq) != Some(r) || after.board().color_at(sq) != Some(us) {
            return Some(tr_format!(
                "В этом варианте на {sq} уже нет цели для {san}. Соперник не сможет так же забрать {}.",
                "In this line there is no target on {sq} for {san}. Your opponent can no longer take {} the same way.",
                object(r)
            ));
        }
        if same.is_none() {
            return Some(tr_format!(
                "Теперь {san} невозможно. Фигура на {sq} больше не попадает под это взятие.",
                "Now {san} is impossible. The piece on {sq} is safe from this capture."
            ));
        }
        if !defended(&actual[1].pos, sq, us) && defended(after, sq, us) {
            let mut p = after.clone();
            p.play_unchecked(same?);
            if let Some(&m) = p
                .legal_moves()
                .iter()
                .find(|m| m.is_capture() && dest(**m) == sq)
            {
                return Some(tr_format!(
                    "Вместо потери фигуры на {sq} вы получаете защиту. На {san} теперь есть {}.",
                    "You can save the piece on {sq}. Answer {san} with {}.",
                    SanPlus::from_move(p, m)
                ));
            }
        }
    }
    if reply.pos.is_check() {
        let Some(m) = same else {
            return Some(tr_format!(
                "После этого хода соперник уже не может сыграть {san}. Проверьте, как изменилась линия атаки на короля.",
                "Your opponent can no longer play {san}. See how the line of attack on the king has changed."
            ));
        };
        let mut p = after.clone();
        p.play_unchecked(m);
        if !p.is_check() {
            return Some(tr_format!(
                "Теперь ход на {sq} уже не даёт шаха. Вы сохраняете свободу выбора ответа.",
                "A move to {sq} no longer gives check. You have more freedom to respond."
            ));
        }
        if reply.pos.is_checkmate() && !p.is_checkmate() {
            let defense = p.legal_moves().first().copied()?;
            return Some(tr_format!(
                "Раньше шах на {sq} был матом. Теперь на этот же шах есть защита — {}.",
                "The check on {sq} used to be mate. Now you can defend with {}.",
                SanPlus::from_move(p, defense)
            ));
        }
    }
    None
}

fn material(line: &[Frame], end: usize) -> i32 {
    line.iter()
        .take(end + 1)
        .skip(1)
        .enumerate()
        .map(|(i, f)| {
            let m = f.played.unwrap();
            let delta = m.capture().map_or(0, value) + m.promotion().map_or(0, |r| value(r) - 1);
            if i % 2 == 0 { delta } else { -delta }
        })
        .sum()
}

fn difference(a: &[Frame], b: &[Frame], grade: usize) -> String {
    if grade == 0 {
        return difference(b, a, 2);
    }
    let root = &a[0].pos;
    let us = root.turn();
    let played = a[1].played.unwrap();
    let best = b[1].played.unwrap();
    if b[1].pos.is_checkmate() {
        return tr!("Вместо продолжения борьбы есть немедленный мат. Сначала ищите шахи и проверяйте все поля отхода короля.", "You can give mate immediately. Look for checks first and cover every escape square.").into();
    }
    if let Some(note) = response_delta(a, b) {
        return note;
    }
    if best.is_castle() {
        return tr!("В центре королю грозит вскрытие линий. Рокировка решает задачу безопасности и одновременно выводит ладью.", "Opening files in the center can expose your king. Castling shelters it and activates a rook.").into();
    }
    if let Some(r) = best.capture()
        && !best.is_en_passant()
        && !defended(root, dest(best), !us)
    {
        return tr_format!(
            "На {} можно сразу забрать {}. Проверьте, кто защищает эту фигуру, прежде чем дать сопернику время её увести.",
            "On {} you can take {} immediately. Check its defenders before giving your opponent time to move it.",
            dest(best),
            object(r)
        );
    }
    let sq = dest(played);
    if best.role() == Role::Pawn && root.fullmoves().get() <= 10 {
        let left = a[1].pos.board();
        let right = b[1].pos.board();
        for bishop in root.board().bishops() & root.board().by_color(us) {
            if bishop.rank() != us.backrank() {
                continue;
            }
            let exits = |board: &shakmaty::Board| board.attacks_from(bishop) & !board.occupied();
            if left.piece_at(bishop) != right.piece_at(bishop)
                || exits(left).any()
                || exits(right).is_empty()
            {
                continue;
            }
            let to = exits(right)
                .into_iter()
                .max_by_key(|s| (s.rank().to_u32() as i32 - bishop.rank().to_u32() as i32).abs())
                .unwrap();
            let knight = (right.knights() & right.by_color(us))
                .into_iter()
                .find(|&n| {
                    n.rank() == us.backrank()
                        && right.attacks_from(n).contains(sq)
                        && !right.occupied().contains(sq)
                });
            let extra = if let Some(n) = knight {
                tr_format!(
                    " Поле {sq} остаётся свободным для коня с {n}.",
                    " The square {sq} remains available to the knight on {n}."
                )
            } else {
                String::new()
            };
            return tr_format!(
                "После {} у слона на {bishop} нет свободного поля для выхода. Ход {} открывает диагональ {bishop}–{to}.{extra} В дебюте проверяйте, каким фигурам помогает ход пешкой.",
                "After {}, the bishop on {bishop} has no way out. Playing {} opens the {bishop}–{to} diagonal.{extra} In the opening, see which pieces each pawn move helps.",
                a[1].san,
                b[1].san
            );
        }
    }
    let depth = a.len().min(b.len()).saturating_sub(1).min(4);
    if depth >= 2 && grade >= 3 {
        let (av, bv) = (material(a, depth), material(b, depth));
        if bv > av {
            return tr_format!(
                "Сравните позиции после {} и {}. Изменение материала в пешках за эти ходы — {av:+} и {bv:+}. Это промежуточный итог. Проверьте, остались ли ответные взятия.",
                "Compare the positions after {} and {}. The material changes in pawn units are {av:+} and {bv:+}. Check for further recaptures.",
                a[depth].san,
                b[depth].san
            );
        }
    }
    let left = controls(&a[1].pos, us);
    let right = controls(&b[1].pos, us);
    let gain = right
        .iter()
        .filter(|s| !left.contains(s))
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if !gain.is_empty() {
        return tr_format!(
            "Разница в центре. После {} вы занимаете или атакуете {}, а после {} эти поля вне вашего контроля.",
            "Compare central control. After {} you occupy or attack {}, while after {} you do not control those squares.",
            b[1].san,
            gain.join(", "),
            a[1].san
        );
    }
    if matches!(best.role(), Role::Bishop | Role::Knight)
        && best.from().unwrap().rank() == us.backrank()
        && root.fullmoves().get() < 12
    {
        return tr_format!(
            "Ход {} вводит в игру ещё одну фигуру. Сравните её цели на {} с тем, что делает фигура на {sq}.",
            "Playing {} develops another piece. Compare its targets on {} with the activity of the piece on {sq}.",
            b[1].san,
            dest(best)
        );
    }
    if let Some(reply) = a.get(2) {
        let response = reply.played.unwrap();
        if let Some(answer) = b.get(2) {
            if legal(&b[1].pos, &UciMove::from_standard(response).to_string()).is_none() {
                return tr_format!(
                    "После {} ответ {} уже невозможен по правилам. Вместо него движок ожидает {}. Сравните, какие линии открылись или закрылись.",
                    "After {}, the reply {} is no longer legal. The engine expects {} instead. Which lines opened or closed?",
                    b[1].san,
                    reply.san,
                    answer.san
                );
            }
            if let Some(plan) = b.get(3) {
                return tr_format!(
                    "Сопоставьте первые три хода. На {} в варианте {} можно сыграть {}. {}",
                    "Compare the first three moves. Against {} in the line starting with {}, you can play {}. {}",
                    answer.san,
                    b[1].san,
                    plan.san,
                    explain(&answer.pos, plan.played.unwrap(), false)
                );
            }
        }
        return tr_format!(
            "После {} нужно учитывать ответ {}. Сравните доступные шахи и взятия соперника после {}.",
            "After {}, watch for {}. Compare the opponent’s checks and captures after {}.",
            a[1].san,
            reply.san,
            b[1].san
        );
    }
    tr!("Сравните два продолжения по порядку. Сначала проверьте безопасность короля, затем взятия и нападения на незащищённые фигуры.", "Follow both lines in order. Check king safety first, then captures and attacks on loose pieces.").into()
}

impl Lesson {
    pub fn new(game: &Game, i: usize) -> Option<Self> {
        let grade = game.grade(i)?;
        let root = &game.frames[i - 1];
        let played = &game.frames[i];
        let m = played.played?;
        let alt = root
            .lines
            .iter()
            .find(|l| l.first(&root.pos).is_some_and(|x| x != m))?;
        let best = alt.first(&root.pos)?;
        let mut first = path(
            root,
            m,
            played.lines.first().map_or(&[], |l| l.moves.as_slice()),
        );
        first[1] = played.clone();
        let second = path(root, best, &alt.moves[1..]);
        let after = root.played_score(played)?;
        let contrast = if grade == 0 && close_scores(after, alt.score) {
            tr!(
                "Оба хода практически равноценны. Сравните, какие ответы они оставляют сопернику.",
                "Both moves are about equally strong. Compare the replies each one allows."
            )
            .into()
        } else {
            difference(&first, &second, grade)
        };
        let titles = [
            format!("{}   {}", played.san, score(after)),
            format!("{}   {}", second[1].san, score(alt.score)),
        ];
        let notes = [feedback(root, played, grade), root.move_note(best)];
        Some(Self {
            ply: i,
            grade,
            branches: [first, second],
            titles,
            notes,
            contrast,
            choice: 0,
            step: 0,
        })
    }
    pub fn line(&self) -> &[Frame] {
        &self.branches[self.choice]
    }
    pub fn frame(&self) -> &Frame {
        &self.line()[self.step]
    }
    pub fn next_move(&self) -> Option<Move> {
        self.line().get(self.step + 1)?.played
    }
    pub fn step_note(&self) -> String {
        let i = self.step;
        if i == 0 {
            return tr!(
                "На доске позиция до хода. Выберите вариант и пройдите его по шагам.",
                "The board shows the position before the move. Choose a line and step through it."
            )
            .into();
        }
        if i == 1
            && let Some(reply) = self.line().get(2)
        {
            return tr_format!(
                "Ответ {}. {}",
                "Reply — {}. {}",
                reply.san,
                explain(&self.frame().pos, reply.played.unwrap(), false)
            );
        }
        let before = &self.line()[i - 1].pos;
        let played = self.frame().played.unwrap();
        format!(
            "{} · {}. {}",
            side(before.turn()),
            self.frame().san,
            explain(before, played, false)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Line;
    #[test]
    fn compares_development_for_black() {
        let mut g = Game::load(Record::default());
        for u in ["e2e4", "f7f6"] {
            g.push(legal(&g.last().pos, u).unwrap())
        }
        g.frames[1].lines.push(Line {
            score: 0,
            depth: 12,
            moves: vec!["e7e5".into()],
        });
        g.frames[2].lines.push(Line {
            score: 112,
            depth: 12,
            moves: vec!["d2d4".into()],
        });
        let lesson = Lesson::new(&g, 2).unwrap();
        assert!(lesson.contrast.contains("f8–a3"));
        assert!(lesson.contrast.contains("для коня с g8"));
        assert!(lesson.titles[0].contains("-1.12"));
    }
    #[test]
    fn distinguishes_mate_from_defensible_check() {
        let mut g = Game::load(Record::default());
        for u in ["f2f3", "e7e5", "g2g4"] {
            g.push(legal(&g.last().pos, u).unwrap())
        }
        let line = |score, ms: &str| Line {
            score,
            depth: 15,
            moves: ms.split_whitespace().map(str::to_string).collect(),
        };
        g.frames[2].lines.push(line(-80, "b1c3 b8c6"));
        g.frames[3].lines.push(line(29999, "d8h4"));
        let lesson = Lesson::new(&g, 3).unwrap();
        assert_eq!(lesson.grade, 5);
        assert!(lesson.contrast.contains("g3"));
        assert!(lesson.branches[0][2].pos.is_checkmate());
        assert_eq!(g.len(), 3);
        assert_eq!(lesson.branches[1][1].san, "Nc3")
    }
}
