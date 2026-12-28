mod dashboard;
mod preferences;
mod profile;
mod trainer;
use super::*;
use engine::score;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Selectable, Sizable, button::*, h_flex as row, v_flex as col,
};
pub(super) use profile::People;
use shakmaty::{Piece, Role};
use theme::{board, grade};

fn icon(path: &str) -> Icon {
    Icon::default().path(format!("{path}.svg"))
}
fn label(text: impl Into<SharedString>) -> Div {
    div().child(text.into()).font_weight(FontWeight::SEMIBOLD)
}
fn dim(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}
fn spacer() -> Div {
    div().flex_1()
}
fn panel(cx: &App) -> Div {
    col()
        .bg(cx.theme().group_box)
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
}
fn btn(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    cmd: Action,
    cx: &mut Context<Gambit>,
) -> Button {
    let text = text.into();
    let size = match cmd {
        Action::Start | Action::ApplyLevel => 44.,
        Action::Level(_)
        | Action::Two(_)
        | Action::Color(_)
        | Action::Motion
        | Action::Eval
        | Action::Dots
        | Action::Palette(_) => 36.,
        Action::Resume(_) | Action::Alternative(_) | Action::ConfirmResign | Action::Promote(_) => {
            40.
        }
        _ => 0.,
    };
    Button::new(id)
        .secondary()
        .when(size > 0., |b| {
            b.h(px(size)).font_weight(FontWeight::SEMIBOLD)
        })
        .when(!text.is_empty(), |b| b.label(text))
        .on_click(cx.listener(move |this, _, win, cx| {
            if matches!(cmd, Action::Panel(Panel::Profile)) {
                this.people.edit(win, cx);
            }
            this.command(cmd, cx);
            if matches!(cmd, Action::English(_)) {
                win.set_window_title(tr!("Гамбит — шахматы с тренером", "Gambit — Chess Coach"));
            }
            if matches!(
                cmd,
                Action::Cancel
                    | Action::SaveProfile
                    | Action::Live
                    | Action::Start
                    | Action::Resume(_)
                    | Action::Panel(_)
                    | Action::Promote(_)
            ) {
                win.focus(&this.focus, cx)
            }
        }))
}
fn choice(button: Button, active: bool, compact: bool, cx: &App) -> Button {
    button
        .selected(active)
        .h(px(if compact { 34. } else { 44. }))
        .when(active, |b| {
            b.border_1()
                .border_color(cx.theme().primary.opacity(0.65))
                .bg(cx.theme().primary.opacity(0.1))
                .text_color(cx.theme().primary)
                .icon(icon("check"))
        })
}
fn tool(
    id: impl Into<ElementId>,
    image: &str,
    tip: &'static str,
    cmd: Action,
    cx: &mut Context<Gambit>,
) -> Button {
    btn(id, "", cmd, cx)
        .ghost()
        .icon(icon(image))
        .tooltip(tip)
        .accessibility_label(tip)
}
pub(super) fn asset(p: Piece) -> String {
    format!(
        "{}{}.svg",
        if p.color.is_white() { "w" } else { "b" },
        p.role.char()
    )
}
struct Drag(std::sync::Arc<RenderImage>, Pixels);
impl Render for Drag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        img(self.0.clone()).size(self.1)
    }
}
pub(super) fn coords(s: Square, flip: bool) -> (u32, u32) {
    let (x, y) = (s.file().to_u32(), s.rank().to_u32());
    if flip { (7 - x, y) } else { (x, 7 - y) }
}
fn arrow(m: Move, flip: bool, unit: f32, color: Hsla) -> impl IntoElement {
    let (x, y) = coords(m.from().unwrap(), flip);
    let (u, v) = coords(dest(m), flip);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let dx = u as f32 - x as f32;
            let dy = v as f32 - y as f32;
            let length = dx.hypot(dy);
            let at = |a: f32, b: f32| {
                bounds.origin
                    + point(
                        px(unit * (x as f32 + 0.5 + (a * dx - b * dy) / length)),
                        px(unit * (y as f32 + 0.5 + (a * dy + b * dx) / length)),
                    )
            };
            let mut path = PathBuilder::fill();
            path.move_to(at(0.13, -0.077));
            for (a, b) in [
                (length - 0.38, -0.077),
                (length - 0.38, -0.23),
                (length, 0.),
                (length - 0.38, 0.23),
                (length - 0.38, 0.077),
                (0.13, 0.077),
            ] {
                path.line_to(at(a, b))
            }
            path.close();
            if let Ok(p) = path.build() {
                window.paint_path(p, color)
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Gambit {
    fn show_coach(&self) -> bool {
        self.analysis || self.lesson.is_some() || self.game.settings.coached()
    }

    fn header(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = if self.panel == Panel::Stats {
            4
        } else if self.panel == Panel::History {
            3
        } else if self.puzzle.is_some() {
            1
        } else if self.analysis {
            2
        } else {
            0
        };
        let nav = [
            (tr!("Играть", "Play"), "swords", Action::Live),
            (
                tr!("Задачи", "Puzzles"),
                "puzzle",
                Action::Puzzle(self.puzzle.unwrap_or_else(|| {
                    (0..puzzles().len())
                        .find(|n| !self.library.solved.contains(n))
                        .unwrap_or(0)
                })),
            ),
            (
                tr!("Разбор", "Review"),
                "chart-no-axes-combined",
                Action::Analyze,
            ),
            (
                tr!("История", "History"),
                "history",
                Action::Panel(Panel::History),
            ),
            (
                tr!("Статистика", "Statistics"),
                "chart-no-axes-combined",
                Action::Panel(Panel::Stats),
            ),
        ];
        let mut bar = row()
            .h_full()
            .flex_1()
            .gap_1()
            .child(img("logo.svg").size_8())
            .child(
                label(tr!("Гамбит", "Gambit"))
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .mr_4(),
            )
            .child(div().w(px(1.)).h_5().bg(cx.theme().border).mr_3());
        for (i, (text, _, cmd)) in nav.into_iter().enumerate() {
            let active = i == mode;
            bar = bar.child(
                row()
                    .occlude()
                    .h_full()
                    .border_b_2()
                    .border_color(cx.theme().primary.opacity(if active { 1. } else { 0. }))
                    .child(
                        btn(("nav", i), text, cmd, cx)
                            .ghost()
                            .h_9()
                            .px(if width < 1050. { px(7.) } else { px(14.) })
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if active {
                                cx.theme().primary
                            } else {
                                cx.theme().muted_foreground
                            }),
                    ),
            );
        }
        let bar = bar
            .child(spacer())
            .when(self.update.available(), |r| {
                r.child(
                    div().occlude().mr_2().child(
                        btn(
                            "update-alert",
                            if width < 1080. {
                                "↑"
                            } else {
                                tr!("Обновление", "Update")
                            },
                            Action::Panel(Panel::Updates),
                            cx,
                        )
                        .tooltip(tr!("Открыть обновления", "Open updates"))
                        .text_color(cx.theme().primary)
                        .h_8(),
                    ),
                )
            })
            .when(self.error.is_some() || self.save_failed, |r| {
                r.child(
                    dim(
                        if self.save_failed {
                            tr!("Не сохранено", "Unsaved")
                        } else {
                            tr!("Нет движка", "No engine")
                        },
                        cx,
                    )
                    .text_color(cx.theme().danger),
                )
            })
            .child(
                div().occlude().mr_2().child(
                    btn(
                        "new",
                        if width >= 1060. {
                            tr!("Новая партия", "New game")
                        } else {
                            ""
                        },
                        Action::Panel(Panel::Setup),
                        cx,
                    )
                    .icon(icon("plus"))
                    .h_9()
                    .font_weight(FontWeight::SEMIBOLD)
                    .tooltip(tr!("Новая партия  Ctrl+N", "New game  Ctrl+N"))
                    .accessibility_label(tr!("Новая партия", "New game")),
                ),
            )
            .child(
                div().occlude().child(
                    tool(
                        "settings",
                        "settings",
                        tr!("Настройки", "Settings"),
                        Action::Panel(Panel::Settings),
                        cx,
                    )
                    .size_9()
                    .selected(self.panel == Panel::Settings),
                ),
            )
            .child(
                div().occlude().child(
                    btn("profile", "", Action::Panel(Panel::Profile), cx)
                        .ghost()
                        .size_10()
                        .p_0()
                        .child(self.people.avatar(0).size_8().rounded_full())
                        .tooltip(tr!("Профиль и тренер", "Player and coach"))
                        .accessibility_label(tr!("Профиль и тренер", "Player and coach")),
                ),
            )
            .child(div().w(px(1.)).h_6().bg(cx.theme().border).mx_3());
        gpui_kit::component::TitleBar::new()
            .h(px(56.))
            .pl_5()
            .bg(cx.theme().group_box)
            .child(bar)
    }
    fn review_ix(&self) -> usize {
        if self.live() && !self.game.settings.two && self.game.undo_at().is_some() {
            self.game.undo_at().unwrap() + 1
        } else {
            self.index
        }
    }
    fn visible(&self) -> &Frame {
        self.lesson
            .as_ref()
            .map_or_else(|| self.frame(), |l| l.frame())
    }
    fn candidate(&self) -> Option<Move> {
        if let Some(l) = &self.lesson {
            return l.next_move();
        }
        let f = self.visible();
        if self.hint == 2
            && let Some(m) = self.table.as_ref().and_then(|p| p.best)
        {
            return Some(m);
        }
        if self.hint == 2 {
            if self.busy || self.error.is_some() {
                return None;
            }
            return f.lines.first()?.first(&f.pos);
        }
        if self.paused && !self.analysis {
            self.game.frames[self.index.checked_sub(1)?].reply_move(f)
        } else if self.analysis {
            f.lines.get(self.variation)?.first(&f.pos)
        } else {
            None
        }
    }
    fn player(&self, color: Color, cx: &mut Context<Self>) -> Div {
        let f = self.visible();
        let bot = !self.game.settings.two && color != self.game.settings.player();
        let turn =
            color == f.pos.turn() && f.ending.is_none() && (!self.live() || !self.finished());
        let human = !self.game.settings.two && !bot;
        let title = if bot {
            "Stockfish"
        } else if human {
            &self.people.names[0]
        } else {
            side(color)
        };
        let avatar = if bot {
            "bot.svg"
        } else if color.is_black() {
            "black.svg"
        } else {
            "white.svg"
        };
        let mut r = row()
            .h(rems(3.5))
            .gap_2()
            .child(
                if human {
                    self.people.avatar(0)
                } else {
                    img(avatar)
                }
                .size_8()
                .rounded_full(),
            )
            .child(
                label(title.to_string())
                    .max_w(px(152.))
                    .truncate()
                    .text_base(),
            );
        if bot {
            let mode = self.game.settings.level;
            let name = if mode == AUTO {
                tr_format!("Авто · {}", "Auto · {}", levels()[self.game.strength()])
            } else {
                self.game.settings.level_name()
            };
            r = r.child(
                btn("difficulty", name, Action::Panel(Panel::Difficulty), cx)
                    .when(mode == AUTO, |b| b.icon(icon("brain-circuit")))
                    .tooltip(tr!(
                        "Сила соперника и тренер",
                        "Opponent strength and coaching"
                    ))
                    .h_8()
                    .ml_1()
                    .px_3()
                    .child(icon("chevron-right"))
                    .disabled(self.finished() || self.lesson.is_some()),
            );
        } else if human {
            r = r.child(dim(side(color), cx))
        }
        if self.puzzle.is_none() && self.lesson.is_none() {
            let mut diff = 0;
            let mut caps = row().ml_1();
            let count = self.index + 1;
            for frame in self.game.frames.iter().take(count) {
                if let Some(role) = frame.played.and_then(Move::promotion) {
                    diff += (value(role) - 1) * if frame.pos.turn() != color { 1 } else { -1 };
                }
                if let Some(role) = frame.played.and_then(Move::capture) {
                    if frame.pos.turn() != color {
                        caps = caps.child(
                            img(asset(Piece {
                                color: !color,
                                role,
                            }))
                            .size_5()
                            .ml(rems(-0.3)),
                        );
                        diff += value(role)
                    } else {
                        diff -= value(role)
                    }
                }
            }
            if diff > 0 {
                caps = caps.child(dim(format!("+{diff}"), cx))
            }
            r = r.child(caps.min_w_0().overflow_hidden())
        }
        r = r.child(spacer());
        if turn {
            let turn_text = if f.pos.is_check() {
                tr!("Шах", "Check")
            } else if !self.live() || self.lesson.is_some() {
                tr!("Ход", "To move")
            } else if self.paused {
                tr!("Пауза", "Paused")
            } else if bot {
                tr!("Думает…", "Thinking…")
            } else if human {
                tr!("Ваш ход", "Your move")
            } else {
                tr!("Ход", "To move")
            };
            r = r
                .child(div().size_2().rounded_full().bg(cx.theme().primary))
                .child(label(turn_text).text_sm().text_color(cx.theme().primary))
        }
        if color.is_black() == self.flipped {
            r = r.child(tool(
                "flip",
                "arrow-down-up",
                tr!("Перевернуть доску  F", "Flip board  F"),
                Action::Flip,
                cx,
            ))
        }
        r
    }
    fn grid(&self, unit: f32, cx: &mut Context<Self>) -> Div {
        let f = self.visible();
        let pos = &f.pos;
        let palette = board(self.library.palette);
        let flight = self
            .flight
            .as_ref()
            .filter(|f| f.active() && !cx.reduce_motion());
        let legal = pos.legal_moves();
        let mut grid = col().relative().size(px(unit * 8.));
        for y in 0..8 {
            let mut rank = row().flex_none().h(px(unit));
            for x in 0..8 {
                let s = Square::new(if self.flipped {
                    8 * y + 7 - x
                } else {
                    8 * (7 - y) + x
                });
                let p = pos.board().piece_at(s);
                let shade = ((x + y) % 2) as usize;
                let active = self.selected == Some(s);
                let last = f
                    .played
                    .is_some_and(|m| m.from() == Some(s) || dest(m) == s);
                let check = p.is_some_and(|p| {
                    p.role == Role::King && p.color == pos.turn() && pos.is_check()
                });
                let target = self.selected.is_some()
                    && legal
                        .iter()
                        .any(|&m| m.from() == self.selected && dest(m) == s);
                let castle_target = legal
                    .iter()
                    .any(|&m| m.is_castle() && m.from() == self.selected && dest(m) == s);
                let bg = if check {
                    cx.theme().danger
                } else if active {
                    theme::selected()
                } else if last {
                    theme::last(shade == 0)
                } else {
                    palette[shade]
                };
                let color = if active || last || check {
                    theme::ink()
                } else if shade == 0 {
                    rgb(0x3c526e).into()
                } else {
                    rgb(0xffffff).into()
                };
                let mut cell = row()
                    .relative()
                    .justify_center()
                    .size(px(unit))
                    .flex_none()
                    .bg(bg)
                    .when(x == 0 && y == 0, |v| v.rounded_tl_lg())
                    .when(x == 7 && y == 0, |v| v.rounded_tr_lg())
                    .when(x == 0 && y == 7, |v| v.rounded_bl_lg())
                    .when(x == 7 && y == 7, |v| v.rounded_br_lg())
                    .id(("square", s.to_usize()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, win, cx| {
                            win.focus(&this.focus, cx);
                            this.keyboard = None;
                            this.command(Action::Select(s), cx)
                        }),
                    )
                    .on_drop(cx.listener(move |this, from: &Square, _, cx| {
                        if this.can_play()
                            && s != *from
                            && this.frame().pos.board().color_at(*from)
                                == Some(this.frame().pos.turn())
                        {
                            this.selected = Some(*from);
                            this.command(Action::Select(s), cx);
                            if let Some(anim) = this.flight.as_mut() {
                                anim.after_drop(*from, s);
                            }
                        }
                    }));
                if let Some(p) = p {
                    if !flight.is_some_and(|anim| anim.moving(s)) {
                        cell = cell.child(
                            img(self.pieces.get(p))
                                .size(px(unit))
                                .when(active && cx.has_active_drag(), |v| v.opacity(0.25)),
                        );
                    }
                    if self.can_play() && p.color == pos.turn() {
                        let drag = self.pieces.get(p);
                        cell = cell.cursor_grab().on_drag(s, move |_, _, _, cx| {
                            cx.new(|_| Drag(drag.clone(), px(unit)))
                        })
                    }
                }
                if castle_target && !self.library.hide_dots {
                    cell = cell.child(
                        div()
                            .absolute()
                            .bg(theme::ink().opacity(0.88))
                            .rounded_md()
                            .px_1()
                            .py_1()
                            .child(
                                label(if s.file() == shakmaty::File::G {
                                    "O-O"
                                } else {
                                    "O-O-O"
                                })
                                .text_color(cx.theme().primary)
                                .text_size(px((unit * 0.19).clamp(10., 17.))),
                            ),
                    );
                } else if target && !self.library.hide_dots {
                    cell = cell.child(
                        div()
                            .absolute()
                            .rounded_full()
                            .when(p.is_some(), |d| {
                                d.size(px(unit * 0.92))
                                    .border(px(unit * 0.075))
                                    .border_color(theme::ink().opacity(0.33))
                            })
                            .when(p.is_none(), |d| {
                                d.size(px(unit * 0.27)).bg(theme::ink().opacity(0.35))
                            }),
                    )
                }
                let coord = |text: String| {
                    label(text)
                        .absolute()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px((unit * 0.165).round().clamp(10., 17.)))
                        .text_color(color)
                };
                if x == 0 {
                    cell = cell.child(
                        coord(s.rank().char().to_string())
                            .left(px(if unit < 68. { 1. } else { 3. }))
                            .top(px(-1.)),
                    )
                }
                if y == 7 {
                    cell = cell.child(
                        coord(s.file().char().to_string())
                            .right(px(if unit < 68. { 1. } else { 3. }))
                            .bottom(px(-1.)),
                    )
                }
                if self.keyboard == Some(s) {
                    cell = cell.child(
                        div()
                            .absolute()
                            .inset_0()
                            .border_2()
                            .border_color(cx.theme().primary),
                    )
                }
                if self.puzzle.is_none()
                    && self.show_coach()
                    && self.lesson.is_none()
                    && flight.is_none()
                    && f.played.is_some_and(|m| dest(m) == s)
                    && let Some(i) = self.game.grade(self.index)
                {
                    cell = cell.child(
                        row()
                            .absolute()
                            .top_0()
                            .right_0()
                            .size_5()
                            .rounded_full()
                            .justify_center()
                            .bg(grade(i))
                            .text_color(theme::ink())
                            .child(label(MARKS[i]).text_xs()),
                    )
                }
                rank = rank.child(cell);
            }
            grid = grid.child(rank)
        }
        if let Some(anim) = flight {
            grid = grid.child(anim.draw(self.flipped, unit, &self.pieces))
        } else if let Some(m) = self.candidate() {
            let color = if self.lesson.as_ref().map_or(self.paused, |l| {
                l.choice == 0 && l.comparison.as_ref().is_some_and(|c| c.grade >= 3)
            }) {
                cx.theme().danger.opacity(0.9)
            } else {
                theme::arrow()
            };
            grid = grid.child(arrow(m, self.flipped, unit, color))
        }
        grid
    }
    fn board_view(&self, unit: f32, cx: &mut Context<Self>) -> Div {
        let bottom = if self.flipped {
            Color::Black
        } else {
            Color::White
        };
        let mut board = row().gap_3();
        if self.show_coach()
            && !self.library.hide_eval
            && self.puzzle.is_none()
            && self.lesson.is_none()
        {
            let white = self.meter.value;
            let indicator = col()
                .h(px(unit * 8.))
                .w_3()
                .rounded_full()
                .overflow_hidden()
                .bg(theme::ink())
                .when(!self.flipped, |r| r.justify_end())
                .child(
                    div()
                        .w_full()
                        .h(relative(white))
                        .bg(theme::paper())
                        .rounded_sm(),
                );
            board = board.child(indicator)
        }
        if !self.library.hide_eval && self.lesson.is_some() {
            board = board.child(div().w_3())
        }
        board.child(
            col()
                .w(px(unit * 8.))
                .child(self.player(!bottom, cx))
                .child(self.grid(unit, cx))
                .child(self.player(bottom, cx)),
        )
    }
}

