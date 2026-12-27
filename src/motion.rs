use crate::{game::dest, view::coords};
use gpui_kit::*;
use shakmaty::{Color, Move, Piece, Role, Square};
use std::time::{Duration, Instant};

use shakmaty::Position;
struct Sprite {
    piece: Piece,
    from: Square,
    to: Square,
}
pub struct Flight {
    start: Instant,
    travel: Duration,
    captured: Option<(Piece, Square)>,
    reverse: bool,
    pieces: Vec<Sprite>,
}

pub fn enter(t: f32) -> f32 {
    bezier(t, 0.23, 1., 0.32, 1.)
}
fn ease(t: f32) -> f32 {
    bezier(t, 0.28, 0.08, 0.22, 1.)
}
fn bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    // Invert the horizontal component to get the curve parameter at time t.
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..14 {
        let u = (lo + hi) * 0.5;
        let x = 3. * (1. - u) * u * (x1 * (1. - u) + x2 * u) + u * u * u;
        if x < t { lo = u } else { hi = u }
    }
    let u = (lo + hi) * 0.5;
    3. * (1. - u) * u * (y1 * (1. - u) + y2 * u) + u * u * u
}
impl Flight {
    pub fn new(m: Move, color: Color) -> Self {
        let mut pieces = vec![Sprite {
            piece: Piece {
                role: m.role(),
                color,
            },
            from: m.from().unwrap(),
            to: dest(m),
        }];
        if let Move::Castle { king, rook } = m {
            let to = Square::new(if rook > king {
                king.to_u32() + 1
            } else {
                king.to_u32() - 1
            });
            pieces.push(Sprite {
                piece: Piece {
                    role: Role::Rook,
                    color,
                },
                from: rook,
                to,
            });
        }
        let captured = m.capture().map(|role| {
            let square = if m.is_en_passant() {
                Square::from_coords(dest(m).file(), pieces[0].from.rank())
            } else {
                dest(m)
            };
            (
                Piece {
                    color: !color,
                    role,
                },
                square,
            )
        });
        let (a, b) = coords(pieces[0].from, false);
        let (c, d) = coords(pieces[0].to, false);
        let distance = (a.abs_diff(c) as f32).hypot(b.abs_diff(d) as f32);
        let ms = if m.is_castle() {
            310.
        } else {
            165. + distance.min(6.) * 20.
        };
        Self {
            travel: Duration::from_millis(ms as u64),
            captured,
            reverse: false,
            start: Instant::now(),
            pieces,
        }
    }
    pub fn between(frames: &[crate::game::Frame], before: usize, after: usize) -> Option<Self> {
        if before.abs_diff(after) != 1 {
            return None;
        }
        let frame = frames.get(before.max(after))?;
        let mut flight = Self::new(frame.played?, !frame.pos.turn());
        if before > after {
            flight.reverse = true;
            for p in &mut flight.pieces {
                std::mem::swap(&mut p.from, &mut p.to);
            }
        }
        Some(flight)
    }
    pub fn after_drop(&mut self, from: Square, to: Square) {
        // The dragged piece already reached the pointer. Only animate the remaining distance.
        self.captured = None;
        for p in &mut self.pieces {
            if p.from == from {
                p.from = to;
            }
        }
        self.pieces.retain(|p| p.from != p.to);
    }
    pub fn active(&self) -> bool {
        !self.pieces.is_empty() && self.start.elapsed() < self.travel
    }
    pub fn moving(&self, s: Square) -> bool {
        self.pieces.iter().any(|p| p.to == s)
            || (self.reverse && self.captured.is_some_and(|(_, sq)| sq == s))
    }
    pub fn draw(
        &self,
        flip: bool,
        unit: f32,
        set: &crate::pieces::Set,
    ) -> impl IntoElement + use<> {
        let t = ease((self.start.elapsed().as_secs_f32() / self.travel.as_secs_f32()).min(1.));
        let mut sprites = Vec::with_capacity(2);
        if let Some((piece, square)) = self.captured {
            let (x, y) = coords(square, flip);
            let coverage = if self.reverse { t } else { 1. - t };
            sprites.push((
                point(px(unit * x as f32), px(unit * y as f32)),
                set.get(piece),
                (coverage * 2.).min(1.),
            ));
        }
        sprites.extend(self.pieces.iter().rev().map(|p| {
            let (x, y) = coords(p.from, flip);
            let (u, v) = coords(p.to, flip);
            let shift = |a: u32, b: u32| px(unit * (a as f32 * (1. - t) + b as f32 * t));
            let curve = 4. * t * (1. - t);
            let lift = match p.piece.role {
                Role::King if self.pieces.len() == 2 => {
                    if y == 0 {
                        -0.30
                    } else {
                        0.30
                    }
                }
                Role::Knight => 0.12,
                _ => 0.,
            };
            (
                point(shift(x, u), shift(y, v) - px(unit * lift * curve)),
                set.get(p.piece),
                1.,
            )
        }));
        let w = px(unit);
        canvas(
            move |bounds, window, cx| {
                sprites
                    .into_iter()
                    .map(|(offset, image, opacity)| {
                        let mut piece = img(image).opacity(opacity).size(w).into_any_element();
                        piece.prepaint_as_root(
                            bounds.origin + offset,
                            size(AvailableSpace::Definite(w), AvailableSpace::Definite(w)),
                            window,
                            cx,
                        );
                        piece
                    })
                    .collect::<Vec<_>>()
            },
            |_, pieces, window, cx| {
                for mut piece in pieces {
                    piece.paint(window, cx)
                }
                window.request_animation_frame()
            },
        )
        .absolute()
        .inset_0()
    }
}
// Preserve the last known score while Stockfish is still evaluating. Restart
// from the visible position if a second result arrives during the transition.
pub struct Meter {
    start: Instant,
    from: f32,
    to: f32,
    pub value: f32,
}
impl Default for Meter {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            from: 0.5,
            to: 0.5,
            value: 0.5,
        }
    }
}
impl Meter {
    pub fn update(&mut self, score: Option<i32>, animate: bool, window: &mut Window) {
        let target = score.map_or(self.to, |cp| 0.5 + 0.49 * (cp as f32 / 600.).tanh());
        if self.to != target {
            self.from = self.value;
            self.to = target;
            self.start = Instant::now();
        }
        let t = self.start.elapsed().as_secs_f32() / 0.26;
        if !animate || t >= 1. || self.from == self.to {
            self.value = self.to;
            self.from = self.to;
        } else {
            self.value = self.from + (self.to - self.from) * enter(t);
            window.request_animation_frame();
        }
    }
}

