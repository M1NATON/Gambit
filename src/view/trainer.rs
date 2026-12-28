use super::*;
use crate::lesson::Lesson;
use gpui_kit::{AnimationExt, component::scroll::ScrollableElement};

impl Gambit {
    pub(super) fn coach_picker(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let mut picker = row().gap_2();
        for (off, id, label) in [
            (false, "with-coach", tr!("С тренером", "With coach")),
            (true, "no-coach", tr!("Без тренера", "No coach")),
        ] {
            picker = picker.child(
                choice(
                    btn(id, label, Action::CoachOff(off), cx),
                    self.draft.coach_off == off,
                    compact,
                    cx,
                )
                .flex_1(),
            );
        }
        picker
    }
    pub(super) fn level_picker(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let d = &self.draft;
        let mut picker = col()
            .gap_2()
            .when(self.panel == Panel::Setup && !compact, |p| {
                p.child(label(tr!("Сила соперника", "Opponent strength")))
            });
        for pair in [0, 2] {
            let mut r = row().gap_2();
            for i in [pair, pair + 1] {
                r = r.child(
                    choice(
                        btn(("level", i), levels()[i], Action::Level(i), cx),
                        d.level == i,
                        compact,
                        cx,
                    )
                    .flex_1(),
                )
            }
            picker = picker.child(r)
        }
        let desc = match d.level {
            0 => tr!(
                "Часто упускает угрозы. Удобно учиться брать незащищённые фигуры.",
                "Often misses threats. Practice capturing undefended pieces."
            ),
            1 => tr!(
                "Сочетает сильные ходы с ошибками. Проверяйте ответы соперника.",
                "Mixes strong moves with mistakes. Look for your opponent’s replies."
            ),
            2 => tr!(
                "Обычно играет точно. Ищите тактические возможности и защищайте короля.",
                "Usually plays accurately. Look for tactics and protect your king."
            ),
            3 => tr!(
                "Выбирает первый вариант движка и дольше рассчитывает продолжения.",
                "Takes more time to calculate and plays the engine’s top choice."
            ),
            _ => tr!(
                "Каждые 3 самостоятельных хода бот подстраивается под качество вашей игры.",
                "Every 3 independent moves, the bot adjusts to your play."
            ),
        };
        let picker = picker.child(
            row()
                .gap_2()
                .child(
                    choice(
                        btn(
                            ("level", AUTO),
                            tr!("Адаптивный", "Adaptive"),
                            Action::Level(AUTO),
                            cx,
                        )
                        .icon(icon("brain-circuit")),
                        d.level == AUTO,
                        compact,
                        cx,
                    )
                    .flex_1(),
                )
                .child(
                    choice(
                        btn("elo", tr!("По Эло", "By Elo"), Action::Level(ELO), cx)
                            .icon(icon("target")),
                        d.level == ELO,
                        compact,
                        cx,
                    )
                    .flex_1(),
                ),
        );
        if d.level == ELO {
            let n = d.rating();
            let i = RATINGS.iter().position(|v| *v == n).unwrap();
            let mut r = row().gap_1();
            for (id, delta) in [
                ("elo-fast-down", -5),
                ("elo-down", -1),
                ("elo-up", 1),
                ("elo-fast-up", 5),
            ] {
                if delta == 1 {
                    r = r.child(
                        row()
                            .flex_1()
                            .justify_center()
                            .child(label(d.level_name()).text_color(cx.theme().primary)),
                    );
                }
                let index = i.saturating_add_signed(delta).min(RATINGS.len() - 1);
                let arrow = match delta {
                    -5 => "chevrons-left",
                    -1 => "chevron-left",
                    1 => "chevron-right",
                    _ => "chevrons-right",
                };
                r = r.child(
                    btn(id, "", Action::Rating(RATINGS[index]), cx)
                        .icon(icon(arrow))
                        .size_8()
                        .disabled(index == i),
                );
            }
            return picker.child(r).when(!compact || self.panel==Panel::Difficulty,|p|p.child(dim(if n<1320 {tr!("Учебная имитация до 1320 Эло. Рейтинг приблизительный.","Simulated below 1320 Elo. Approximate strength.")}else{tr!("Цель Stockfish от 1320 до 3190. Сила зависит от времени на ход.","Stockfish target from 1320 to 3190. Strength depends on time per move.")},cx)));
        }
        let picker = picker.child(dim(desc, cx).line_height(rems(1.15)));
        if self.panel != Panel::Difficulty || compact {
            return picker;
        }
        let stats = self.game.performance();
        let level = if d.level == AUTO {
            stats.adapt(if self.game.settings.level == AUTO {
                self.game.settings.initial_level
            } else {
                1
            })
        } else {
            d.level
        };
        let mut scale = row().gap_1();
        for i in 0..4 {
            scale = scale.child(div().flex_1().h_1().rounded_full().bg(if i <= level {
                cx.theme().primary
            } else {
                cx.theme().border
            }))
        }
        let mut card = col()
            .mt_2()
            .rounded_lg()
            .p_3()
            .gap_2()
            .bg(cx.theme().muted)
            .child(
                row()
                    .gap_2()
                    .child(icon("chart-no-axes-combined").text_color(cx.theme().primary))
                    .child(label(tr!("Уровень бота", "Bot level")).text_sm())
                    .child(spacer())
                    .child(
                        label(levels()[level])
                            .text_sm()
                            .text_color(cx.theme().primary),
                    ),
            )
            .child(scale);
        if d.level == AUTO {
            let n = stats.grades.len();
            card = card.child(dim(
                tr_format!(
                    "Самостоятельных решений — {n}. Следующая проверка после решения №{}.",
                    "Independent decisions — {n}. Next review after move #{}.",
                    n + 3 - n % 3
                ),
                cx,
            ))
        } else {
            card = card.child(dim(
                tr!(
                    "Уровень останется таким до конца партии, если вы сами его не измените.",
                    "The level stays the same for this game unless you change it."
                ),
                cx,
            ))
        }
        picker.child(card)
    }

