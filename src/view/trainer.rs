use super::*;
use crate::lesson::Lesson;
use gpui_kit::{AnimationExt, component::scroll::ScrollableElement};

impl Gambit {
    pub(super) fn level_picker(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let d = &self.draft;
        let mut picker = col().gap_2().when(self.panel == Panel::Setup, |p| {
            p.child(label("Сила соперника"))
        });
        for pair in [0, 2] {
            let mut r = row().gap_2();
            for i in [pair, pair + 1] {
                r = r.child(
                    choice(
                        btn(("level", i), LEVELS[i], Action::Level(i), cx),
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
            0 => "Часто упускает угрозы. Удобно учиться брать незащищённые фигуры.",
            1 => "Сочетает сильные ходы с ошибками. Проверяйте ответы соперника.",
            2 => "Обычно играет точно. Ищите тактические возможности и защищайте короля.",
            3 => "Выбирает первый вариант движка и дольше рассчитывает продолжения.",
            _ => "Каждые 3 самостоятельных хода бот подстраивается под качество вашей игры.",
        };
        let picker = picker
            .child(choice(
                btn(("level", AUTO), "Адаптивный", Action::Level(AUTO), cx)
                    .icon(icon("brain-circuit")),
                d.level == AUTO,
                compact,
                cx,
            ))
            .child(dim(desc, cx).line_height(rems(1.15)));
        if self.panel != Panel::Difficulty {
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
                    .child(label("Уровень бота").text_sm())
                    .child(spacer())
                    .child(
                        label(LEVELS[level])
                            .text_sm()
                            .text_color(cx.theme().primary),
                    ),
            )
            .child(scale);
        if d.level == AUTO {
            let n = stats.grades.len();
            card = card.child(dim(
                format!(
                    "Самостоятельных решений — {n}. Следующая проверка после решения №{}.",
                    n + 3 - n % 3
                ),
                cx,
            ))
        } else {
            card = card.child(dim(
                "Уровень останется таким до конца партии, если вы сами его не измените.",
                cx,
            ))
        }
        picker.child(card)
    }

    pub(super) fn lesson_panel(&self, l: &Lesson, cx: &mut Context<Self>) -> Div {
        let side_name = side(l.branches[0][0].pos.turn());
        let title = format!(
            "{}. {}  ·  {}",
            l.ply.div_ceil(2),
            side_name,
            GRADES[l.grade]
        );
        let mut pane = panel(cx).size_full().p_4().gap_3().child(
            row()
                .gap_3()
                .flex_none()
                .child(self.people.avatar(1).size_10().rounded_full())
                .child(
                    col()
                        .child(label("Сравнение ходов").text_lg())
                        .child(label(title).text_sm().text_color(grade(l.grade))),
                )
                .child(spacer())
                .child(tool(
                    "close-lesson",
                    "x",
                    "Закрыть  Esc",
                    Action::Cancel,
                    cx,
                )),
        );
        let mut tabs = row().flex_none().gap_2();
        for j in 0..2 {
            tabs = tabs.child(
                btn(
                    ("route", j),
                    l.titles[j].clone(),
                    Action::Alternative(j),
                    cx,
                )
                .selected(l.choice == j)
                .flex_1()
                .large()
                .when(l.choice == j, |b| b.text_color(cx.theme().primary)),
            )
        }
        pane = pane.child(tabs).child(
            dim(
                format!(
                    "Оценки со стороны {}. Выберите ход для показа.",
                    if side_name == "Белые" {
                        "белых"
                    } else {
                        "чёрных"
                    }
                ),
                cx,
            )
            .text_xs()
            .flex_none(),
        );
        let mut notes = col().flex_1().min_h_0().id("lesson-text");
        let your_move =
            !self.game.settings.two && self.game.settings.player() == l.branches[0][0].pos.turn();
        for j in 0..2 {
            let name = if j == 0 {
                if your_move {
                    "Ваш ход"
                } else {
                    "В партии"
                }
            } else if l.grade == 0 {
                "Альтернатива"
            } else {
                "Ход тренера"
            };
            let tone = if j == 0 {
                grade(l.grade)
            } else if l.grade == 0 {
                cx.theme().muted_foreground
            } else {
                cx.theme().success
            };
            notes = notes.child(
                col()
                    .flex_none()
                    .gap_1()
                    .mb_3()
                    .child(label(format!("{name}  ·  {}", l.branches[j][1].san)).text_color(tone))
                    .child(
                        div()
                            .text_sm()
                            .line_height(rems(1.27))
                            .child(l.notes[j].clone()),
                    ),
            );
        }
        notes = notes.child(
            col()
                .gap_1()
                .flex_none()
                .mb_1()
                .rounded_lg()
                .p_3()
                .bg(cx.theme().muted)
                .child(
                    row()
                        .gap_2()
                        .text_color(cx.theme().primary)
                        .child(icon("lightbulb").small())
                        .child(label("В чём разница")),
                )
                .child(
                    div()
                        .text_sm()
                        .line_height(rems(1.27))
                        .child(l.contrast.clone()),
                ),
        );
        let mut actions = row().gap_1().flex_none();
        let end = l.line().len() - 1;
        actions = actions.child(
            tool(
                "lesson-back",
                "chevron-left",
                "На шаг назад",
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
                "Следующий ход",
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
                        btn("back-compare", "Вернуться", Action::Cancel, cx)
                            .h_10()
                            .icon(icon("undo-2"))
                            .flex_1(),
                    )
                    .when(self.paused, |r| {
                        r.child(
                            btn("lesson-retry", "Переиграть", Action::Undo, cx)
                                .h_10()
                                .primary()
                                .flex_1(),
                        )
                    })
                    .when(!self.paused, |r| {
                        r.child(
                            btn("lesson-first", "В начало", Action::Step(0), cx)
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
                    .child(label("Итоги партии").text_xl())
                    .child(spacer())
                    .child(tool("dismiss-results", "x", "К доске", Action::Cancel, cx)),
            )
            .child(
                label(self.game.result().unwrap_or_default())
                    .text_color(cx.theme().primary)
                    .flex_none(),
            );
        let mut body = col().min_h_0().flex_1().id("report");
        if self.game.settings.two {
            body=body.child(dim("В партии за одной доской оценка Эло отключена. Ходы обоих игроков доступны в разборе.",cx));
        } else {
            let mut hero = col()
                .flex_none()
                .p_4()
                .rounded_lg()
                .gap_2()
                .bg(cx.theme().muted)
                .child(label("Примерный уровень игры").text_sm());
            if let Some((lo, hi)) = stats.estimate() {
                hero = hero
                    .child(
                        label(format!("{lo}–{hi} Эло"))
                            .text_2xl()
                            .text_color(cx.theme().primary),
                    )
                    .child(dim(
                        if stats.grades.len() < 10 {
                            "Слишком мало ходов для уверенной оценки."
                        } else {
                            "Учебный ориентир по качеству решений за эту партию."
                        },
                        cx,
                    ))
                    .child(
                        row()
                            .gap_2()
                            .child(label(format!("Качество  {}%", stats.quality_pct())))
                            .child(spacer())
                            .child(dim(format!("Ходов  {}", stats.grades.len()), cx)),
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
                hero = hero.child(label("Недостаточно данных")).child(dim(
                    "Для оценки нужны самостоятельные решения в новых позициях.",
                    cx,
                ))
            }
            let excluded = stats.assisted + stats.forced + stats.earlier;
            body = body.child(hero);
            if excluded > 0 {
                let info = format!(
                    "Исключено из оценки — {excluded}. С подсказкой или повторно — {}, вынужденных — {}, до начала оценки — {}.",
                    stats.assisted, stats.forced, stats.earlier
                );
                body = body.child(dim(info, cx).mt_2().flex_none())
            }
            body = body.child(
                dim(
                    "Локальная оценка по ходам, без калибровки по реальным рейтингам.",
                    cx,
                )
                .mt_2()
                .flex_none(),
            );
            if self.game.settings.level == AUTO {
                let base = self.game.settings.initial_level;
                let now = self.game.strength();
                let text = if base == now {
                    format!("Авто  ·  {}", LEVELS[now])
                } else {
                    format!("Авто  ·  {} → {}", LEVELS[base], LEVELS[now])
                };
                body = body.child(label(text).text_sm().mt_3().flex_none());
            }
            if stats.critical.is_empty() && (!stats.grades.is_empty() || excluded > 0) {
                body = body.child(dim("В оценённых ходах серьёзных ошибок не найдено.", cx).mt_3())
            } else if !stats.critical.is_empty() {
                body = body.child(label("Что стоит разобрать").mt_3().mb_2().flex_none());
                for i in stats.critical.iter().copied() {
                    let g = self.game.grade(i).unwrap();
                    body = body.child(
                        btn(
                            ("critical", i),
                            format!(
                                "{}. {}   ·   {}",
                                i.div_ceil(2),
                                self.game.frames[i].san,
                                GRADES[g]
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
                    btn("report-analyze", "Разбор", Action::Analyze, cx)
                        .h_10()
                        .icon(icon("chart-no-axes-combined"))
                        .flex_1(),
                )
                .child(
                    btn(
                        "report-new",
                        "Новая партия…",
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
                .child(label("План на дебют").text_lg()),
        );
        for (img_path, title, detail) in [
            (
                "wp.svg",
                "Займите центр",
                "Начните с пешки e или d, чтобы открыть дорогу фигурам.",
            ),
            (
                "wn.svg",
                "Развивайте фигуры",
                "Выведите коней и слонов туда, где они влияют на центр.",
            ),
            (
                "wk.svg",
                "Защитите короля",
                "Освободите путь для рокировки и проверьте, нет ли шаха.",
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
