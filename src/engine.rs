use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Move, san::SanPlus, uci::UciMove};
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
    pub fn first(&self, pos: &Chess) -> Option<Move> {
        legal(pos, self.moves.first()?)
    }
    pub fn san(&self, pos: &Chess, count: usize) -> String {
        let mut p = pos.clone();
        let mut out = vec![];
        for uci in self.moves.iter().take(count) {
            let Some(m) = legal(&p, uci) else { break };
            out.push(SanPlus::from_move_and_play_unchecked(&mut p, m).to_string());
        }
        out.join("  ")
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
struct Engine {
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
    fn start() -> Result<Self> {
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
            "setoption name Threads value 2\nsetoption name Hash value 64\nsetoption name MultiPV value 3\nisready"
        )?;
        while this.read()? != "readyok" {}
        Ok(this)
    }
    fn read(&self) -> Result<String> {
        self.output
            .recv_timeout(Duration::from_secs(8))
            .context(tr!("Stockfish не отвечает", "Stockfish is not responding"))
    }
    fn search(&mut self, position: &str, ms: u32) -> Result<Vec<Line>> {
        writeln!(self.input, "position {position}\ngo movetime {ms}")?;
        // Keep the most recent complete iteration, never mix principal variations at different depths.
        let mut lines = Vec::new();
        let mut last = Vec::new();
        loop {
            let s = self.read()?;
            if let Some((ix, line)) = parse(&s) {
                if ix == 1 && !lines.is_empty() {
                    if lines.len() >= last.len() {
                        last = std::mem::take(&mut lines)
                    } else {
                        lines.clear()
                    }
                }
                if ix == lines.len() + 1 {
                    lines.push(line);
                }
            }
            if let Some(best) = s
                .strip_prefix("bestmove ")
                .and_then(|v| v.split_whitespace().next())
            {
                if last.len() > lines.len() && last.iter().any(|l| l.moves[0] == best) {
                    lines = last
                }
                ensure!(
                    !lines.is_empty(),
                    tr!(
                        "Stockfish не вернул оценку",
                        "Stockfish returned no evaluation"
                    )
                );
                if let Some(i) = lines.iter().position(|l| l.moves[0] == best) {
                    lines.swap(0, i)
                }
                return Ok(lines);
            }
        }
    }
}

pub struct Query {
    pub id: u64,
    pub position: String,
    pub ms: u32,
}
pub struct Reply {
    pub id: u64,
    pub lines: Result<Vec<Line>>,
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
                if engine.is_none() {
                    engine = Some(Engine::start()?)
                }
                engine.as_mut().unwrap().search(&q.position, q.ms)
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
    fn native_stockfish_finds_mate() {
        let mut sf = Engine::start().unwrap();
        let lines = sf.search("startpos moves f2f3 e7e5 g2g4", 300).unwrap();
        assert_eq!(lines[0].moves[0], "d8h4");
        assert_eq!(lines[0].score, MATE - 1);
        let fresh = sf.search("startpos", 250).unwrap();
        assert_eq!(fresh.len(), 3);
        assert!(fresh.iter().all(|l| l.first(&Chess::default()).is_some()));
        assert!(!fresh[0].san(&Chess::default(), 4).is_empty());
    }
}
