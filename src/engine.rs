use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Move, Position, san::SanPlus, uci::UciMove};
use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub score: i32, // centipawns, relative to side to move. Mate in n = ±(MATE-n).
    pub depth: u32,
    pub moves: Vec<String>,
}
pub const MATE: i32 = 30000;

pub fn legal(pos: &Chess, uci: &str) -> Option<Move> {
    uci.parse::<UciMove>().ok()?.to_move(pos).ok()
}
impl Line {
    pub fn numbered(&self, pos: &Chess, count: usize) -> String {
        self.format_moves(pos, count, true)
    }
    pub fn first(&self, pos: &Chess) -> Option<Move> {
        legal(pos, self.moves.first()?)
    }
    pub fn san(&self, pos: &Chess, count: usize) -> String {
        self.format_moves(pos, count, false)
    }
    fn format_moves(&self, pos: &Chess, count: usize, numbered: bool) -> String {
        let mut p = pos.clone();
        let mut out = vec![];
        for uci in self.moves.iter().take(count) {
            let Some(m) = legal(&p, uci) else { break };
            let prefix = if numbered && p.turn().is_white() {
                format!("{}.", p.fullmoves())
            } else if numbered && out.is_empty() {
                format!("{}…", p.fullmoves())
            } else {
                String::new()
            };
            let san = SanPlus::from_move_and_play_unchecked(&mut p, m);
            out.push(format!("{prefix}{san}"));
        }
        out.join(if numbered { " " } else { "  " })
    }
}
pub fn score(cp: i32) -> String {
    let n = cp.abs();
    if (19000..=20000).contains(&n) {
        return if cp > 0 { "+TB" } else { "−TB" }.into();
    }
    if n == MATE {
        return if cp > 0 { "1–0" } else { "0–1" }.into();
    }
    if n > 29000 {
        tr_format!("{}М{}", "{}M{}", if cp < 0 { "−" } else { "" }, MATE - n)
    } else {
        format!("{:+.2}", cp as f32 / 100.)
    }
}
fn parse(s: &str) -> Option<(usize, Line)> {
    if !s.starts_with("info depth ") || s.contains("bound") {
        return None;
    }
    let tokens = s.split_whitespace().collect::<Vec<_>>();
    let index = |k: &str| tokens.iter().position(|v| *v == k).map(|i| i + 1);
    let sc = index("score")?;
    let value: i32 = tokens.get(sc + 1)?.parse().ok()?;
    let score = match *tokens.get(sc)? {
        "cp" => value.clamp(-29000, 29000),
        "mate" => value.signum() * (MATE - value.abs()),
        _ => return None,
    };
    let depth = tokens.get(index("depth")?)?.parse().ok()?;
    let moves = tokens[index("pv")?..]
        .iter()
        .take(10)
        .map(|v| v.to_string())
        .collect::<Vec<_>>();
    if moves.is_empty() {
        return None;
    }
    Some((
        tokens.get(index("multipv")?)?.parse().ok()?,
        Line {
            score,
            depth,
            moves,
        },
    ))
}

