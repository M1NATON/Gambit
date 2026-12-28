#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[macro_use]
mod locale;
mod endgame;
mod engine;
mod game;
mod lesson;
mod motion;
mod pieces;
mod stats;
mod theme;
mod training;
mod updates;
mod view;

use game::*;
use gpui_kit::{prelude::FluentBuilder, *};
use rust_embed::RustEmbed;
use shakmaty::{Color, Move, Position, Square};
use std::{borrow::Cow, sync::mpsc::Sender};

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Art;
struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(file) = Art::get(path) {
            return Ok(Some(file.data));
        }
        gpui_kit::assets::Assets.load(path)
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut v = gpui_kit::assets::Assets.list(path)?;
        v.extend(
            Art::iter()
                .filter(|s| s.starts_with(path))
                .map(|s| SharedString::from(s.into_owned())),
        );
        Ok(v)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Play,
    Setup,
    Difficulty,
    Report,
    Settings,
    Engine,
    Updates,
    Guide,
    Profile,
    History,
    Stats,
    Resign,
    Draw,
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Panel(Panel),
    Start,
    Color(Option<bool>),
    Filter(usize),
    CurrentReport,
    ReviewMistake,
    RandomPuzzle,
    Two(bool),
    CoachOff(bool),
    Level(usize),
    Flip,
    Hint,
    Plan,
    Undo,
    Review(usize),
    Live,
    Analyze,
    Proceed,
    Select(Square),
    Promote(Move),
    Cancel,
    ConfirmResign,
    AgreeDraw,
    Retry,
    Palette(usize),
    Dots,
    Eval,
    Resume(usize),
    Puzzle(usize),
    Copy,
    Compare(usize),
    Alternative(usize),
    Step(usize),
    Motion,
    English(bool),
    ApplyLevel,
    Rating(u16),
    Configure(engine::Settings),
    ApplyConfig,
    AutoCheck,
    Update(updates::Task),
    Line(usize),
    Branch,
    Summary(bool),
    Upload(usize),
    Preset(usize, Option<usize>),
    SaveProfile,
    Opening,
}

struct Gambit {
    library: Library,
    pieces: pieces::Set,
    people: view::People,
    book_open: bool,
    game: Game,
    table: Option<endgame::Probe>,
    index: usize,
    focus: FocusHandle,
    flipped: bool,
    panel: Panel,
    draft: Record,
    random_side: bool,
    stats: stats::Summary,
    filter: usize,
    selected: Option<Square>,
    castle_note: Option<String>,
    keyboard: Option<Square>,
    promotion: Vec<Move>,
    hint: usize,
    analysis: bool,
    lesson: Option<lesson::Lesson>,
    flight: Option<motion::Flight>,
    meter: motion::Meter,
    summary: bool,
    variation: usize,
    puzzle: Option<usize>,
    wrong: bool,
    update: updates::State,
    config: engine::Settings,
    engine: Sender<engine::Query>,
    revision: u64,
    analysis_ms: u32,
    paused: bool,
    busy: bool,
    error: Option<String>,
    save_failed: bool,
    copied: bool,
    scroll: ScrollHandle,
}