impl Render for Gambit {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = win.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let side = (width * 0.335).clamp(355., 455.);
        // Round the board to whole cells, keeping the evaluation bar and player strips aligned.
        let scale = win.scale_factor();
        let available = ((width - side - 96.).min(height - 196.) / 8.).clamp(42., 122.);
        let unit = (available * scale).floor() / scale;
        let root = col()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(self.header(width, cx));
        if self.panel == Panel::Stats {
            return root.child(self.dashboard(width, cx));
        }
        let animate = !self.library.motion_off && !cx.reduce_motion();
        let evaluation = self.visible().white_score();
        self.meter.update(
            evaluation,
            animate && self.puzzle.is_none() && !self.library.hide_eval,
            win,
        );
        self.pieces.prepare(unit, win);
        let section = if self.lesson.is_some() {
            100
        } else if self.puzzle.is_some() && self.panel == Panel::Play {
            101
        } else if self.analysis && self.panel == Panel::Play {
            102
        } else {
            self.panel as usize
        };
        let compact = height < 760.
            || (height < 850. && matches!(self.panel, Panel::Setup | Panel::Difficulty));
        let sidebar = motion::reveal(
            self.sidebar(compact, cx),
            ("panel", section),
            animate && self.panel != Panel::Report,
        );
        root.child(
            row()
                .flex_1()
                .min_h_0()
                .gap_7()
                .justify_center()
                .child(self.board_view(unit, cx))
                .child(
                    col()
                        .w(px(side))
                        .h(px((unit * 8. + 100.).max(height - 102.).min(1090.)))
                        .gap_3()
                        .child(sidebar),
                ),
        )
    }
}