pub fn path() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let dir = exe.parent().unwrap_or(std::path::Path::new("."));
    let beside = dir.join(if cfg!(windows) {
        "stockfish.exe"
    } else {
        "stockfish"
    });
    if beside.is_file() {
        return beside;
    }
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if dir.starts_with(base.join("target")) {
        let candidate = base.join(if cfg!(windows) {
            "engine/stockfish/stockfish-windows-x86-64-universal.exe"
        } else {
            "engine/stockfish/stockfish"
        });
        if candidate.is_file() {
            return candidate;
        }
    }
    beside
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub threads: usize,
    pub hash: usize,
    pub time: u32,
    pub depth: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            threads: 2.min(Self::cpus()),
            hash: 64,
            time: 0,
            depth: 0,
        }
    }
}
impl Settings {
    pub fn cpus() -> usize {
        std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(16)
    }
    pub fn checked(mut self) -> Self {
        self.threads = self.threads.clamp(1, Self::cpus());
        self.hash = self.hash.clamp(16, 512);
        if self.time != 0 {
            self.time = self.time.clamp(150, 5000);
        }
        if self.depth != 0 {
            self.depth = self.depth.clamp(6, 30);
        }
        self
    }
    pub fn millis(self, master: bool) -> u32 {
        if self.time != 0 {
            self.time
        } else if master {
            740
        } else {
            320
        }
    }
    pub fn hint_millis(self) -> u32 {
        if self.time == 0 { 2000 } else { self.time }
    }
}
struct Engine {
    config: Settings,
    child: Child,
    input: ChildStdin,
    output: mpsc::Receiver<String>,
}
impl Drop for Engine {
    fn drop(&mut self) {
        let _ = writeln!(self.input, "quit");
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Engine {
    fn start(config: Settings) -> Result<Self> {
        let mut cmd = Command::new(path());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context(tr!(
                "Не найден Stockfish рядом с программой",
                "Stockfish is missing from the application folder"
            ))?;
        let input = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, output) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut this = Self {
            config,
            child,
            input,
            output,
        };
        writeln!(this.input, "uci")?;
        while this.read()? != "uciok" {}
        let tables = crate::endgame::directory();
        if tables.is_dir() {
            writeln!(
                this.input,
                "setoption name SyzygyPath value {}",
                tables.display()
            )?;
        }
        writeln!(
            this.input,
            "setoption name Threads value {}\nsetoption name Hash value {}\nsetoption name MultiPV value 3\nisready",
            config.threads, config.hash
        )?;
        while this.read()? != "readyok" {}
        Ok(this)
    }
    fn read(&self) -> Result<String> {
        self.output
            .recv_timeout(Duration::from_secs(8))
            .context(tr!("Stockfish не отвечает", "Stockfish is not responding"))
    }
    fn begin(&mut self, position: &str, ms: u32, elo: Option<u16>) -> Result<()> {
        writeln!(
            self.input,
            "setoption name UCI_LimitStrength value {}",
            elo.is_some()
        )?;
        if let Some(n) = elo {
            ensure!((1320..=3190).contains(&n), "Invalid UCI Elo");
            writeln!(self.input, "setoption name UCI_Elo value {n}")?;
        }
        let depth = if self.config.depth == 0 {
            String::new()
        } else {
            format!(" depth {}", self.config.depth)
        };
        writeln!(self.input, "position {position}\ngo movetime {ms}{depth}")?;
        Ok(())
    }
    // A handicapped bestmove may not be the first PV. Never grade with this search.
    fn opponent(&mut self, position: &str, ms: u32, elo: u16) -> Result<String> {
        self.begin(position, ms, Some(elo))?;
        loop {
            let line = self.read()?;
            if let Some(m) = line
                .strip_prefix("bestmove ")
                .and_then(|v| v.split_whitespace().next())
            {
                return Ok(m.to_owned());
            }
        }
    }
    fn search(&mut self, position: &str, ms: u32) -> Result<Vec<Line>> {
        self.begin(position, ms, None)?;
        Self::read_analysis(|| self.read())
    }
    fn read_analysis(mut read: impl FnMut() -> Result<String>) -> Result<Vec<Line>> {
        // Stockfish may print a new PV1 followed by older PVs when time expires.
        // Prefer a complete batch (up to three legal moves), then greater depth.
        let mut batch: Vec<Line> = Vec::new();
        let mut complete: Vec<Line> = Vec::new();
        loop {
            let s = read()?;
            let done = s.starts_with("bestmove ");
            if done || s.contains(" multipv 1 ") {
                if !batch.is_empty()
                    && (batch.len() > complete.len()
                        || (batch.len() == complete.len() && batch[0].depth >= complete[0].depth))
                {
                    std::mem::swap(&mut complete, &mut batch);
                }
                batch.clear();
            }
            if done {
                ensure!(
                    !complete.is_empty(),
                    tr!(
                        "Stockfish не вернул оценку",
                        "Stockfish returned no evaluation"
                    )
                );
                // bestmove can refer to an unfinished iteration. Do not assign
                // that move the top rank with an old or bounded evaluation.
                complete.sort_by_key(|l| std::cmp::Reverse(l.score));
                return Ok(complete);
            }
            if let Some((ix, line)) = parse(&s)
                && ix == batch.len() + 1
                && batch
                    .iter()
                    .all(|l| l.depth == line.depth && l.moves[0] != line.moves[0])
            {
                batch.push(line);
            }
        }
    }
}

pub struct Query {
    pub id: u64,
    pub position: String,
    pub ms: u32,
    pub config: Settings,
    pub elo: Option<u16>,
}
pub enum Answer {
    Analysis(Vec<Line>),
    Move(String),
}
pub struct Reply {
    pub id: u64,
    pub lines: Result<Answer>,
}
pub fn worker() -> (mpsc::Sender<Query>, async_channel::Receiver<Reply>) {
    let (send, recv) = mpsc::channel::<Query>();
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let mut engine = None;
        while let Ok(mut q) = recv.recv() {
            while let Ok(next) = recv.try_recv() {
                q = next
            }
            let lines = (|| {
                let config = q.config.checked();
                if engine.as_ref().is_none_or(|e: &Engine| e.config != config) {
                    drop(engine.take());
                    engine = Some(Engine::start(config)?)
                }
                let sf = engine.as_mut().unwrap();
                match q.elo {
                    Some(n) => sf.opponent(&q.position, q.ms, n).map(Answer::Move),
                    None => sf.search(&q.position, q.ms).map(Answer::Analysis),
                }
            })();
            if lines.is_err() {
                engine = None
            }
            if tx.send_blocking(Reply { id: q.id, lines }).is_err() {
                break;
            }
        }
    });
    (send, rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_hint_gets_extra_time_but_respects_manual_limits() {
        let mut settings = Settings::default();
        assert!(settings.hint_millis() > settings.millis(true));
        settings.time = 150;
        assert_eq!(settings.hint_millis(), 150);
    }
    fn replay(data: &str) -> Vec<Line> {
        let mut lines = data.lines();
        Engine::read_analysis(|| Ok(lines.next().unwrap().to_string())).unwrap()
    }
    #[test]
    fn interrupted_iteration_keeps_last_complete_ranking() {
        let lines = replay(
            "info depth 15 multipv 1 score cp 40 pv e2e4
info depth 15 multipv 2 score cp 20 pv d2d4
info depth 15 multipv 3 score cp 10 pv g1f3
info depth 16 multipv 1 score cp 18 pv d2d4
info depth 15 multipv 2 score cp 40 pv e2e4
info depth 15 multipv 3 score cp 10 pv g1f3
bestmove d2d4",
        );
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.depth == 15));
        assert_eq!(lines[0].moves[0], "e2e4");
    }
    #[test]
    fn bound_cannot_replace_the_best_evaluated_line() {
        let lines = replay(
            "info depth 10 multipv 1 score cp 55 pv e2e4
info depth 10 multipv 2 score cp 10 pv d2d4
info depth 11 multipv 1 score cp 56 lowerbound pv d2d4
bestmove d2d4",
        );
        assert_eq!(lines[0].moves[0], "e2e4");
        assert_eq!(lines.len(), 2);
    }
    #[test]
    fn same_depth_scores_rank_moves_and_preserve_ties() {
        let lines = replay(
            "info depth 15 multipv 1 score cp -32 pv c7c5
info depth 15 multipv 2 score cp -29 pv e7e5
info depth 15 multipv 3 score cp -29 pv e7e6
bestmove c7c5",
        );
        assert_eq!(lines[0].moves[0], "e7e5");
        assert_eq!(lines[1].moves[0], "e7e6");
    }
    #[test]
    fn forced_move_uses_latest_depth() {
        let lines = replay(
            "info depth 10 multipv 1 score cp 10 pv e2e4
info depth 11 multipv 1 score cp 15 pv e2e4
bestmove e2e4",
        );
        assert_eq!(lines[0].depth, 11);
    }
    #[test]
    fn safely_bound_resources() {
        let s = Settings {
            threads: usize::MAX,
            hash: usize::MAX,
            time: u32::MAX,
            depth: u32::MAX,
        }
        .checked();
        assert_eq!(
            (s.threads, s.hash, s.time, s.depth),
            (Settings::cpus(), 512, 5000, 30)
        );
        assert_eq!(Settings::default().millis(true), 740);
    }
    #[test]
    fn elo_and_depth_are_separate_from_coaching() {
        let mut sf = Engine::start(Settings {
            depth: 8,
            ..Default::default()
        })
        .unwrap();
        for n in [1320, 1800, 3190] {
            let m = sf.opponent("startpos", 400, n).unwrap();
            assert!(legal(&Chess::default(), &m).is_some());
        }
        let lines = sf.search("startpos moves f2f3 e7e5 g2g4", 400).unwrap();
        assert_eq!(lines[0].moves[0], "d8h4");
        assert!(lines[0].depth <= 8);
        assert!(sf.opponent("startpos", 200, 1000).is_err());
    }
    #[test]
    fn native_stockfish_finds_mate() {
        let mut sf = Engine::start(Settings::default()).unwrap();
        let lines = sf.search("startpos moves f2f3 e7e5 g2g4", 300).unwrap();
        assert_eq!(lines[0].moves[0], "d8h4");
        assert_eq!(lines[0].score, MATE - 1);
        let fresh = sf.search("startpos", 250).unwrap();
        assert_eq!(fresh.len(), 3);
        assert!(fresh.iter().all(|l| l.first(&Chess::default()).is_some()));
        assert!(!fresh[0].san(&Chess::default(), 4).is_empty());
    }
}
