use super::*;
use gpui_kit::component::scroll::ScrollableElement;

fn meter(n: usize, total: usize, tone: Hsla, cx: &App) -> Div {
    div()
        .h(px(7.))
        .w_full()
        .rounded_full()
        .bg(cx.theme().border)
        .child(
            div()
                .h_full()
                .rounded_full()
                .bg(tone)
                .w(relative(n as f32 / total.max(1) as f32)),
        )
}
fn percent(n: usize, total: usize) -> String {
    if total == 0 {
        "—".into()
    } else {
        format!("{:.0}%", 100. * n as f32 / total as f32)
    }
}
impl Gambit {
    pub(super) fn dashboard(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let t = &self.stats.totals[self.filter];
        let count = t.result.iter().sum::<usize>();
        let moves = t.play.grades.len();
        let colors = [
            cx.theme().success,
            cx.theme().muted_foreground,
            cx.theme().danger,
        ];
        let mut filters = row().gap_1().bg(cx.theme().group_box).p_1().rounded_lg();
        for (i, text) in [
            tr!("Все партии", "All games"),
            tr!("Белыми", "As White"),
            tr!("Чёрными", "As Black"),
        ]
        .into_iter()
        .enumerate()
        {
            filters = filters.child(
                btn(("filter", i), text, Action::Filter(i), cx)
                    .ghost()
                    .h_9()
                    .px_3()
                    .selected(i == self.filter)
                    .when(i == self.filter, |b| b.text_color(cx.theme().primary)),
            );
        }
        let title = row()
            .gap_3()
            .flex_none()
            .child(self.people.avatar(0).size_12().rounded_full())
            .child(
                col()
                    .min_w_0()
                    .flex_1()
                    .child(label(tr!("Статистика", "Statistics")).text_2xl())
                    .child(
                        dim(
                            tr_format!(
                                "{}  ·  Партии со Stockfish",
                                "{}  ·  Games vs Stockfish",
                                self.people.names[0]
                            ),
                            cx,
                        )
                        .truncate(),
                    ),
            )
            .child(filters)
            .child(
                tool(
                    "close-stats",
                    "x",
                    tr!("К доске  Esc", "Back to board  Esc"),
                    Action::Cancel,
                    cx,
                )
                .size_10(),
            );
        let mut strip = row()
            .w_full()
            .h_3()
            .rounded_full()
            .overflow_hidden()
            .bg(cx.theme().border);
        let mut legend = row().w_full();
        for (i, name) in [
            tr!("Победы", "Wins"),
            tr!("Ничьи", "Draws"),
            tr!("Поражения", "Losses"),
        ]
        .into_iter()
        .enumerate()
        {
            if t.result[i] > 0 {
                strip = strip.child(
                    div()
                        .h_full()
                        .w(relative(t.result[i] as f32 / count as f32))
                        .bg(colors[i]),
                )
            }
            legend = legend.child(
                col()
                    .flex_1()
                    .gap_1()
                    .child(
                        label(t.result[i].to_string())
                            .text_2xl()
                            .text_color(colors[i]),
                    )
                    .child(dim(name, cx)),
            );
        }
        let results = panel(cx)
            .p_5()
            .gap_4()
            .flex_none()
            .child(
                row()
                    .child(label(tr!("Результаты", "Results")).text_lg())
                    .child(spacer())
                    .child(dim(
                        tr_format!("Завершено  ·  {count}", "Finished  ·  {count}"),
                        cx,
                    )),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        label(percent(t.result[0], count))
                            .text_3xl()
                            .text_color(cx.theme().primary),
                    )
                    .child(dim(tr!("побед", "wins"), cx)),
            )
            .child(strip)
            .child(legend)
            .when(moves < 10, |p| {
                p.child(
                    dim(
                        tr_format!(
                            "Для оценки Эло нужно 10 ходов. Учтено — {moves}.",
                            "Elo needs 10 moves. Counted so far — {moves}."
                        ),
                        cx,
                    )
                    .text_sm(),
                )
            })
            .when_some(t.play.estimate().filter(|_| moves >= 10), |p, (lo, hi)| {
                p.child(
                    row()
                        .gap_2()
                        .child(dim(tr!("Примерный уровень", "Estimated level"), cx))
                        .child(spacer())
                        .child(label(tr_format!("{lo}–{hi} Эло", "{lo}–{hi} Elo")).text_sm()),
                )
            });
        let mut grades = panel(cx).flex_1().min_w_0().p_5().gap_3().child(
            row()
                .child(label(tr!("Качество ходов", "Move quality")).text_lg())
                .child(spacer())
                .child(
                    label(if moves == 0 {
                        "—".into()
                    } else {
                        format!("{}%", t.play.quality_pct())
                    })
                    .text_2xl()
                    .text_color(cx.theme().primary),
                ),
        );
        for (i, name) in game::grades().iter().enumerate() {
            grades = grades.child(
                row()
                    .gap_2()
                    .h_6()
                    .child(
                        row()
                            .size_5()
                            .justify_center()
                            .rounded_full()
                            .bg(grade(i))
                            .text_color(theme::ink())
                            .child(label(MARKS[i]).text_xs()),
                    )
                    .child(dim(*name, cx).text_color(cx.theme().foreground).w(px(108.)))
                    .child(
                        div()
                            .flex_1()
                            .child(meter(t.counts[i], moves, grade(i), cx)),
                    )
                    .child(label(t.counts[i].to_string()).text_sm().w_10().text_right()),
            );
        }
        grades=grades.child(spacer()).child(dim(tr_format!("Самостоятельных ходов — {moves}. Без подсказок, повторных попыток и вынужденных ходов.", "{moves} independent moves. Hints, retries and forced moves are excluded."),cx).line_height(rems(1.2)));
        let solved = (0..puzzles().len())
            .filter(|n| self.library.solved.contains(n))
            .count();
        if !t.lessons.is_empty() {
            grades = grades.child(
                btn(
                    "practice-error",
                    tr!("Разобрать ошибку", "Review a mistake"),
                    Action::ReviewMistake,
                    cx,
                )
                .primary()
                .icon(icon("shuffle"))
                .h_10()
                .tooltip(tr!(
                    "Случайная неточность, ошибка или зевок из выбранных партий",
                    "A random inaccuracy, mistake or blunder from the selected games"
                )),
            );
        }
        let puzzles = panel(cx)
            .flex_grow(1.)
            .justify_center()
            .p_4()
            .gap_3()
            .child(
                row()
                    .gap_2()
                    .child(icon("puzzle").text_color(cx.theme().primary))
                    .child(label(tr!("Задачи", "Puzzles")))
                    .child(spacer())
                    .child(
                        btn(
                            "next-task",
                            if solved == puzzles().len() {
                                tr!("Повторить", "Retry")
                            } else {
                                tr!("Случайная задача", "Random puzzle")
                            },
                            Action::RandomPuzzle,
                            cx,
                        )
                        .icon(icon("shuffle")),
                    ),
            )
            .child(
                row()
                    .gap_3()
                    .child(div().flex_1().child(meter(
                        solved,
                        puzzles().len(),
                        cx.theme().primary,
                        cx,
                    )))
                    .child(dim(format!("{solved} / {}", puzzles().len()), cx)),
            );
        let mut content = col()
            .w(px((width - 64.).min(1080.)))
            .gap_4()
            .py_5()
            .flex_none()
            .child(title)
            .child(
                row()
                    .gap_4()
                    .items_stretch()
                    .flex_none()
                    .child(
                        col()
                            .gap_4()
                            .flex_1()
                            .min_w_0()
                            .child(results)
                            .child(puzzles),
                    )
                    .child(grades),
            );
        if let Some(e) = &self.stats.current {
            content = content.child(
                panel(cx).p_4().child(
                    row()
                        .gap_3()
                        .child(label(tr!("Текущая партия", "Current game")))
                        .child(dim(
                            tr_format!(
                                "{}   ·   Ходов  {}",
                                "{}   ·   Moves  {}",
                                e.label,
                                e.moves
                            ),
                            cx,
                        ))
                        .child(spacer())
                        .when_some(e.quality, |r, q| {
                            r.child(dim(tr_format!("Качество  {q}%", "Quality  {q}%"), cx))
                        })
                        .child(
                            btn(
                                "continue-current",
                                tr!("Продолжить", "Continue"),
                                Action::Live,
                                cx,
                            )
                            .primary()
                            .h_10()
                            .icon(icon("play")),
                        ),
                ),
            );
        }
        let mut history = panel(cx).p_4().gap_2().child(
            row()
                .gap_2()
                .child(label(tr!("Завершённые партии", "Completed games")).text_lg())
                .child(spacer())
                .child(
                    btn(
                        "open-history",
                        tr!("Вся история", "Full history"),
                        Action::Panel(Panel::History),
                        cx,
                    )
                    .icon(icon("history"))
                    .ghost(),
                ),
        );
        if count == 0 {
            history = history
                .child(dim(
                    tr!("Здесь появятся результаты и разборы завершённых партий с компьютером.", "Results and reviews of your completed games against the computer will appear here."),
                    cx,
                ))
                .child(
                    row().mt_2().child(
                        btn("stats-new", tr!("Новая партия", "New game"), Action::Panel(Panel::Setup), cx)
                            .icon(icon("plus"))
                            .h_10(),
                    ),
                );
        } else {
            for (i, e) in self
                .stats
                .games
                .iter()
                .enumerate()
                .filter(|(_, e)| self.filter == 0 || self.filter == 1 + usize::from(e.black))
            {
                let action = e.index.map_or(Action::CurrentReport, Action::Resume);
                history = history.child(
                    row()
                        .pt_2()
                        .gap_3()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .child(img(if e.black { "bp.svg" } else { "wp.svg" }).size_7())
                        .child(label(e.label.clone()).text_sm().flex_1())
                        .child(
                            label(
                                [
                                    tr!("Победа", "Win"),
                                    tr!("Ничья", "Draw"),
                                    tr!("Поражение", "Loss"),
                                ][e.result],
                            )
                            .text_color(colors[e.result])
                            .w(px(96.))
                            .text_sm(),
                        )
                        .child(dim(tr_format!("Ходов  {}", "Moves  {}", e.moves), cx).w(px(84.)))
                        .child(
                            dim(
                                tr_format!(
                                    "Качество  {}",
                                    "Quality  {}",
                                    e.quality.map_or("—".into(), |v| format!("{v}%"))
                                ),
                                cx,
                            )
                            .w(px(118.)),
                        )
                        .when(width >= 980., |r| {
                            r.child(
                                dim(tr_format!("К разбору  {}", "Review  {}", e.errors), cx)
                                    .w(px(114.)),
                            )
                        })
                        .child(
                            btn(("stats-game", i), tr!("Итоги", "Summary"), action, cx)
                                .h_9()
                                .child(icon("chevron-right")),
                        ),
                );
            }
        }
        content = content.child(history.flex_none());
        col()
            .flex_1()
            .min_h_0()
            .id("stats-page")
            .child(
                row()
                    .items_start()
                    .justify_center()
                    .flex_none()
                    .child(content),
            )
            .overflow_y_scrollbar()
    }
}