impl Gambit {
    fn message(&self, cx: &App) -> Div {
        let f = self.visible();
        let mut block = col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(cx.theme().muted)
            .text_base()
            .line_height(rems(1.38));
        if let Some(message) = &self.error {
            return block.child(message.clone());
        }
        if let Some(reason) = &self.castle_note {
            return block
                .child(
                    label(tr!("Рокировка недоступна", "Cannot castle"))
                        .text_color(cx.theme().primary),
                )
                .child(reason.clone());
        }
        if self.puzzle.is_some() && self.finished() {
            return block
                .child(
                    label(tr!("Задача решена!", "Puzzle solved!")).text_color(cx.theme().success),
                )
                .child(explain(&self.game.frames[0].pos, f.played.unwrap(), false));
        }
        if self.wrong {
            return block.child(tr!(
                "После этого хода у короля есть защита. Попробуйте другой шах.",
                "The king still has a defense. Try a different check."
            ));
        }
        if self.hint > 0
            && let Some(tb) = &self.table
            && let Some(m) = tb.best
        {
            let show = self.hint == 2;
            let title = if show {
                format!(
                    "Syzygy  ·  {} → {}  ·  {}",
                    m.from().unwrap(),
                    dest(m),
                    shakmaty::san::SanPlus::from_move(f.pos.clone(), m)
                )
            } else {
                tr!("План на эндшпиль", "Endgame plan").to_owned()
            };
            return block
                .child(label(title).text_color(cx.theme().primary))
                .child(tb.advice(&f.pos, show));
        }
        if self.hint > 0 {
            let Some(l) = f.lines.first().filter(|_| !self.busy) else {
                return block.child(tr!(
                    "Проверяю ход и ответы соперника…",
                    "Checking the move and possible replies…"
                ));
            };
            let m = l.first(&f.pos).unwrap();
            let partial = self.hint == 1;
            let title = if partial {
                tr!("На что обратить внимание", "What to look for").into()
            } else {
                format!(
                    "{} → {}   ·   {}",
                    m.from().unwrap(),
                    dest(m),
                    l.san(&f.pos, 1)
                )
            };
            block = block
                .child(label(title).text_color(cx.theme().primary))
                .child(f.hint_text(partial));
            if !partial && l.moves.len() > 1 && l.score.abs() <= 29000 {
                block = block.child(dim(
                    tr_format!("Вариант  ·  {}", "Line  ·  {}", l.numbered(&f.pos, 5)),
                    cx,
                ));
            }
            if !partial
                && self.puzzle.is_none()
                && let Some(other) = f.close_alternative()
            {
                block = block.child(dim(
                    tr_format!(
                        "Близкий вариант — {}",
                        "Similar option — {}",
                        other.san(&f.pos, 1)
                    ),
                    cx,
                ));
            }
            return block;
        }
        if self.puzzle.is_some() {
            return block.child(tr!(
                "Поставьте мат в один ход. Посмотрите, какие поля для отхода остались у короля.",
                "Find mate in one. Check which escape squares the king still has."
            ));
        }
        let i = self.review_ix();
        if self.live() && self.index == 1 && !self.game.settings.two && self.game.settings.black {
            return block.child(reply_feedback(&self.game.frames[0], f));
        }
        if self.live()
            && let Some(title) = self.game.result()
        {
            block = block.child(label(title).text_color(cx.theme().primary))
        }
        if let Some(g) = self.game.grade(i) {
            let a = &self.game.frames[i - 1];
            let b = &self.game.frames[i];
            let title = format!(
                "{}{} {}  ·  {}",
                i.div_ceil(2),
                if a.pos.turn().is_white() { "." } else { "…" },
                b.san,
                grades()[g]
            );
            let delta = tr_format!(
                "За {}   {} → {}",
                "For {}   {} → {}",
                if a.pos.turn().is_white() {
                    tr!("белых", "White")
                } else {
                    tr!("чёрных", "Black")
                },
                score(a.lines[0].score),
                score(a.played_score(b).unwrap())
            );
            return block
                .child(
                    row()
                        .gap_2()
                        .child(
                            row()
                                .size_6()
                                .rounded_full()
                                .justify_center()
                                .bg(grade(g))
                                .text_color(theme::ink())
                                .child(label(MARKS[g]).text_sm()),
                        )
                        .child(label(title).text_color(grade(g)).text_base())
                        .child(spacer()),
                )
                .when(!self.library.hide_eval && !b.pos.is_checkmate(), |r| {
                    r.child(dim(delta, cx).text_sm())
                })
                .child(if self.live() && self.index == i + 1 {
                    reply_feedback(b, &self.game.frames[self.index])
                } else {
                    feedback(a, b, g)
                });
        }
        if self.busy && i != 0 {
            return block.child(tr!(
                "Сравниваю ход с лучшим вариантом…",
                "Comparing your move with the best line…"
            ));
        }
        if i > 0 {
            let m = self.game.frames[i].played.unwrap();
            return block.child(explain(&self.game.frames[i - 1].pos, m, false));
        }
        block.child(if self.game.settings.black&&!self.game.settings.two{
            tr!("Вы играете чёрными. Ответьте на первый ход белых борьбой за центр и развивайте лёгкие фигуры.", "You play Black. Challenge White for the center and develop your minor pieces.")
        }else{
            tr!("Начнём с центра! Попробуйте занять его пешкой. После каждого хода я объясню, что получилось и что можно улучшить.", "Start by taking the center with a pawn. After each move I’ll explain what worked and what you could improve.")
        })
    }
    fn coach(&self, cx: &mut Context<Self>) -> Div {
        let review = !self.live();
        let i = self.review_ix();
        let subtitle = if self.error.is_some() {
            tr!("Движок недоступен", "Engine unavailable")
        } else if self.busy {
            tr!("Анализирую позицию…", "Analyzing position…")
        } else if self.paused {
            tr!("Стрелка — сильный ответ", "The arrow shows a strong reply")
        } else if review {
            tr!("Разбор позиции", "Position analysis")
        } else {
            tr!("Шахматный тренер", "Chess coach")
        };
        let header = row()
            .gap_3()
            .child(self.people.avatar(1).size_12().rounded_full().flex_none())
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(label(self.people.names[1].clone()).truncate().text_xl())
                    .child(dim(subtitle, cx)),
            )
            .child(
                tool(
                    "edit-coach",
                    "pencil",
                    tr!("Изменить имя и фото", "Change name and photo"),
                    Action::Panel(Panel::Profile),
                    cx,
                )
                .size_9()
                .text_color(cx.theme().muted_foreground),
            );
        let mut card = col()
            .flex_none()
            .gap_2()
            .px_4()
            .pt_4()
            .pb_2()
            .when(!self.analysis, |c| c.child(header))
            .child(motion::reveal(
                self.message(cx),
                (
                    "advice",
                    i * 32
                        + self.hint * 4
                        + usize::from(self.busy)
                        + 2 * usize::from(self.castle_note.is_some()),
                ),
                !self.library.motion_off && !cx.reduce_motion(),
            ));
        if self.error.is_some() {
            return card.child(btn(
                "retry",
                tr!("Повторить анализ", "Retry analysis"),
                Action::Retry,
                cx,
            ));
        }
        if self.hint == 2
            && self.puzzle.is_none()
            && !self.busy
            && self.table.as_ref().and_then(|t| t.best).is_none()
            && self.can_play()
            && lesson::Lesson::from_hint(self.frame()).is_some()
        {
            card = card.child(
                btn(
                    "plan",
                    tr!("Разобрать план", "Explore the plan"),
                    Action::Plan,
                    cx,
                )
                .icon(icon("move-right"))
                .h_9()
                .text_color(cx.theme().primary),
            );
        }
        let comparison = self.castle_note.is_none()
            && self.puzzle.is_none()
            && !self.busy
            && self.hint == 0
            && i > 0
            && (!self.game.bot() || self.paused || !self.live() || self.finished())
            && self.game.grade(i).is_some()
            && self.game.frames[i - 1]
                .lines
                .iter()
                .any(|l| l.first(&self.game.frames[i - 1].pos) != self.game.frames[i].played);
        if comparison {
            let text = match self.game.grade(i) {
                Some(0) => tr!("Почему это сильный ход?", "Why is this strong?"),
                Some(1 | 2) => tr!("Сравнить варианты", "Compare lines"),
                _ => tr!("Почему другой ход лучше?", "Why is another move better?"),
            };
            card = card.child(
                row().child(
                    btn("compare", text, Action::Compare(i), cx)
                        .icon(icon("move-right"))
                        .ghost()
                        .h_9()
                        .px_2()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().primary),
                ),
            )
        }
        if self.analysis {
            return card;
        }
        if self.puzzle.is_some() {
            return card.child(self.game_controls(cx));
        }
        card
    }
    fn game_controls(&self, cx: &mut Context<Self>) -> Div {
        if self.paused {
            return row()
                .gap_2()
                .child(
                    btn("retry-move", tr!("Переиграть", "Replay"), Action::Undo, cx)
                        .icon(icon("undo-2"))
                        .primary()
                        .large()
                        .h_12()
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_1(),
                )
                .child(
                    btn(
                        "proceed",
                        tr!("Продолжить", "Continue"),
                        Action::Proceed,
                        cx,
                    )
                    .icon(icon("play"))
                    .large()
                    .h_12()
                    .flex_1(),
                );
        }
        if !self.live() {
            return row().child(
                btn(
                    "live",
                    tr!("К текущей позиции", "Current position"),
                    Action::Live,
                    cx,
                )
                .primary()
                .h_12()
                .w_full()
                .icon(icon("redo-2")),
            );
        }
        let mut controls = row().gap_2();
        if !self.finished() && self.show_coach() {
            controls = controls.child(
                btn(
                    "hint",
                    [
                        tr!("Подсказка", "Hint"),
                        tr!("Показать ход", "Show move"),
                        tr!("Скрыть", "Hide"),
                    ][self.hint],
                    Action::Hint,
                    cx,
                )
                .icon(icon("lightbulb"))
                .primary()
                .large()
                .h_12()
                .font_weight(FontWeight::SEMIBOLD)
                .flex_1()
                .tooltip(tr!("Подсказка  H", "Hint  H"))
                .disabled(self.game.bot()),
            )
        } else if self.finished() && self.puzzle.is_none() {
            controls = controls.child(
                btn(
                    "results",
                    tr!("Итоги партии", "Game summary"),
                    Action::Panel(Panel::Report),
                    cx,
                )
                .primary()
                .large()
                .h_12()
                .flex_1()
                .icon(icon("chart-no-axes-combined")),
            )
        }
        if self.puzzle.is_none() {
            controls = controls.child(
                btn(
                    "undo",
                    if self.finished() || !self.show_coach() {
                        tr!("Отменить", "Undo")
                    } else {
                        ""
                    },
                    Action::Undo,
                    cx,
                )
                .accessibility_label(tr!("Отменить ход", "Undo move"))
                .icon(icon("undo-2"))
                .large()
                .h_12()
                .font_weight(FontWeight::SEMIBOLD)
                .when(self.finished() || !self.show_coach(), |b| b.flex_1())
                .when(!self.finished() && self.show_coach(), |b| {
                    b.size_12().flex_none()
                })
                .tooltip(tr!("Отменить свой ход  Ctrl+Z", "Undo your move  Ctrl+Z"))
                .disabled(self.game.undo_at().is_none()),
            )
        } else if let Some(n) = self.puzzle.filter(|_| self.finished()) {
            controls = controls.child(
                btn(
                    "next",
                    tr!("Следующая задача", "Next puzzle"),
                    Action::Puzzle(n + 1),
                    cx,
                )
                .primary()
                .large()
                .w_full(),
            )
        }
        if self.puzzle.is_none() && !self.finished() {
            controls = controls.child(
                btn(
                    "draw",
                    tr!("½ Ничья", "½ Draw"),
                    Action::Panel(Panel::Draw),
                    cx,
                )
                .tooltip(tr!("Предложить ничью", "Offer a draw"))
                .h_12()
                .px_2()
                .flex_none()
                .disabled(self.game.bot() || self.game.len() == 0 || self.busy),
            );
            controls = controls.child(
                tool(
                    "resign",
                    "flag",
                    tr!("Сдаться…", "Resign…"),
                    Action::Panel(Panel::Resign),
                    cx,
                )
                .secondary()
                .large()
                .size_12()
                .flex_none()
                .disabled(self.game.bot() || self.game.len() == 0),
            );
        }
        controls
    }
    fn move_list(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let n = self.game.len();
        let mut block = col()
            .flex_1()
            .min_h_0()
            .border_t_1()
            .border_color(cx.theme().border);
        let mut tabs = row()
            .px_3()
            .h_12()
            .flex_none()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border);
        for (id, name, path, summary) in [
            ("moves", tr!("Ходы", "Moves"), "list-ordered", false),
            (
                "grades",
                tr!("Оценки", "Scores"),
                "chart-no-axes-combined",
                true,
            ),
        ] {
            if summary && !self.show_coach() {
                continue;
            }
            let active = self.summary == summary;
            tabs = tabs.child(
                row()
                    .h_full()
                    .border_b_2()
                    .border_color(if active {
                        cx.theme().primary
                    } else {
                        cx.theme().border.opacity(0.)
                    })
                    .child(
                        btn(id, name, Action::Summary(summary), cx)
                            .ghost()
                            .h_9()
                            .icon(icon(path))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if active {
                                cx.theme().primary
                            } else {
                                cx.theme().muted_foreground
                            }),
                    ),
            );
        }
        let tabs = tabs
            .child(spacer())
            .when(!self.show_coach(), |r| {
                r.child(dim(tr!("Без тренера", "No coach"), cx))
            })
            .child(
                tool(
                    "copy",
                    if self.copied { "check" } else { "copy" },
                    tr!("Скопировать PGN", "Copy PGN"),
                    Action::Copy,
                    cx,
                )
                .disabled(n == 0),
            );
        if self.live()
            && self.show_coach()
            && !self.finished()
            && (self.table.is_some()
                || self.frame().pos.halfmoves() >= 20
                || self.game.occurrences() >= 2)
        {
            let remaining = 100u32.saturating_sub(self.frame().pos.halfmoves());
            let text = self.table.as_ref().map_or_else(
                || tr!("Правило 50 ходов", "50-move rule").to_owned(),
                |p| format!("Syzygy · {}", p.label()),
            );
            block = block.child(
                row()
                    .flex_none()
                    .px_3()
                    .h_9()
                    .gap_1()
                    .bg(cx.theme().muted)
                    .child(
                        label(text)
                            .text_xs()
                            .text_color(cx.theme().primary)
                            .flex_1()
                            .truncate(),
                    )
                    .child(
                        dim(
                            tr_format!(
                                "Ещё полуходов — {remaining}",
                                "Half-moves left — {remaining}"
                            ),
                            cx,
                        )
                        .text_xs(),
                    ),
            );
        }
        block = block.child(tabs);
        let mut list = col()
            .flex_1()
            .min_h_0()
            .id("moves-list")
            .overflow_y_scroll();
        if self.summary && self.show_coach() {
            if !self.game.settings.two {
                let profile = self.game.performance();
                let text = if self.finished() {
                    tr!("Итоги партии", "Game summary").to_string()
                } else if self.game.settings.level == AUTO {
                    tr_format!(
                        "Авто · {}  |  Самостоятельно {}",
                        "Auto · {}  |  Unassisted {}",
                        levels()[self.game.strength()],
                        profile.grades.len()
                    )
                } else {
                    tr_format!(
                        "Самостоятельных ходов — {}",
                        "Unassisted moves — {}",
                        profile.grades.len()
                    )
                };
                list = list
                    .child(
                        label(text)
                            .text_sm()
                            .text_color(cx.theme().primary)
                            .mx_4()
                            .mt_3()
                            .flex_none(),
                    )
                    .child(
                        dim(
                            if self.finished() {
                                tr!(
                                    "Откройте «Итоги партии», чтобы увидеть оценку Эло.",
                                    "Open the game summary for your Elo estimate."
                                )
                            } else {
                                tr!(
                                    "Ориентир Эло появится после завершения партии.",
                                    "Your Elo estimate appears after the game."
                                )
                            },
                            cx,
                        )
                        .mx_4()
                        .flex_none(),
                    );
            }
            let mut counts = [0usize; 6];
            for i in 1..=n {
                if (self.game.settings.two
                    || self.game.frames[i - 1].pos.turn() == self.game.settings.player())
                    && let Some(g) = self.game.grade(i)
                {
                    counts[g] += 1
                }
            }
            list = list.child(
                dim(
                    if self.game.settings.two {
                        tr!("Ходы обоих игроков", "Both players’ moves")
                    } else {
                        tr!("Ваши ходы", "Your moves")
                    },
                    cx,
                )
                .mx_4()
                .my_2(),
            );
            for (i, total) in counts.into_iter().enumerate() {
                list = list.child(
                    row()
                        .h_8()
                        .flex_none()
                        .px_4()
                        .gap_2()
                        .child(label(MARKS[i]).text_color(grade(i)).w_6())
                        .child(grades()[i])
                        .child(spacer())
                        .child(label(total.to_string())),
                )
            }
            list=list.child(dim(tr!("Знак плюс означает перевес белых, минус — чёрных. Единица примерно равна пешке. М означает мат.", "Positive favors White, negative favors Black. One unit is about a pawn. M means mate."),cx).mx_4().my_2())
        } else if n == 0 {
            list = if self.show_coach() {
                list.child(self.opening_plan(cx))
            } else {
                list.child(
                    dim(
                        tr!(
                            "Здесь появятся ходы партии.",
                            "Your moves will appear here."
                        ),
                        cx,
                    )
                    .p_4(),
                )
            };
        } else {
            list = list.track_scroll(&self.scroll);
            if !compact
                && self.show_coach()
                && !self.analysis
                && self.index <= 20
                && let Some((name, idea)) = opening(&self.game, self.index)
            {
                block = block.child(
                    row().px_3().h_11().flex_none().child(
                        btn("opening", name, Action::Opening, cx)
                            .ghost()
                            .icon(icon("book-open"))
                            .w_full()
                            .h_9()
                            .justify_start()
                            .text_color(cx.theme().muted_foreground)
                            .child(spacer())
                            .child(icon(if self.book_open {
                                "down"
                            } else {
                                "chevron-right"
                            })),
                    ),
                );
                if self.book_open {
                    list = list.child(
                        dim(idea, cx)
                            .px_4()
                            .py_3()
                            .line_height(rems(1.25))
                            .flex_none()
                            .border_b_1()
                            .border_color(cx.theme().border),
                    );
                }
            }
            for k in 0..n.div_ceil(2) {
                let mut moves = row()
                    .flex_none()
                    .gap_1()
                    .px_3()
                    .h_10()
                    .when(k % 2 == 1, |r| r.bg(cx.theme().muted.opacity(0.45)))
                    .child(dim(format!("{}.", k + 1), cx).w_8());
                for i in [k * 2 + 1, k * 2 + 2] {
                    if let Some(f) = self.game.frames.get(i) {
                        let mut button = btn(("ply", i), f.san.clone(), Action::Review(i), cx)
                            .ghost()
                            .selected(i == self.index)
                            .when(i == self.index, |v| v.text_color(cx.theme().primary))
                            .flex_1();
                        if self.show_coach()
                            && let Some(g) = self.game.grade(i)
                        {
                            button = button.child(label(MARKS[g]).text_color(grade(g)))
                        }
                        moves = moves.child(button);
                    } else {
                        moves = moves.child(spacer())
                    }
                }
                list = list.child(moves)
            }
        }
        let mut nav = row()
            .flex_none()
            .px_3()
            .h(px(56.))
            .border_t_1()
            .border_color(cx.theme().border)
            .justify_between();
        for (id, path, tip, to) in [
            ("first", "chevrons-left", tr!("В начало", "Start"), 0),
            (
                "prev",
                "chevron-left",
                tr!("Назад  Ctrl+←", "Back  Ctrl+←"),
                self.index.saturating_sub(1),
            ),
            (
                "next",
                "chevron-right",
                tr!("Вперёд  Ctrl+→", "Forward  Ctrl+→"),
                (self.index + 1).min(n),
            ),
            ("end", "chevrons-right", tr!("В конец", "End"), n),
        ] {
            if id == "next" {
                nav = nav.child(
                    label(format!("{} / {}", self.index, n))
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .mx_3(),
                );
            }
            nav = nav.child(
                tool(id, path, tip, Action::Review(to), cx)
                    .h_10()
                    .when(id == "prev" || id == "next", |b| b.mx_1().large())
                    .disabled(to == self.index)
                    .flex_1(),
            )
        }
        block.child(list).child(nav)
    }
    fn analysis(&self, cx: &mut Context<Self>) -> Div {
        let f = self.frame();
        let mut lines = col().p_3().gap_1().flex_none();
        if f.lines.is_empty() {
            return lines.child(dim(
                if self.busy {
                    tr!("Считаю варианты…", "Calculating lines…")
                } else {
                    tr!("Партия завершена", "Game over")
                },
                cx,
            ));
        }
        lines = lines.child(
            row()
                .justify_between()
                .child(label(tr!("Варианты Stockfish", "Stockfish lines")))
                .child(dim(
                    tr_format!("Глубина {}", "Depth {}", f.lines[0].depth),
                    cx,
                )),
        );
        for (i, l) in f.lines.iter().enumerate() {
            let s = score(if f.pos.turn().is_white() {
                l.score
            } else {
                -l.score
            });
            lines = lines.child(
                btn(
                    ("line", i),
                    format!("{s}     {}", l.san(&f.pos, 4)),
                    Action::Line(i),
                    cx,
                )
                .ghost()
                .small()
                .selected(i == self.variation),
            )
        }
        lines
    }
    fn sidebar(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        if let Some(l) = &self.lesson {
            return self.lesson_panel(l, cx);
        }
        if !self.promotion.is_empty() {
            return self.promote(cx);
        }
        if self.panel != Panel::Play {
            return self.options(compact, cx);
        }
        let mut area = panel(cx).h_full().overflow_hidden();
        if self.show_coach() {
            if !self.analysis || self.index > 0 || self.error.is_some() {
                area = area.child(self.coach(cx));
            }
        } else if let Some(message) = &self.error {
            area = area.child(dim(message.clone(), cx).p_3()).child(btn(
                "retry",
                tr!("Повторить", "Retry"),
                Action::Retry,
                cx,
            ));
        } else if let Some(note) = &self.castle_note {
            area = area.child(dim(note.clone(), cx).p_3());
        } else if self.live()
            && let Some(result) = self.game.result()
        {
            area = area.child(label(result).p_4().text_color(cx.theme().primary));
        }
        if let Some(n) = self.puzzle {
            let mut tasks = col().id("tasks").overflow_y_scroll().min_h_0().flex_1();
            for (i, (name, _)) in puzzles().iter().enumerate() {
                tasks = tasks.child(
                    btn(
                        ("puzzle", i),
                        format!("{}.  {name}", i + 1),
                        Action::Puzzle(i),
                        cx,
                    )
                    .icon(icon(if self.library.solved.contains(&i) {
                        "circle-check"
                    } else {
                        "target"
                    }))
                    .ghost()
                    .selected(i == n)
                    .flex_none(),
                )
            }
            return area
                .child(
                    panel(cx)
                        .flex_1()
                        .min_h_0()
                        .p_4()
                        .gap_3()
                        .child(
                            row()
                                .justify_between()
                                .child(label(tr!("Мат в один ход", "Mate in one")).text_lg())
                                .child(dim(
                                    tr_format!(
                                        "{} из {}",
                                        "{} of {}",
                                        self.library.solved.len(),
                                        puzzles().len()
                                    ),
                                    cx,
                                )),
                        )
                        .child(tasks),
                )
                .child(
                    btn(
                        "to-game",
                        tr!("Вернуться к партии", "Return to game"),
                        Action::Live,
                        cx,
                    )
                    .large(),
                );
        }
        if self.analysis {
            area = area.child(self.analysis(cx))
        }
        area = area.child(self.move_list(compact, cx));
        let actions = if self.analysis {
            row()
                .gap_2()
                .child(
                    btn(
                        "branch",
                        tr!("Играть отсюда", "Play from here"),
                        Action::Branch,
                        cx,
                    )
                    .primary()
                    .icon(icon("play"))
                    .large()
                    .h_10()
                    .flex_1()
                    .disabled(self.visible().ending.is_some()),
                )
                .child(
                    btn("return", tr!("К партии", "Back to game"), Action::Live, cx)
                        .large()
                        .h_10(),
                )
        } else {
            self.game_controls(cx)
        };
        area.child(actions.flex_none().mx_3().mb_3())
    }
}