    pub(super) fn lesson_panel(&self, l: &Lesson, cx: &mut Context<Self>) -> Div {
        let side_name = side(l.first[0].pos.turn());
        let title = if l.comparison.is_some() {
            tr!("Сравнение ходов", "Compare moves")
        } else {
            tr!("План тренера", "Coach’s plan")
        };
        let subtitle = if let Some(c) = &l.comparison {
            format!(
                "{}. {}  ·  {}",
                c.ply.div_ceil(2),
                side_name,
                grades()[c.grade]
            )
        } else {
            tr_format!(
                "{}  ·  Возможное продолжение",
                "{}  ·  Sample continuation",
                side_name
            )
        };
        let mut pane = panel(cx).size_full().p_4().gap_2().child(
            row()
                .gap_3()
                .flex_none()
                .child(self.people.avatar(1).size_10().rounded_full())
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .child(label(title).text_lg())
                        .child(dim(subtitle, cx)),
                )
                .child(tool(
                    "close-lesson",
                    "x",
                    tr!("Закрыть  Esc", "Close  Esc"),
                    Action::Cancel,
                    cx,
                )),
        );
        let mut notes = col().flex_1().min_h_0().id(("lesson-text", l.choice));
        if let Some(c) = &l.comparison {
            let mut tabs = row().flex_none().gap_2();
            for (j, title) in c.titles.iter().enumerate() {
                tabs = tabs.child(
                    btn(("route", j), title.clone(), Action::Alternative(j), cx)
                        .selected(l.choice == j)
                        .flex_1()
                        .h_10()
                        .when(l.choice == j, |b| b.text_color(cx.theme().primary)),
                );
            }
            pane = pane.child(tabs);
            notes = notes.child(
                col()
                    .gap_1()
                    .flex_none()
                    .mb_2()
                    .rounded_lg()
                    .p_3()
                    .bg(cx.theme().muted)
                    .child(
                        row()
                            .gap_2()
                            .text_color(cx.theme().primary)
                            .child(icon("lightbulb").small())
                            .child(label(tr!("В чём разница", "What changes"))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .line_height(rems(1.27))
                            .child(c.contrast.clone()),
                    ),
            );
            let heading = if l.choice == 0 {
                tr!("Ход в партии", "Played move")
            } else if c.grade == 0 {
                tr!("Альтернатива", "Alternative")
            } else {
                tr!("План тренера", "Coach’s plan")
            };
            notes = notes.child(label(format!("{heading}  ·  {}", l.line()[1].san)).flex_none());
        }
        let line = l.line();
        if line.len() > 2 {
            notes = notes.child(
                dim(
                    tr!(
                        "Ответы соперника могут отличаться.",
                        "Your opponent may reply differently."
                    ),
                    cx,
                )
                .text_xs()
                .flex_none(),
            );
        }
        for step in l.plan() {
            let active = step.index == l.step;
            notes = notes.child(
                col()
                    .flex_none()
                    .mt_2()
                    .gap_1()
                    .child(
                        row().child(
                            btn(
                                ("plan-move", step.index),
                                step.label,
                                Action::Step(step.index),
                                cx,
                            )
                            .ghost()
                            .small()
                            .px_1()
                            .selected(active)
                            .text_color(cx.theme().primary)
                            .icon(icon("move-right")),
                        ),
                    )
                    .child(div().text_sm().line_height(rems(1.25)).child(step.reason)),
            );
        }
        if line.len() % 2 == 1
            && let Some(last) = line.last()
        {
            notes = notes.child(
                dim(
                    tr_format!("Ответ соперника — {}.", "Opponent’s reply — {}.", last.san),
                    cx,
                )
                .mt_2()
                .flex_none(),
            );
        }
        let mut actions = row().gap_1().flex_none();
        let end = l.line().len() - 1;
        actions = actions.child(
            tool(
                "lesson-back",
                "chevron-left",
                tr!("На шаг назад", "Step back"),
                Action::Step(l.step.saturating_sub(1)),
                cx,
            )
            .disabled(l.step == 0),
        );
        for (i, f) in l.line().iter().enumerate().skip(1) {
            actions = actions.child(
                btn(("step", i), f.san.clone(), Action::Step(i), cx)
                    .ghost()
                    .small()
                    .flex_1()
                    .selected(i == l.step),
            )
        }
        actions = actions.child(
            tool(
                "lesson-next",
                "chevron-right",
                tr!("Следующий ход", "Next move"),
                Action::Step(l.step + 1),
                cx,
            )
            .disabled(l.step == end),
        );
        pane.child(notes.overflow_y_scrollbar())
            .child(
                col()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .flex_none()
                    .child(actions)
                    .child(dim(l.step_note(), cx).line_height(rems(1.22))),
            )
            .child(
                row()
                    .gap_2()
                    .flex_none()
                    .child(
                        btn(
                            "back-compare",
                            tr!("Вернуться", "Return"),
                            Action::Cancel,
                            cx,
                        )
                        .h_10()
                        .icon(icon("undo-2"))
                        .flex_1(),
                    )
                    .when(self.paused, |r| {
                        r.child(
                            btn(
                                "lesson-retry",
                                tr!("Переиграть", "Replay"),
                                Action::Undo,
                                cx,
                            )
                            .h_10()
                            .primary()
                            .flex_1(),
                        )
                    })
                    .when(!self.paused, |r| {
                        r.child(
                            btn(
                                "lesson-first",
                                tr!("В начало", "Start"),
                                Action::Step(0),
                                cx,
                            )
                            .h_10()
                            .disabled(l.step == 0)
                            .flex_1(),
                        )
                    }),
            )
    }