pub fn reveal(content: Div, key: impl Into<ElementId>, animate: bool) -> AnyElement {
    use gpui_kit::AnimationExt;
    if !animate {
        return content.into_any_element();
    }
    content
        .with_animation(
            key,
            Animation::new(Duration::from_millis(165)).with_easing(enter),
            |el, t| el.opacity(0.55 + 0.45 * t),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn continuous_motion() {
        assert!(super::ease(0.) < 0.001 && super::ease(1.) > 0.999);
        for i in 0..100 {
            assert!(super::ease(i as f32 / 100.) < super::ease((i + 1) as f32 / 100.))
        }
    }

    #[test]
    fn drag_castling_finishes_only_remaining_movement() {
        use super::*;
        for (rook, to, rook_to) in [
            (Square::H1, Square::G1, Square::F1),
            (Square::A1, Square::C1, Square::D1),
        ] {
            let m = Move::Castle {
                king: Square::E1,
                rook,
            };
            let mut f = Flight::new(m, Color::White);
            assert!(f.moving(to) && f.moving(rook_to));
            f.after_drop(Square::E1, to);
            assert!(!f.moving(to) && f.moving(rook_to));
            let mut f = Flight::new(m, Color::White);
            f.after_drop(Square::E1, rook);
            assert_eq!(f.pieces[0].from, rook);
            assert!(f.moving(to) && f.moving(rook_to));
        }
    }
}