impl Gambit {
    fn promote(&self, cx: &mut Context<Self>) -> Div {
        let mut pane = panel(cx)
            .p_5()
            .gap_3()
            .child(label(tr!("Превращение пешки", "Pawn promotion")).text_xl());
        for &m in &self.promotion {
            let role = m.promotion().unwrap();
            let picture = asset(Piece {
                role,
                color: self.frame().pos.turn(),
            });
            pane = pane.child(
                btn(
                    ("promote", role as usize),
                    piece(role),
                    Action::Promote(m),
                    cx,
                )
                .large()
                .child(img(picture).size_8()),
            )
        }
        pane.child(btn("cancel", tr!("Отмена", "Cancel"), Action::Cancel, cx).ghost())
    }
    fn languages(&self, cx: &mut Context<Self>) -> Div {
        row()
            .gap_2()
            .child(
                btn("lang-ru", "Русский", Action::English(false), cx)
                    .flex_1()
                    .h_9()
                    .selected(!self.library.english),
            )
            .child(
                btn("lang-en", "English", Action::English(true), cx)
                    .flex_1()
                    .h_9()
                    .selected(self.library.english),
            )
    }
    fn options(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        if self.panel == Panel::Profile {
            return self.profile(cx);
        }
        if self.panel == Panel::Report {
            return self.report(cx);
        }
        let title = match self.panel {
            Panel::Guide => tr!("Как играть", "Getting started"),
            Panel::Difficulty => tr!("Соперник и тренер", "Opponent and coach"),
            Panel::Setup => tr!("Новая партия", "New game"),
            Panel::Engine => tr!("Движок", "Engine"),
            Panel::Updates => tr!("Обновления", "Updates"),
            Panel::Settings => tr!("Настройки", "Settings"),
            Panel::History => tr!("История партий", "Game history"),
            Panel::Resign => tr!("Сдать партию?", "Resign game?"),
            Panel::Draw => tr!("Предложить ничью", "Offer a draw"),
            _ => unreachable!(),
        };
        let mut pane = panel(cx).size_full().gap_3().p_4().child(
            row()
                .justify_between()
                .child(label(title).text_xl())
                .child(tool(
                    "dismiss",
                    "x",
                    tr!("Закрыть  Esc", "Close  Esc"),
                    Action::Cancel,
                    cx,
                )),
        );
        match self.panel {
            Panel::Setup => {
                pane = pane.when(compact, |v| v.gap_2());
                let d = &self.draft;
                pane = pane.when(!compact, |p| p.child(label(tr!("Соперник", "Opponent")))).child(
                    row()
                        .gap_2()
                        .child(
                            choice(
                                btn("stockfish", tr!("Компьютер", "Computer"), Action::Two(false), cx),
                                !d.two,
                                compact,
                                cx,
                            )
                            .flex_1(),
                        )
                        .child(
                            choice(
                                btn("friend", tr!("Второй игрок", "Local player"), Action::Two(true), cx),
                                d.two,
                                compact,
                                cx,
                            )
                            .flex_1(),
                        ),
                );
                if !d.two {
                    pane = pane.child(self.coach_picker(compact, cx)).child(self.level_picker(compact, cx))
                }
                pane = pane
                    .child(label(if d.two {
                        tr!("Снизу на доске", "Bottom of board")
                    } else {
                        tr!("Ваш цвет", "Your color")
                    }))
                    .child({
                        let mut colors = row().gap_2();
                        for (id, name, black, asset) in [
                            ("white", tr!("Белые", "White"), Some(false), "wp.svg"),
                            ("random", tr!("Случайный", "Random"), None, "shuffle.svg"),
                            ("black", tr!("Чёрные", "Black"), Some(true), "bp.svg"),
                        ] {
                            let active = if self.random_side {
                                black.is_none()
                            } else {
                                black == Some(d.black)
                            };
                            let button = btn(id, name, Action::Color(black), cx)
                                .flex_1()
                                .px_1()
                                .h(px(if compact { 36. } else { 48. }))
                                .selected(active)
                                .when(active, |b| {
                                    b.border_1()
                                        .border_color(cx.theme().primary.opacity(0.75))
                                        .bg(cx.theme().primary.opacity(0.10))
                                        .text_color(cx.theme().primary)
                                })
                                .when(black.is_some(), |b| b.child(img(asset).size_5()))
                                .when(black.is_none(), |b| {
                                    b.icon(icon("shuffle")).tooltip(
                                        tr!("Равные шансы. Цвет определяется при старте каждой партии.", "Equal chances. Your color is chosen at the start of each game."),
                                    )
                                });
                            colors = colors.child(button);
                        }
                        colors
                    })
                    .when(self.random_side && !compact && d.level!=ELO, |p| {
                        p.child(dim(
                            tr!("Цвет определяется заново при каждом старте. Шансы 50 на 50.", "Your color is chosen at random each game. Equal chances for either side."),
                            cx,
                        ))
                    })
                    .child(spacer())
                    .child(dim(
                        if compact && !d.two && d.level==ELO && d.rating()<1320 { tr!("≈ Учебная имитация до 1320 Эло.","≈ Simulated below 1320 Elo.") } else if self.library.current.moves.is_empty() && d.two {
                            tr!("Белые всегда ходят первыми.", "White always moves first.")
                        } else if self.library.current.moves.is_empty() {
                            tr!("Можно изменить уровень во время игры.", "You can change the level during play.")
                        } else {
                            tr!("Текущая партия сохранится в истории.", "Your current game will be saved in history.")
                        },
                        cx,
                    ))
                    .child(
                        btn("start", tr!("Начать партию", "Start game"), Action::Start, cx)
                            .large()
                            .primary()
                            .icon(icon("play")),
                    )
            }
            Panel::Difficulty => pane = pane
                .child(self.coach_picker(compact, cx))
                .child(self.level_picker(compact, cx))
                .child(spacer())
                .child(dim(
                    tr!("Сила изменится со следующего ответа компьютера. Партия и оценки сохранятся.", "The new level takes effect on the next computer move. The game and scores are preserved."),
                    cx,
                ))
                .child(
                    btn("apply-level", tr!("Применить", "Apply"), Action::ApplyLevel, cx)
                        .primary()
                        .large(),
                ),
            Panel::History => {
                let mut stack = col()
                    .id("history-list")
                    .gap_2()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll();
                if self.library.past.is_empty() {
                    stack=stack.child(dim(tr!("Здесь сохраняются предыдущие партии. Вы сможете продолжить их или разобрать ходы.", "Past games will appear here. Resume play or review your moves."),cx))
                }
                for (i, g) in self.library.past.iter().enumerate() {
                    stack = stack.child(
                        btn(
                            ("saved", self.library.past.len() - i),
                            tr_format!("№{}   {}    ·    {} ход.", "#{}   {}    ·    {} moves",
                                self.library.past.len() - i,
                                g.label(),
                                g.moves.len().div_ceil(2)
                            ),
                            Action::Resume(i),
                            cx,
                        )
                        .large()
                        .flex_none(),
                    )
                }
                pane = pane.child(label(tr!("Открыть партию", "Open game"))).child(stack).child(btn(
                    "resume",
                    tr!("К текущей партии", "Current game"),
                    Action::Live,
                    cx,
                ))
            }
            Panel::Draw => {
                let g = &self.game;
                let half = g.last().pos.halfmoves().min(100);
                let tb = self.table.as_ref();
                let accept = g.accepts_draw(tb);
                let status = if g.settings.two {
                    tr!("Оба игрока согласны на ничью?", "Do both players agree to a draw?")
                } else if accept {
                    tr!("Компьютер согласен на ничью.", "The computer accepts the draw.")
                } else if tb.is_some() {
                    tr!("Компьютер отклоняет предложение.", "The computer declines the offer.")
                } else {
                    tr!("Компьютер пока не готов к ничьей.", "The computer is not ready to draw yet.")
                };
                pane=pane.child(label(status).text_color(cx.theme().primary))
                    .when_some(tb.filter(|_| self.show_coach()), |p,t|p.child(label(format!("Syzygy  ·  {}",t.label())).text_sm())
                      .child(dim(t.advice(&g.last().pos,false),cx)))
                    .when(tb.is_none()&&!g.settings.two, |p|p.child(dim(tr!("Вне таблиц бот принимает ничью после 20 полных ходов при устойчиво равной оценке и без недавних взятий или ходов пешками.", "Outside the tables, the bot accepts after 20 full moves with a stable, even score and no recent captures or pawn moves."),cx)))
                    .child(col().p_3().rounded_lg().gap_2().bg(cx.theme().muted)
                    .child(label(tr!("Правило 50 ходов", "50-move rule")))
                    .child(dim(tr_format!("Осталось полуходов — {} из 100", "Half-moves left — {} of 100",100-half),cx))
                    .child(div().h_1().rounded_full().bg(cx.theme().border)
                        .child(div().h_full().rounded_full().bg(cx.theme().primary).w(relative(half as f32/100.))))
                    .child(dim(tr!("Полуход — ход одной стороны. Взятие или ход пешкой обнуляет счётчик.", "A half-move is one player’s turn. Captures and pawn moves reset the counter."),cx))
                    .child(label(tr_format!("Повторение позиции  ·  {} / 3", "Position occurrences  ·  {} / 3",g.occurrences())).text_sm()))
                    .child(spacer())
                    .child(row().gap_2().child(btn("draw-back",tr!("Продолжить", "Continue"),Action::Cancel,cx).h_11().flex_1())
                        .when(accept,|r|r.child(btn("agree-draw",tr!("Завершить вничью", "Agree to draw"),Action::AgreeDraw,cx).primary().h_11().flex_1())));
            }
            Panel::Resign => {
                pane = pane
                    .child(tr!("Победа будет засчитана сопернику. Вы сможете разобрать партию.", "Your opponent will win. You can still review the game."))
                    .child(
                        row()
                            .gap_2()
                            .child(btn("cancel", tr!("Отмена", "Cancel"), Action::Cancel, cx).h_10().flex_1())
                            .child(
                                btn("surrender", tr!("Сдаться", "Resign"), Action::ConfirmResign, cx)
                                    .danger()
                                    .flex_1(),
                            ),
                    )
            }
            Panel::Guide => {
                pane = pane.child(self.languages(cx)).when(compact, |p| p.gap_2());
                for (title, body) in [
                    (tr!("1    Сделайте ход", "1    Make a move"),tr!("Нажмите на пешку e2, затем на e4. Точки показывают доступные поля. В «Новой партии» можно сменить цвет и уровень.", "Click the pawn on e2, then e4. Dots show legal moves. Choose your side and difficulty in New game.")),
                    (tr!("2    Спросите тренера", "2    Ask your coach"),tr!("«Подсказка» объяснит план. «Показать ход» нарисует стрелку. После ошибки откройте сравнение и пройдите оба варианта.", "Hint explains the idea. Show move draws an arrow. After a mistake, open the comparison and step through both lines.")),
                    (tr!("3    Разберите партию", "3    Review your game"),tr!("Нажмите ход в списке, чтобы вернуться к позиции. В «Статистике» можно повторить ошибки. В «Задачах» найдите мат в один ход.", "Select a move to revisit a position. Practice your mistakes in Statistics or find mate in one in Puzzles.")),
                ] {
                    pane = pane.child(col().gap_1().child(label(title).text_color(cx.theme().primary)).child(dim(body,cx)));
                }
                pane = pane.child(spacer()).child(btn("guide-play",tr!("К доске", "Back to board"),Action::Cancel,cx).primary().h_11());
            }
            Panel::Engine=>pane=pane.child(self.engine_options(compact,cx)),
            Panel::Updates=>pane=pane.child(self.update_options(cx)),
            Panel::Settings => {
                pane = pane.child(self.languages(cx))
                    .child(row().gap_2()
                        .child(btn("engine-options",tr!("Движок","Engine"),Action::Panel(Panel::Engine),cx).icon(icon("brain-circuit")).h_9().flex_1())
                        .child(btn("updates",tr!("Обновления","Updates"),Action::Panel(Panel::Updates),cx).h_9().flex_1().selected(self.update.available())))
                    .child(btn("guide", tr!("Как играть", "Getting started"), Action::Panel(Panel::Guide), cx).icon(icon("circle-help")).h_9())
                    .child(
                        btn(
                            "profiles",
                            tr!("Мой профиль и тренер", "Player and coach"),
                            Action::Panel(Panel::Profile),
                            cx,
                        )
                        .icon(icon("graduation-cap"))
                        .h_10(),
                    )
                    .child(label(tr!("Цвет доски", "Board colors")));
                let mut palettes = row().gap_2();
                for (i, name) in [tr!("Океан", "Ocean"), tr!("Шалфей", "Sage"), tr!("Орех", "Walnut")].into_iter().enumerate()
                {
                    let [a, b] = board(i);
                    palettes = palettes.child(
                        btn(("style", i), name, Action::Palette(i), cx)
                            .flex_1()
                            .px_1()
                            .selected(i == self.library.palette)
                            .child(
                                row()
                                    .rounded_sm()
                                    .overflow_hidden()
                                    .child(div().size_3().bg(a))
                                    .child(div().size_3().bg(b)),
                            ),
                    );
                }
                pane = pane.child(palettes);
                pane=pane.gap_2().child(label(tr!("Помощь при игре", "Playing aids")))
                    .child(btn("motion",tr!("Плавные ходы", "Animations"),Action::Motion,cx).selected(!self.library.motion_off).when(!self.library.motion_off,|b|b.icon(icon("check"))))
                    .child(btn("dots",tr!("Возможные ходы", "Legal moves"),Action::Dots,cx).selected(!self.library.hide_dots).when(!self.library.hide_dots,|b|b.icon(icon("check"))))
                    .child(btn("eval",tr!("Оценка позиции", "Evaluation"),Action::Eval,cx).selected(!self.library.hide_eval).when(!self.library.hide_eval,|b|b.icon(icon("check"))))
                    .when(!compact, |v| v.child(label(tr!("Управление", "Controls"))).child(dim(tr!("Стрелки и Enter — выбрать поле. H — подсказка, F — переворот, Ctrl+Z — отмена. Ctrl+← и Ctrl+→ — просмотр партии.", "Use arrows and Enter to select a square. H for hints, F to flip, Ctrl+Z to undo. Ctrl+← and Ctrl+→ to review."),cx)))
                    .when(!compact, |p|p.child(spacer()).child(dim(concat!("Gambit   ·   ",env!("CARGO_PKG_VERSION"),"   ·   Stockfish 19"),cx)))
            }
            _ => (),
        }
        pane
    }
}

