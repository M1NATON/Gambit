use super::*;
use crate::updates::{State, Task, VERSION};

impl Gambit {
    pub(super) fn engine_options(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let s = self.config;
        let auto = tr!("Авто", "Auto");
        let mut pane=col().flex_1().gap_3().when(compact,|p|p.gap_2())
      .child(label("Stockfish 19").text_color(cx.theme().primary))
      .child(dim(tr!("Время и глубина ограничивают каждый расчёт. Поиск заканчивается при достижении первого лимита.","Each search stops at the first time or depth limit reached."),cx));
        let limits: [(&str, Vec<usize>, usize, String); 4] = [
            (
                tr!("Потоки", "Threads"),
                (1..=engine::Settings::cpus()).collect(),
                s.threads,
                s.threads.to_string(),
            ),
            (
                tr!("Память", "Hash"),
                vec![16, 32, 64, 128, 256, 512],
                s.hash,
                tr_format!("{} МиБ", "{} MiB", s.hash),
            ),
            (
                tr!("Время", "Time"),
                vec![0, 150, 320, 500, 740, 1000, 1500, 2000, 3000, 5000],
                s.time as usize,
                if s.time == 0 {
                    auto.into()
                } else {
                    tr_format!("{} мс", "{} ms", s.time)
                },
            ),
            (
                tr!("Глубина", "Depth"),
                std::iter::once(0).chain(6..=30).collect(),
                s.depth as usize,
                if s.depth == 0 {
                    auto.into()
                } else {
                    s.depth.to_string()
                },
            ),
        ];
        for (i, (title, steps, value, text)) in limits.into_iter().enumerate() {
            let step = |up: bool| {
                let next = if up {
                    steps.iter().copied().find(|&v| v > value)
                } else {
                    steps.iter().rev().copied().find(|&v| v < value)
                };
                let mut cfg = s;
                if let Some(n) = next {
                    match i {
                        0 => cfg.threads = n,
                        1 => cfg.hash = n,
                        2 => cfg.time = n as u32,
                        _ => cfg.depth = n as u32,
                    }
                }
                (cfg, next.is_none())
            };
            let (prev, first) = step(false);
            let (next, last) = step(true);
            pane = pane.child(
                row()
                    .gap_1()
                    .child(label(title))
                    .child(spacer())
                    .child(
                        btn(("less", i), "", Action::Configure(prev), cx)
                            .icon(icon("chevron-left"))
                            .size_9()
                            .disabled(first),
                    )
                    .child(
                        row()
                            .w(px(90.))
                            .justify_center()
                            .child(label(text).text_sm()),
                    )
                    .child(
                        btn(("more", i), "", Action::Configure(next), cx)
                            .icon(icon("chevron-right"))
                            .size_9()
                            .disabled(last),
                    ),
            );
        }
        pane.child(dim(tr!("Авто даёт 2 с на подсказку и 320 мс на обычный расчёт (740 мс на «Мастере»). В задачах всегда 120 мс.","Auto allows 2 s for hints and 320 ms for regular searches (740 ms on Master). Puzzles always use 120 ms."),cx))
      .child(spacer())
      .child(row().gap_2()
        .child(btn("reset-config",tr!("Сбросить","Reset"),Action::Configure(Default::default()),cx).h_10().flex_1())
        .child(btn("apply-config",tr!("Применить","Apply"),Action::ApplyConfig,cx).primary().h_10().flex_1()))
    }
    pub(super) fn update_options(&self, cx: &mut Context<Self>) -> Div {
        let auto = !self.library.disable_updates;
        let check = tr!("Проверить сейчас", "Check now");
        let (msg, action, title) = match &self.update {
            State::Idle => (
                tr!("Проверка ещё не выполнялась.", "No check yet.").into(),
                Task::Check,
                check,
            ),
            State::Checking => (
                tr!("Проверяю GitHub…", "Checking GitHub…").into(),
                Task::Check,
                check,
            ),
            State::Current => (
                tr!("Установлена актуальная версия.", "You’re up to date.").into(),
                Task::Check,
                check,
            ),
            State::Available(p) => (
                tr_format!(
                    "Доступна версия {} · {} МБ",
                    "Version {} available · {} MB",
                    p.version,
                    p.size.div_ceil(1_000_000)
                ),
                Task::Download,
                tr!("Скачать", "Download"),
            ),
            State::Downloading => (
                tr!(
                    "Подготовка и проверка файла…",
                    "Preparing and verifying package…"
                )
                .into(),
                Task::Check,
                check,
            ),
            State::Ready(p) => (
                tr_format!(
                    "Версия {} проверена. Откройте установщик и закройте игру перед заменой файлов.",
                    "Version {} verified. Open the installer, then close Gambit before replacing files.",
                    p.version
                ),
                Task::Install,
                tr!("Открыть установщик", "Open installer"),
            ),
            State::Failed(t) => (
                match t {
                    Task::Check => tr!(
                        "Не удалось проверить обновления. Игра доступна офлайн.",
                        "Could not check for updates. You can play offline."
                    ),
                    Task::Download => tr!(
                        "Не удалось скачать или проверить пакет. Попробуйте ещё раз.",
                        "Download or verification failed. Try again."
                    ),
                    Task::Install => tr!(
                        "Установщик недоступен. Проверьте обновления ещё раз.",
                        "Installer unavailable. Check again."
                    ),
                }
                .into(),
                Task::Check,
                check,
            ),
            State::Launched => (
                tr!(
                    "Установщик открыт. Закройте игру для обновления.",
                    "Installer opened. Close Gambit to update."
                )
                .into(),
                Task::Check,
                check,
            ),
        };
        col().gap_4().child(label(format!("Gambit  {VERSION}")).text_xl())
      .child(dim("GitHub  ·  M1NATON/Gambit",cx))
      .child(btn("auto-check",tr!("Проверять при запуске","Check on startup"),Action::AutoCheck,cx).h_10().selected(auto).when(auto,|b|b.icon(icon("check"))))
      .child(dim(tr!("Проверяется только последняя стабильная версия. Партии и профиль остаются на устройстве. Загрузка начинается по кнопке.","Only stable releases are checked. Games and profiles stay on this device. Downloads start only on request."),cx))
      .child(div().h_px().bg(cx.theme().border))
      .child(div().child(msg).text_color(cx.theme().primary))
      .child(btn("update-action",title,Action::Update(action),cx).large().primary().disabled(matches!(self.update,State::Checking|State::Downloading)))
    }
}
