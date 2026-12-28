# Gambit · Гамбит

[![Desktop builds](https://github.com/M1NATON/Gambit/actions/workflows/build.yml/badge.svg)](https://github.com/M1NATON/Gambit/actions/workflows/build.yml)
[![GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

**Learn chess offline.** Play against Stockfish 19, ask for a hint and step through a better continuation after a mistake. Everything runs on your desktop, including the coach. No subscription or account. The optional update check contacts GitHub on startup.

[Download](https://github.com/M1NATON/Gambit/releases/latest) · [Getting started](docs/guide.en.md) · [Руководство на русском](docs/guide.ru.md)

![Gambit showing a knight development hint on the board](docs/coach.png)

## Install

Choose the installer in [Releases](https://github.com/M1NATON/Gambit/releases). Each package includes the engine, 3- and 4-piece endgame tables and both languages. The release packages are unsigned by a trusted publisher. Windows and macOS may display a warning.

| Platform | Package | Start |
| --- | --- | --- |
| Windows x64 | `Gambit-Windows-x64-Setup.exe` | Install for your account, then open Gambit from Start. |
| macOS on Apple silicon | `Gambit-macOS-arm64.pkg` | Run Installer, then open Gambit in Applications. |
| Ubuntu 24.04 x64 | `Gambit-Linux-amd64.deb` | Run `sudo apt install ./Gambit-Linux-amd64.deb` and open Gambit from Games. Requires X11 or XWayland and Vulkan. |

Choose **English** or **Русский** on the welcome screen or in Settings. Existing profiles can reopen the introduction under **Настройки → Как играть**.

## Practice

- **Play** at a target Elo, use four presets, choose adaptive play or share the board locally.
- **Play without coaching** via **New game → Computer → No coach**. Click the level next to Stockfish to switch during a game. Review remains available on demand.
- **Ask for a hint** to get an idea first. Ask again for the move, an arrow and a sample continuation. Auto time gives the coach up to two seconds per hint at every difficulty.
- **Explore the plan** to see up to three moves for your side, with possible replies and the idea behind each step. Select a step to see it on the board.
- **Compare lines** after a mistake to see what your move allows and how another move changes the position. Replay either continuation without changing your game.
- **Review** completed games, revisit mistakes, practice mate in one and export PGN.
- **Study endgames** with local Syzygy tables, a draw counter and draw offers.

Stockfish evaluates up to three lines over UCI. Rust code turns checks, captures, attacks, development and material changes into coaching messages. Search is time-limited, so suggestions can change. The Elo range is a practice estimate from your unassisted moves.

## Engine and updates

**New game → By Elo** offers Stockfish targets from 1320 to 3190 and approximate training presets from 400 to 1200. The coach runs an independent search without the opponent's strength limit. Timing and hardware affect playing strength.

**Settings → Engine** controls CPU threads, hash memory, search time and depth. **Settings → Updates** checks stable GitHub Releases on startup by default. Download and opening the installer are separate actions. Size and SHA-256 are checked against GitHub release metadata. Turn startup checks off for fully offline play. Versions before 0.4.0 require a manual upgrade.

## Build from source

Install stable Rust, Python 3.12 and platform build tools. Use MSVC and the Windows SDK on Windows, Xcode on macOS, or the Linux packages in the [workflow](.github/workflows/build.yml).

```sh
python packaging/engine.py
cargo test --release --locked
cargo run --release --locked
```

The Python script downloads the official Stockfish 19 archive for the host and checks its SHA-256 digest. Network access is needed for initial setup only. Run `cargo build --release --locked` before `bash packaging/unix.sh`. On Windows run `./package.ps1`, then compile `packaging/gambit.iss` with Inno Setup 6. Output goes to `dist/`.

## Credits

Gambit is licensed under [GPL-3.0-or-later](LICENSE). Built with [GPUI Kit](https://github.com/longbridge/gpui-kit), shakmaty and shakmaty-syzygy. [Stockfish 19](https://github.com/official-stockfish/Stockfish/tree/sf_19) runs in a separate process. See the [official release](https://github.com/official-stockfish/Stockfish/releases/tag/sf_19) for matching sources and builds. [Syzygy tables](https://tablebase.lichess.ovh/tables/standard/) are checked against the bundled manifest. [Lucide license](licenses/lucide-react.txt).