fn opening(game: &Game, index: usize) -> Option<(&'static str, &'static str)> {
    let moves: Vec<_> = game
        .frames
        .iter()
        .skip(1)
        .take(index.min(5))
        .map(|f| f.san.as_str())
        .collect();
    Some(match moves.as_slice() {
        ["e4", "e5", "Nf3", "Nc6", "Bb5"] => (
            tr!("Испанская партия", "Ruy Lopez"),
            tr!(
                "Слон атакует коня на c6, который защищает пешку e5. Белые усиливают давление на центр.",
                "The bishop attacks the knight on c6 that guards e5. White increases pressure on the center."
            ),
        ),
        ["e4", "e5", "Nf3", "Nc6", "Bc4"] => (
            tr!("Итальянская партия", "Italian Game"),
            tr!(
                "Слон на c4 смотрит на f7. В начале партии эту пешку защищает только король.",
                "The bishop on c4 eyes f7. At first only the king guards this pawn."
            ),
        ),
        ["e4", "e5", "Nf3", "Nc6", "d4"] => (
            tr!("Шотландская партия", "Scotch Game"),
            tr!(
                "Прорыв d4 сразу ставит вопрос о размене центральных пешек и открывает путь слону c1.",
                "The d4 break invites a central pawn exchange and opens a path for the bishop on c1."
            ),
        ),
        ["e4", "e5", "Nf3", "Nf6", ..] => (
            tr!("Русская партия", "Petrov’s Defense"),
            tr!(
                "Чёрные отвечают на атаку пешки e5 встречным нападением на e4.",
                "Black counters White’s attack on e5 by attacking e4."
            ),
        ),
        ["e4", "e5", "f4", ..] => (
            tr!("Королевский гамбит", "King’s Gambit"),
            tr!(
                "Белые предлагают пешку f ради центра и открытой линии для ладьи. Цена такого плана — ослабление короля.",
                "White offers the f-pawn for central control and an open rook file, at the cost of king safety."
            ),
        ),
        ["e4", "e5", ..] => (
            tr!("Открытая игра", "Open Game"),
            tr!(
                "Пешки на e4 и e5 остановили друг друга. Обе стороны открыли диагонали для слонов и ферзей.",
                "The pawns on e4 and e5 block each other. Both sides have opened diagonals for bishops and queens."
            ),
        ),
        ["e4", "e6", ..] => (
            tr!("Французская защита", "French Defense"),
            tr!(
                "Пешка e6 поддерживает продвижение d5. Так чёрные готовят удар по центру, но ограничивают слона c8.",
                "The pawn on e6 supports d5. Black prepares to challenge the center but restricts the c8 bishop."
            ),
        ),
        ["e4", "c5", ..] => (
            tr!("Сицилианская защита", "Sicilian Defense"),
            tr!(
                "Пешка c5 контролирует d4 с фланга. При размене на d4 чёрные могут получить полуоткрытую линию c.",
                "The c5 pawn controls d4 from the flank. A trade on d4 may give Black a half-open c-file."
            ),
        ),
        ["e4", "c6", ..] => (
            tr!("Защита Каро-Канн", "Caro-Kann Defense"),
            tr!(
                "Пешка c6 поддерживает продвижение d5 и оставляет открытой диагональ слона c8.",
                "The c6 pawn supports d5 while leaving the c8 bishop’s diagonal open."
            ),
        ),
        ["e4", "d5", ..] => (
            tr!("Скандинавская защита", "Scandinavian Defense"),
            tr!(
                "Чёрные сразу давят на e4. Если ферзь выйдет за пешкой на d5, белые смогут развить коня с нападением на ферзя.",
                "Black attacks e4 immediately. If the queen recaptures on d5, White can develop a knight with tempo."
            ),
        ),
        ["d4", "d5", "c4", ..] => (
            tr!("Ферзевый гамбит", "Queen’s Gambit"),
            tr!(
                "Белые предлагают фланговую пешку, чтобы отвлечь пешку d5 от центра.",
                "White offers a flank pawn to draw the d5 pawn away from the center."
            ),
        ),
        ["d4", "d5", ..] => (
            tr!("Закрытая игра", "Closed Game"),
            tr!(
                "Обе стороны заняли центр пешками d. Белые контролируют e5, чёрные — e4.",
                "Both sides occupy the center with d-pawns. White controls e5 and Black controls e4."
            ),
        ),
        ["c4", ..] => (
            tr!("Английское начало", "English Opening"),
            tr!(
                "Белые контролируют d5 с фланга и пока сохраняют выбор, как расположить центральные пешки.",
                "White controls d5 from the flank and keeps the central pawn structure flexible."
            ),
        ),
        ["e4"] => (
            tr!("Дебют королевской пешки", "King’s Pawn Opening"),
            tr!(
                "Ход e4 открывает диагонали слона f1 и ферзя d1.",
                "The move e4 opens diagonals for the bishop on f1 and the queen on d1."
            ),
        ),
        ["d4"] => (
            tr!("Дебют ферзевой пешки", "Queen’s Pawn Opening"),
            tr!(
                "Ход d4 открывает путь слону c1 и берёт под контроль поле e5.",
                "The move d4 frees the bishop on c1 and controls e5."
            ),
        ),
        _ => return None,
    })
}
