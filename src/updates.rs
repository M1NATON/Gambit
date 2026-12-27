use crate::Gambit;
use anyhow::{Context as _, Result, ensure};
use gpui_kit::Context;
use reqwest::blocking::Client;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    process::Command,
    time::Duration,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/M1NATON/Gambit/releases/latest";
const ROOT: &str = "https://github.com/M1NATON/Gambit/releases/download";
fn package() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("Gambit-Windows-x64-Setup.exe"),
        ("macos", "aarch64") => Ok("Gambit-macOS-arm64.pkg"),
        ("linux", "x86_64") => Ok("Gambit-Linux-amd64.deb"),
        _ => anyhow::bail!("Unsupported platform"),
    }
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
#[derive(Clone)]
pub struct Package {
    pub version: Version,
    pub size: u64,
    hash: String,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Task {
    Check,
    Download,
    Install,
}
pub enum State {
    Idle,
    Checking,
    Current,
    Available(Package),
    Downloading,
    Ready(Package),
    Failed(Task),
    Launched,
}
impl State {
    pub fn available(&self) -> bool {
        matches!(self, Self::Available(_) | Self::Ready(_))
    }
}
fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("Gambit/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.previous().len() < 5
                && a.url().scheme() == "https"
                && matches!(
                    a.url().host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                    )
                )
            {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()?)
}
fn select(bytes: &[u8], current: &Version) -> Result<Option<Package>> {
    let r: Release = serde_json::from_slice(bytes)?;
    let version = Version::parse(r.tag_name.strip_prefix('v').context("tag")?)?;
    if r.draft
        || r.prerelease
        || !version.pre.is_empty()
        || !version.build.is_empty()
        || version <= *current
    {
        return Ok(None);
    }
    let name = package()?;
    let a = r
        .assets
        .into_iter()
        .find(|a| a.name == name)
        .context("package")?;
    let digest = a.digest.context("digest")?;
    let hash = digest.strip_prefix("sha256:").context("algorithm")?;
    ensure!(
        hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && (1..=512 * 1024 * 1024).contains(&a.size),
        "bad metadata"
    );
    Ok(Some(Package {
        version,
        size: a.size,
        hash: hash.to_ascii_lowercase(),
    }))
}
fn check() -> Result<State> {
    let mut buf = Vec::new();
    client()?
        .get(API)
        .timeout(Duration::from_secs(15))
        .send()?
        .error_for_status()?
        .take(2_000_000)
        .read_to_end(&mut buf)?;
    Ok(select(&buf, &Version::parse(VERSION)?)?.map_or(State::Current, State::Available))
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(result, "{b:02x}").unwrap();
    }
    result
}
fn verified(mut input: impl Read, mut out: impl Write, p: &Package) -> Result<()> {
    let mut h = Sha256::new();
    let mut total = 0;
    let mut buf = [0; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(total <= p.size, "too large");
        h.update(&buf[..n]);
        out.write_all(&buf[..n])?;
    }
    out.flush()?;
    ensure!(
        total == p.size && hex(&h.finalize()) == p.hash,
        "invalid digest"
    );
    Ok(())
}
impl Package {
    fn path(&self) -> Result<PathBuf> {
        Ok(crate::game::Library::path()
            .with_file_name("updates")
            .join(self.version.to_string())
            .join(package()?))
    }
    fn download(self) -> Result<State> {
        let path = self.path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.part", fastrand::u64(..)));
        let url = format!("{ROOT}/v{}/{}", self.version, package()?);
        let response = client()?
            .get(url)
            .timeout(Duration::from_secs(600))
            .send()?
            .error_for_status()?;
        let file = fs::File::create_new(&tmp)?;
        if let Err(e) = verified(response, file, &self).and_then(|_| Ok(fs::rename(&tmp, path)?)) {
            let _ = fs::remove_file(tmp);
            return Err(e);
        }
        Ok(State::Ready(self))
    }
    fn install(self) -> Result<State> {
        let path = self.path()?;
        verified(fs::File::open(&path)?, std::io::sink(), &self)?;
        #[cfg(windows)]
        Command::new(path).spawn()?;
        #[cfg(target_os = "macos")]
        Command::new("open").arg(path).spawn()?;
        #[cfg(target_os = "linux")]
        ensure!(
            Command::new("xdg-open").arg(path).status()?.success(),
            "open"
        );
        Ok(State::Launched)
    }
}
impl Gambit {
    pub fn run_update(&mut self, task: Task, cx: &mut Context<Self>) {
        let pkg = match (&self.update, task) {
            (State::Available(p), Task::Download) | (State::Ready(p), Task::Install) => {
                Some(p.clone())
            }
            (State::Checking | State::Downloading, _) => return,
            (_, Task::Check) => None,
            _ => return,
        };
        self.update = if task == Task::Check {
            State::Checking
        } else {
            State::Downloading
        };
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let result = match (task, pkg) {
                (Task::Download, Some(p)) => p.download(),
                (Task::Install, Some(p)) => p.install(),
                _ => check(),
            };
            let _ = tx.send_blocking(result.unwrap_or(State::Failed(task)));
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(state) = rx.recv().await {
                let _ = weak.update(cx, |this, cx| {
                    this.update = state;
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_matching_release_only() {
        let mut r = serde_json::json!({"draft":false,"prerelease":false,"tag_name":"v0.10.0","assets":[{"name":package().unwrap(),"size":3,"digest":format!("sha256:{}","a".repeat(64))}]});
        let parse = |r: &serde_json::Value| {
            select(
                &serde_json::to_vec(r).unwrap(),
                &Version::parse("0.9.0").unwrap(),
            )
        };
        assert!(parse(&r).unwrap().is_some());
        r["prerelease"] = true.into();
        assert!(parse(&r).unwrap().is_none());
        r["prerelease"] = false.into();
        r["tag_name"] = "v0.8.0".into();
        assert!(parse(&r).unwrap().is_none());
        r["tag_name"] = "v1.0.0".into();
        r["assets"][0]["digest"] = serde_json::Value::Null;
        assert!(parse(&r).is_err());
        r["assets"][0]["name"] = "bad.exe".into();
        assert!(parse(&r).is_err());
    }
    #[test]
    fn reject_corruption_and_truncation() {
        let p = Package {
            version: Version::new(1, 0, 0),
            size: 3,
            hash: hex(&Sha256::digest(b"abc")),
        };
        assert!(verified(&b"abc"[..], std::io::sink(), &p).is_ok());
        for bytes in ["ab", "abd", "abcd"] {
            assert!(verified(bytes.as_bytes(), std::io::sink(), &p).is_err());
        }
    }
    #[test]
    #[ignore = "requires GitHub network access"]
    fn live_release() {
        let bytes = client()
            .unwrap()
            .get(API)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .bytes()
            .unwrap();
        let p = select(&bytes, &Version::new(0, 0, 0)).unwrap().unwrap();
        assert!(matches!(p.download().unwrap(), State::Ready(_)));
    }
}
