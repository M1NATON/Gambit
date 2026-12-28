use crate::game::{Frame, dest, explain, object, piece, targets, value};
use shakmaty::{Position, Role, Square, attacks::between};

pub struct PlanStep {
    pub index: usize,
    pub label: String,
    pub reason: String,
}

pub fn steps(line: &[Frame]) -> Vec<PlanStep> {
    (1..line.len())
        .step_by(2)
        .map(|i| {
            let pos = &line[i - 1].pos;
            let number = pos.fullmoves();
            let dots = if pos.turn().is_white() { "." } else { "…" };
            let action = format!("{number}{dots}{}", line[i].san);
            let label = if i == 1 {
                action
            } else {
                tr_format!("Если {} → {action}", "If {} → {action}", line[i - 1].san)
            };
            PlanStep {
                index: i,
                label,
                reason: effect(line, i),
            }
        })
        .collect()
}

// Only describe a clearance when the same piece actually uses the vacated
// square in the continuation. A newly open diagonal alone is not a plan.
fn clearance(line: &[Frame], i: usize) -> Option<String> {
    let before = &line[i - 1].pos;
    let vacated = line[i].played?.from()?;
    for j in (i + 2..line.len()).step_by(2) {
        let later = line[j].played?;
        let from = later.from()?;
        let to = dest(later);
        if line[i..j]
            .iter()
            .any(|f| f.pos.board().piece_at(from) != before.board().piece_at(from))
        {
            continue;
        }
        if later.is_castle() && between(from, later.to()).contains(vacated) {
            return Some(tr_format!(
                "Освобождает {vacated} для рокировки {}.",
                "Clears {vacated} for castling ({}).",
                line[j].san
            ));
        }
        if matches!(later.role(), Role::Bishop | Role::Rook | Role::Queen)
            && between(from, to).contains(vacated)
        {
            return Some(tr_format!(
                "Освобождает {vacated}. Через это поле {} с {from} позже выходит на {to}.",
                "Clears {vacated} so the {} can later move from {from} to {to}.",
                piece(later.role()).to_lowercase()
            ));
        }
    }
    None
}

pub fn effect(line: &[Frame], i: usize) -> String {
    let before = &line[i - 1].pos;
    let after = &line[i].pos;
    let m = line[i].played.unwrap();
    let to = dest(m);
    let from = m.from().unwrap();
    if after.is_checkmate() || m.is_castle() || m.is_promotion() || before.is_check() {
        return explain(before, m, false);
    }
    if after.is_stalemate() || after.is_insufficient_material() || after.halfmoves() >= 100 {
        return tr!("Позиция становится ничейной.", "The position is now drawn.").into();
    }
    let board = after.board();
    let threats = targets(after, to);
    if threats.len() >= 2 {
        return explain(before, m, false);
    }
    if let Some(victim) = m.capture() {
        if let Some(answer) = line.get(i + 1)
            && let Some(reply) = answer.played
            && reply.is_capture()
            && dest(reply) == to
            && !reply.is_en_passant()
            && let Some(follow) = line.get(i + 2)
        {
            let continuation = follow.played.unwrap();
            let fork = targets(&follow.pos, dest(continuation));
            if fork.len() >= 2 {
                return tr_format!(
                    "Берёт {} на {to}. Если соперник ответит {}, ход {} создаст вилку на {} и {}.",
                    "Takes {} on {to}. If the opponent recaptures with {}, {} forks {} and {}.",
                    object(victim),
                    answer.san,
                    follow.san,
                    fork[0],
                    fork[1]
                );
            }
            return tr_format!(
                "Забирает {} на {to}. На ответное взятие {} есть {}.",
                "Takes {} on {to}. Meet the recapture {} with {}.",
                object(victim),
                answer.san,
                follow.san
            );
        }
        return tr_format!(
            "Забирает {} на {to}{}.",
            "Takes {} on {to}{}.",
            object(victim),
            if after.is_check() {
                tr!(" с шахом", " with check")
            } else {
                ""
            }
        );
    }
    if after.is_check() {
        return explain(before, m, false);
    }
    if let Some(text) = clearance(line, i) {
        return text;
    }
    let reach = board.attacks_from(to);
    let enemy = after.turn();
    let develop = matches!(m.role(), Role::Bishop | Role::Knight)
        && from.rank() == before.turn().backrank()
        && before.fullmoves().get() <= 14;
    if let Some(sq) = (reach & board.by_color(enemy))
        .into_iter()
        .max_by_key(|sq| value(board.role_at(*sq).unwrap()))
    {
        let target = object(board.role_at(sq).unwrap());
        if develop {
            return tr_format!(
                "Вводит {} в игру и нападает на {target} на {sq}.",
                "Develops {} and attacks {target} on {sq}.",
                object(m.role())
            );
        }
        return tr_format!(
            "С {to} атакует {target} на {sq}.",
            "Attacks {target} on {sq} from {to}."
        );
    }
    if m.role() == Role::Rook
        && (board.pawns() & shakmaty::Bitboard::from_file(to.file())).is_empty()
    {
        return tr_format!(
            "Ладья занимает открытую линию {}.",
            "The rook takes the open {}-file.",
            to.file()
        );
    }
    if let Some(sq) = [Square::E4, Square::D4, Square::E5, Square::D5]
        .into_iter()
        .find(|&sq| reach.contains(sq) && !before.board().attacks_from(from).contains(sq))
        && m.role() != Role::Pawn
        && !develop
    {
        return tr_format!(
            "С {to} фигура берёт под контроль поле {sq} в центре.",
            "From {to} the piece now controls the central square {sq}."
        );
    }
    explain(before, m, false)
}