impl Gambit {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let first_launch = !Library::path().exists();
        let mut library = Library::load();
        library.engine = library.engine.checked();
        locale::set(library.english);
        let game = Game::load(library.current.clone());
        let focus = cx.focus_handle().tab_stop(true);
        window.focus(&focus, cx);
        window.set_window_title(tr!("Гамбит — шахматы с тренером", "Gambit — Chess Coach"));
        let (engine, rx) = engine::worker();
        cx.spawn(async move |weak, cx| {
            while let Ok(reply) = rx.recv().await {
                if weak.update(cx, |this, cx| this.receive(reply, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let mut this = Self {
            index: game.len(),
            flipped: game.settings.black,
            focus,
            game,
            table: None,
            update: updates::State::Idle,
            config: library.engine,
            library,
            pieces: Default::default(),
            people: view::People::load(),
            book_open: false,
            panel: if first_launch {
                Panel::Guide
            } else {
                Panel::Play
            },
            draft: Record::default(),
            random_side: false,
            stats: Default::default(),
            filter: 0,
            selected: None,
            castle_note: None,
            keyboard: None,
            promotion: vec![],
            hint: 0,
            analysis: false,
            lesson: None,
            flight: None,
            meter: Default::default(),
            summary: false,
            variation: 0,
            puzzle: None,
            wrong: false,
            engine,
            revision: 0,
            analysis_ms: 0,
            paused: false,
            busy: false,
            error: None,
            save_failed: false,
            copied: false,
            scroll: ScrollHandle::new(),
        };
        this.refresh(cx);
        if !this.library.disable_updates {
            this.run_update(updates::Task::Check, cx);
        }
        if first_launch {
            this.save();
        }
        if this.finished() && this.game.settings.coached() {
            this.panel = Panel::Report;
        }
        this
    }
    fn save(&mut self) {
        if self.puzzle.is_none() {
            self.library.current = self.game.record()
        }
        self.save_failed = self.library.save().is_err()
    }
    fn frame(&self) -> &Frame {
        &self.game.frames[self.index]
    }
    fn live(&self) -> bool {
        self.index == self.game.len() && !self.analysis
    }
    fn finished(&self) -> bool {
        self.game.result().is_some()
    }
    fn can_play(&self) -> bool {
        self.panel == Panel::Play
            && self.lesson.is_none()
            && self.live()
            && !self.finished()
            && !self.game.bot()
            && (!self.busy || self.puzzle.is_some() || !self.game.settings.coached())
    }
    fn clear(&mut self) {
        self.selected = None;
        self.castle_note = None;
        self.keyboard = None;
        self.promotion.clear();
        self.hint = 0;
        self.lesson = None;
        self.flight = None;
        self.variation = 0;
        self.copied = false;
        self.wrong = false;
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.table = if self.puzzle.is_none() && self.frame().ending.is_none() {
            endgame::probe(&self.frame().pos)
        } else {
            None
        };
        self.revision += 1;
        self.analysis_ms = 0;
        self.paused = false;
        self.error = None;
        self.busy = false;
        self.scroll.scroll_to_item(self.index.saturating_sub(1) / 2);
        if self.frame().ending.is_some() {
            return;
        }
        if self.frame().lines.is_empty() || self.needs_hint_search() {
            self.request_search(None);
        } else {
            self.reply_later(cx)
        }
    }
    fn needs_hint_search(&self) -> bool {
        self.hint > 0
            && self.puzzle.is_none()
            && self.table.as_ref().and_then(|p| p.best).is_none()
            && self.analysis_ms < self.library.engine.hint_millis()
    }
    fn request_search(&mut self, elo: Option<u16>) {
        let position = if let Some(n) = self.puzzle {
            format!("fen {}", puzzles()[n].1)
        } else if self.index == 0 {
            "startpos".to_string()
        } else {
            format!(
                "startpos moves {}",
                self.game
                    .moves()
                    .take(self.index)
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        };
        let mut config = self.library.engine;
        let ms = if self.puzzle.is_some() {
            config.depth = 0;
            120
        } else if self.hint > 0 && elo.is_none() {
            config.hint_millis()
        } else {
            config.millis(self.game.strength() == 3)
        };
        if elo.is_none() {
            self.analysis_ms = ms;
        }
        self.busy = true;
        if self
            .engine
            .send(engine::Query {
                id: self.revision,
                position,
                ms,
                config,
                elo,
            })
            .is_err()
        {
            self.busy = false;
            self.error =
                Some(tr!("Не удалось запустить анализ.", "Could not start analysis.").into())
        }
    }
    fn receive(&mut self, reply: engine::Reply, cx: &mut Context<Self>) {
        if reply.id != self.revision {
            return;
        }
        self.busy = false;
        match reply.lines {
            Ok(engine::Answer::Move(uci)) => {
                if self.live() && !self.finished() && self.game.bot() {
                    if let Some(m) = engine::legal(&self.frame().pos, &uci) {
                        self.play(m, cx);
                    } else {
                        self.error =
                            Some(tr!("Недопустимый ход движка", "Invalid engine move").into());
                    }
                }
            }
            Ok(engine::Answer::Analysis(lines)) => {
                self.game.frames[self.index].lines = lines;
                if self.puzzle.is_none() && self.game.len() > 0 {
                    self.save()
                }
                self.reply_later(cx)
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        cx.notify();
    }
    fn reply_later(&mut self, cx: &mut Context<Self>) {
        if self.live() && self.game.bot() && !self.finished() {
            if self.game.pause_for_coach() {
                self.paused = true;
                return;
            }
            self.schedule_bot(cx);
        }
    }
    fn schedule_bot(&self, cx: &mut Context<Self>) {
        let rev = self.revision;
        cx.spawn(async move |weak, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(560))
                .await;
            let _ = weak.update(cx, |this, cx| {
                if this.revision == rev && this.live() && !this.finished() && this.game.bot() {
                    if this.game.settings.level == ELO && this.game.settings.rating() >= 1320 {
                        this.request_search(Some(this.game.settings.rating()));
                    } else if let Some(m) = this.game.choose() {
                        this.play(m, cx);
                    }
                    cx.notify()
                }
            });
        })
        .detach()
    }
    fn play(&mut self, m: Move, cx: &mut Context<Self>) {
        let from_keyboard = self.keyboard.is_some();
        self.clear();
        if let Some(n) = self.puzzle {
            let mut p = self.frame().pos.clone();
            p.play_unchecked(m);
            if !p.is_checkmate() {
                self.wrong = true;
                return;
            }
            if !self.library.solved.contains(&n) {
                self.library.solved.push(n)
            }
        }
        let animate = !from_keyboard && !cx.reduce_motion() && !self.library.motion_off;
        let color = self.game.last().pos.turn();
        self.game.push(m);
        if animate {
            self.flight = Some(motion::Flight::new(m, color))
        }
        if self.finished() && self.puzzle.is_none() && self.game.settings.coached() {
            self.panel = Panel::Report
        }
        self.index = self.game.len();
        self.save();
        self.refresh(cx)
    }
    fn select(&mut self, sq: Square, cx: &mut Context<Self>) {
        if !self.can_play() || !self.promotion.is_empty() {
            return;
        }
        self.wrong = false;
        self.castle_note = None;
        let pos = &self.frame().pos;
        if let Some(from) = self.selected {
            let legal = pos
                .legal_moves()
                .into_iter()
                .filter(|&m| input_matches(m, from, sq))
                .collect::<Vec<_>>();
            if legal.len() == 1 {
                self.play(legal[0], cx);
                return;
            }
            if let Some(reason) = castle_obstacle(pos, from, sq) {
                if pos.board().color_at(sq) == Some(pos.turn()) {
                    self.selected = Some(sq);
                }
                self.castle_note = Some(reason);
                return;
            }
            if !legal.is_empty() {
                self.promotion = legal;
                return;
            }
        }
        self.selected = if self.selected != Some(sq) && pos.board().color_at(sq) == Some(pos.turn())
        {
            Some(sq)
        } else {
            None
        }
    }
    fn restore(&mut self, cx: &mut Context<Self>) {
        self.puzzle = None;
        self.game = Game::load(self.library.current.clone());
        self.flipped = self.game.settings.black;
        self.summary = false;
        self.jump(self.game.len(), false, cx);
        if self.finished() {
            self.panel = Panel::Report
        }
    }
    fn jump(&mut self, i: usize, analysis: bool, cx: &mut Context<Self>) {
        self.clear();
        self.index = i.min(self.game.len());
        self.panel = Panel::Play;
        self.analysis = analysis;
        if analysis && self.index == self.game.len() {
            self.register_help();
        }
        self.refresh(cx);
    }
    fn register_help(&mut self) {
        if self.puzzle.is_none() && self.index == self.game.len() {
            self.game.note_help();
            self.save();
        }
    }
    fn command(&mut self, cmd: Action, cx: &mut Context<Self>) {
        match cmd {
            Action::Panel(which) => {
                self.panel = if self.panel == which {
                    Panel::Play
                } else {
                    which
                };
                self.clear();
                if self.panel == Panel::Engine {
                    self.config = self.library.engine;
                }
                if self.panel == Panel::Stats {
                    self.filter = 0;
                    self.stats = stats::Summary::collect(&self.library);
                }
                if matches!(self.panel, Panel::Setup | Panel::Difficulty) {
                    self.random_side = self.library.random_side;
                    self.draft = Record {
                        initial_level: if self.library.current.level == AUTO {
                            Game::load(self.library.current.clone()).strength()
                        } else {
                            1
                        },
                        elo: self.library.current.rating(),
                        level: self.library.current.level,
                        black: self.library.current.black,
                        two: self.library.current.two,
                        coach_off: self.library.current.coach_off,
                        ..Default::default()
                    }
                }
            }
            Action::ApplyLevel => {
                self.game.settings.coach_off = self.draft.coach_off;
                self.summary = false;
                self.game.settings.elo = self.draft.rating();
                self.game.settings.level = self.draft.level;
                if self.draft.level == AUTO
                    && self.game.settings.level != self.library.current.level
                {
                    self.game.settings.initial_level = 1;
                }
                self.panel = Panel::Play;
                self.save();
                if self.game.bot() && self.live() && !self.finished() {
                    self.refresh(cx);
                }
            }
            Action::Rating(n) => self.draft.elo = n,
            Action::Configure(value) => self.config = value.checked(),
            Action::ApplyConfig => {
                self.library.engine = self.config;
                self.panel = Panel::Play;
                self.clear();
                if !self.finished() && self.puzzle.is_none() {
                    self.game.frames[self.index].lines.clear();
                    self.refresh(cx);
                }
                self.save();
            }
            Action::AutoCheck => {
                self.library.disable_updates = !self.library.disable_updates;
                self.save();
            }
            Action::Update(task) => self.run_update(task, cx),
            Action::English(value) => {
                self.library.english = value;
                locale::set(value);
                self.people = view::People::load();
                if self.puzzle.is_none() && self.game.last().ending.is_some() {
                    self.game = Game::load(self.game.record());
                }
                self.save();
            }
            Action::Motion => {
                self.library.motion_off = !self.library.motion_off;
                self.flight = None;
                self.save()
            }
            Action::Start if self.panel != Panel::Setup => return,
            Action::Start => {
                self.library.start(self.draft.clone(), self.random_side);
                self.restore(cx);
                self.save()
            }
            Action::Live => {
                if self.puzzle.is_some() {
                    self.restore(cx)
                } else {
                    self.jump(self.game.len(), false, cx)
                }
            }
            Action::Analyze => {
                if self.puzzle.is_some() {
                    self.restore(cx)
                }
                self.jump(self.index, true, cx)
            }
            Action::CurrentReport => self.restore(cx),
            Action::ReviewMistake => {
                if let Some((index, ply)) =
                    fastrand::choice(self.stats.totals[self.filter].lessons.iter().copied())
                {
                    self.command(index.map_or(Action::CurrentReport, Action::Resume), cx);
                    self.command(Action::Compare(ply), cx);
                }
            }
            Action::RandomPuzzle => {
                let n = fastrand::choice(
                    (0..puzzles().len())
                        .filter(|n| !self.library.solved.contains(n))
                        .collect::<Vec<_>>(),
                )
                .unwrap_or_else(|| fastrand::usize(..puzzles().len()));
                self.command(Action::Puzzle(n), cx);
            }
            Action::Resume(n) => {
                let game = self.library.past.remove(n);
                self.library.replace(game);
                self.restore(cx);
                self.save()
            }
            Action::Puzzle(n) => {
                let n = n % puzzles().len();
                self.puzzle = Some(n);
                let pos = fen(puzzles()[n].1);
                self.flipped = pos.turn().is_black();
                self.game = Game {
                    settings: Record {
                        black: self.flipped,
                        two: true,
                        ..Default::default()
                    },
                    frames: vec![Frame::new(pos)],
                };
                self.jump(0, false, cx)
            }
            Action::Color(v) => {
                self.random_side = v.is_none();
                if let Some(black) = v {
                    self.draft.black = black;
                }
            }
            Action::Filter(n) => self.filter = n,
            Action::Level(n) => self.draft.level = n,
            Action::Two(v) => self.draft.two = v,
            Action::CoachOff(v) => self.draft.coach_off = v,
            Action::Palette(n) => {
                self.library.palette = n;
                self.save()
            }
            Action::Dots => {
                self.library.hide_dots = !self.library.hide_dots;
                self.save()
            }
            Action::Eval => {
                self.library.hide_eval = !self.library.hide_eval;
                self.save()
            }
            Action::Flip => self.flipped = !self.flipped,
            Action::Hint => {
                if self.panel == Panel::Play && !self.finished() && self.live() && !self.game.bot()
                {
                    if self.lesson.is_some() || !self.game.settings.coached() {
                        return;
                    }
                    self.register_help();
                    self.hint = (self.hint + 1) % 3;
                    self.wrong = false;
                    self.castle_note = None;
                    if self.needs_hint_search() {
                        // Ignore a pending quick evaluation, even on the same board.
                        self.revision += 1;
                        self.error = None;
                        self.request_search(None);
                    }
                }
            }
            Action::Plan => {
                if self.hint == 2
                    && self.can_play()
                    && self.puzzle.is_none()
                    && !self.busy
                    && let Some(plan) = lesson::Lesson::from_hint(self.frame())
                {
                    self.clear();
                    self.lesson = Some(plan);
                }
            }
            Action::Proceed => {
                if self.paused {
                    self.paused = false;
                    self.schedule_bot(cx)
                }
            }
            Action::Select(square) => self.select(square, cx),
            Action::Promote(m) => {
                if self.promotion.contains(&m) {
                    self.play(m, cx)
                }
            }
            Action::Cancel => {
                let return_to_hint = self.lesson.as_ref().is_some_and(|l| l.comparison.is_none());
                if self.lesson.is_none() {
                    self.panel = Panel::Play;
                }
                self.clear();
                if return_to_hint {
                    self.hint = 2;
                }
            }
            Action::Review(i) => {
                let flight =
                    if self.lesson.is_none() && !self.library.motion_off && !cx.reduce_motion() {
                        motion::Flight::between(&self.game.frames, self.index, i)
                    } else {
                        None
                    };
                self.jump(i, self.analysis, cx);
                self.flight = flight;
            }
            Action::AgreeDraw => {
                if self.panel == Panel::Draw
                    && self.live()
                    && self.puzzle.is_none()
                    && self.game.accepts_draw(self.table.as_ref())
                {
                    self.game.settings.agreed_draw = true;
                    self.panel = if self.game.settings.coached() {
                        Panel::Report
                    } else {
                        Panel::Play
                    };
                    self.save();
                }
            }
            Action::ConfirmResign => {
                if self.live() && !self.finished() && !self.game.bot() {
                    self.game.settings.resigned = true;
                    self.panel = if self.game.settings.coached() {
                        Panel::Report
                    } else {
                        Panel::Play
                    };
                    self.save();
                    self.refresh(cx)
                }
            }
            Action::Undo => {
                if self.live()
                    && self.puzzle.is_none()
                    && let Some(i) = self.game.undo_at()
                {
                    self.game.rewind(i);
                    self.jump(i, false, cx);
                    self.save()
                }
            }
            Action::Retry => self.refresh(cx),
            Action::Line(i) => self.variation = i,
            Action::Compare(i) => {
                self.clear();
                self.lesson = lesson::Lesson::new(&self.game, i);
            }
            Action::Alternative(which) => {
                if let Some(lesson) = self.lesson.as_mut() {
                    lesson.choice = which;
                    lesson.step = 0;
                    self.flight = None;
                }
            }
            Action::Step(step) => {
                if let Some(lesson) = self.lesson.as_mut()
                    && step < lesson.line().len()
                {
                    self.flight = if !self.library.motion_off && !cx.reduce_motion() {
                        motion::Flight::between(lesson.line(), lesson.step, step)
                    } else {
                        None
                    };
                    lesson.step = step;
                }
            }
            Action::Copy => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.game.pgn()));
                self.copied = true
            }
            Action::Branch => {
                let mut r = self.game.record();
                let at = self.index;
                r.assisted.clear();
                r.measured_from = at;
                r.assisted.push(at + 1);
                r.moves.truncate(at);
                r.lines.truncate(at + 1);
                r.black = self.game.frames[at].pos.turn().is_black();
                r.resigned = false;
                r.agreed_draw = false;
                self.library.replace(r);
                self.restore(cx);
                self.save()
            }
            Action::Opening => self.book_open = !self.book_open,
            Action::Upload(i) => self.pick_avatar(i, cx),
            Action::Preset(i, photo) => self.people.preset(i, photo),
            Action::SaveProfile => {
                if self.people.commit(cx) {
                    self.panel = Panel::Play;
                }
            }
            Action::Summary(v) => self.summary = v,
        }
        cx.notify()
    }
    fn on_key(&mut self, event: &KeyDownEvent, win: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if matches!(self.panel, Panel::Profile | Panel::Stats)
            && key != "escape"
            && !(self.panel == Panel::Stats && event.keystroke.modifiers.control && key == "n")
        {
            return;
        }
        let ctrl = event.keystroke.modifiers.control;
        let cmd = match key {
            "escape" => Action::Cancel,
            "left" | "right" if self.lesson.is_some() => {
                let step = self.lesson.as_ref().map_or(0, |l| l.step);
                Action::Step(if key == "left" {
                    step.saturating_sub(1)
                } else {
                    step + 1
                })
            }
            "n" if ctrl => Action::Panel(Panel::Setup),
            "f" => Action::Flip,
            "h" => Action::Hint,
            "z" if ctrl && self.panel == Panel::Play => Action::Undo,
            "enter" if self.panel == Panel::Setup && self.focus.is_focused(win) => Action::Start,
            "left" | "right" if ctrl && self.puzzle.is_none() => Action::Review(if key == "left" {
                self.index.saturating_sub(1)
            } else {
                self.index + 1
            }),
            "left" | "right" | "up" | "down" if self.focus.is_focused(win) => {
                let old =
                    self.keyboard
                        .unwrap_or(if self.flipped { Square::E7 } else { Square::E2 });
                let delta = match key {
                    "left" => -1,
                    "right" => 1,
                    "up" => 8,
                    _ => -8,
                } * if self.flipped { -1 } else { 1 };
                let n = old.to_u32() as i32 + delta;
                if (0..64).contains(&n) && (delta.abs() == 8 || n / 8 == old.to_u32() as i32 / 8) {
                    self.keyboard = Some(Square::new(n as u32));
                    cx.notify()
                }
                return;
            }
            "enter" | "space" if self.focus.is_focused(win) => {
                self.keyboard
                    .get_or_insert(if self.flipped { Square::E7 } else { Square::E2 });
                Action::Select(self.keyboard.unwrap_or(if self.flipped {
                    Square::E7
                } else {
                    Square::E2
                }))
            }
            _ => return,
        };
        let stepping = matches!(cmd, Action::Step(_) | Action::Review(_));
        self.command(cmd, cx);
        if stepping {
            self.flight = None;
        }
    }
}
fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        theme::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1170.), px(840.)), cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(850.), px(625.))),
                ..gpui_kit::component::TitleBar::window_options()
            },
            cx,
            |window, cx| cx.new(|cx| Gambit::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true)
    })
}