    pub(super) fn report(&self, cx: &mut Context<Self>) -> Div {
        let stats = self.game.performance();
        let mut pane = panel(cx)
            .size_full()
            .gap_3()
            .p_4()
            .child(
                row()
                    .flex_none()
                    .gap_2()
                    .child(icon("chart-no-axes-combined").text_color(cx.theme().primary))
                    .child(label(tr!("Итоги партии", "Game summary")).text_xl())
                    .child(spacer())
                    .child(tool(
                        "dismiss-results",
                        "x",
                        tr!("К доске", "Back to board"),
                        Action::Cancel,
                        cx,
                    )),
            )
            .child(
                label(self.game.result().unwrap_or_default())
                    .text_color(cx.theme().primary)
                    .flex_none(),
            );
        let mut body = col().min_h_0().flex_1().id("report");
        if self.game.settings.two {
            body=body.child(dim(tr!("В партии за одной доской оценка Эло отключена. Ходы обоих игроков доступны в разборе.", "Elo is disabled for local two-player games. Review moves by either player."),cx));
        } else {
            let mut hero = col()
                .flex_none()
                .p_4()
                .rounded_lg()
                .gap_2()
                .bg(cx.theme().muted)
                .child(label(tr!("Примерный уровень игры", "Estimated playing level")).text_sm());
            if let Some((lo, hi)) = stats.estimate() {
                hero = hero
                    .child(
                        label(tr_format!("{lo}–{hi} Эло", "{lo}–{hi} Elo"))
                            .text_2xl()
                            .text_color(cx.theme().primary),
                    )
                    .child(dim(
                        if stats.grades.len() < 10 {
                            tr!(
                                "Слишком мало ходов для уверенной оценки.",
                                "Too few moves for a reliable estimate."
                            )
                        } else {
                            tr!(
                                "Учебный ориентир по качеству решений за эту партию.",
                                "A training estimate based on your decisions this game."
                            )
                        },
                        cx,
                    ))
                    .child(
                        row()
                            .gap_2()
                            .child(label(tr_format!(
                                "Качество  {}%",
                                "Quality  {}%",
                                stats.quality_pct()
                            )))
                            .child(spacer())
                            .child(dim(
                                tr_format!("Ходов  {}", "Moves  {}", stats.grades.len()),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .w_full()
                            .h_1()
                            .bg(cx.theme().border)
                            .rounded_full()
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(cx.theme().success)
                                    .w(relative(stats.quality_pct() as f32 / 100.)),
                            ),
                    )
            } else {
                hero = hero
                    .child(label(tr!("Недостаточно данных", "Not enough data")))
                    .child(dim(
                        tr!(
                            "Для оценки нужны самостоятельные решения в новых позициях.",
                            "Play unassisted moves in new positions to get an estimate."
                        ),
                        cx,
                    ))
            }
            let excluded = stats.assisted + stats.forced + stats.earlier;
            body = body.child(hero);
            if excluded > 0 {
                let info = tr_format!(
                    "Исключено из оценки — {excluded}. С подсказкой или повторно — {}, вынужденных — {}, до начала оценки — {}.",
                    "Excluded — {excluded}. Hints or retries — {}, forced — {}, before tracking — {}.",
                    stats.assisted,
                    stats.forced,
                    stats.earlier
                );
                body = body.child(dim(info, cx).mt_2().flex_none())
            }
            body = body.child(
                dim(
                    tr!(
                        "Локальная оценка по ходам, без калибровки по реальным рейтингам.",
                        "Local estimate based on moves. Uncalibrated against real ratings."
                    ),
                    cx,
                )
                .mt_2()
                .flex_none(),
            );
            if self.game.settings.level == AUTO {
                let base = self.game.settings.initial_level;
                let now = self.game.strength();
                let text = if base == now {
                    tr_format!("Авто  ·  {}", "Auto  ·  {}", levels()[now])
                } else {
                    tr_format!(
                        "Авто  ·  {} → {}",
                        "Auto  ·  {} → {}",
                        levels()[base],
                        levels()[now]
                    )
                };
                body = body.child(label(text).text_sm().mt_3().flex_none());
            }
            if stats.critical.is_empty() && (!stats.grades.is_empty() || excluded > 0) {
                body = body.child(
                    dim(
                        tr!(
                            "В оценённых ходах серьёзных ошибок не найдено.",
                            "No major mistakes found in the evaluated moves."
                        ),
                        cx,
                    )
                    .mt_3(),
                )
            } else if !stats.critical.is_empty() {
                body = body.child(
                    label(tr!("Что стоит разобрать", "Moves to review"))
                        .mt_3()
                        .mb_2()
                        .flex_none(),
                );
                for i in stats.critical.iter().copied() {
                    let g = self.game.grade(i).unwrap();
                    body = body.child(
                        btn(
                            ("critical", i),
                            format!(
                                "{}. {}   ·   {}",
                                i.div_ceil(2),
                                self.game.frames[i].san,
                                grades()[g]
                            ),
                            Action::Compare(i),
                            cx,
                        )
                        .ghost()
                        .text_color(grade(g))
                        .icon(icon("scan-eye"))
                        .flex_none(),
                    )
                }
            }
        }
        let body = body.overflow_y_scrollbar();
        if self.library.motion_off || cx.reduce_motion() {
            pane = pane.child(body)
        } else {
            pane = pane.child(body.with_animation(
                "results-entry",
                Animation::new(std::time::Duration::from_millis(180)).with_easing(motion::enter),
                |v, p| v.opacity(0.55 + 0.45 * p),
            ))
        }
        pane.child(
            row()
                .gap_2()
                .flex_none()
                .child(
                    btn(
                        "report-analyze",
                        tr!("Разбор", "Review"),
                        Action::Analyze,
                        cx,
                    )
                    .h_10()
                    .icon(icon("chart-no-axes-combined"))
                    .flex_1(),
                )
                .child(
                    btn(
                        "report-new",
                        tr!("Новая партия…", "New game…"),
                        Action::Panel(Panel::Setup),
                        cx,
                    )
                    .primary()
                    .h_10()
                    .flex_1(),
                ),
        )
    }

    pub(super) fn opening_plan(&self, cx: &mut Context<Self>) -> Div {
        let mut guide = col().w_full().flex_none().p_4().gap_3().child(
            row()
                .gap_2()
                .child(icon("target").text_color(cx.theme().primary))
                .child(label(tr!("План на дебют", "Opening plan")).text_lg()),
        );
        for (img_path, title, detail) in [
            (
                "wp.svg",
                tr!("Займите центр", "Take the center"),
                tr!(
                    "Начните с пешки e или d, чтобы открыть дорогу фигурам.",
                    "Start with the e- or d-pawn to open lines for your pieces."
                ),
            ),
            (
                "wn.svg",
                tr!("Развивайте фигуры", "Develop your pieces"),
                tr!(
                    "Выведите коней и слонов туда, где они влияют на центр.",
                    "Move knights and bishops where they influence the center."
                ),
            ),
            (
                "wk.svg",
                tr!("Защитите короля", "Protect your king"),
                tr!(
                    "Освободите путь для рокировки и проверьте, нет ли шаха.",
                    "Clear the path for castling and check for attacks."
                ),
            ),
        ] {
            guide = guide.child(
                row()
                    .gap_3()
                    .items_start()
                    .child(
                        row()
                            .size_10()
                            .flex_none()
                            .bg(cx.theme().muted)
                            .rounded_lg()
                            .justify_center()
                            .child(img(img_path).size_8()),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(label(title).text_sm())
                            .child(dim(detail, cx).w_full().line_height(rems(1.16))),
                    ),
            )
        }
        guide
    }
}
