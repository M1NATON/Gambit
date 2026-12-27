# Gambit · Гамбит

Offline chess training with a local Stockfish 19 engine, move-by-move feedback, adaptive play and Syzygy endgames. Built in Rust with GPUI Kit. No account or subscription.

[Русское руководство](docs/guide.ru.md) · [Stockfish 19 source](https://github.com/official-stockfish/Stockfish/tree/sf_19) · [GPL-3.0](LICENSE)

## Build

Install stable Rust, Python 3.12 and native GPUI dependencies (see the [desktop workflow](.github/workflows/build.yml)). Run from the repository root.

```sh
python packaging/engine.py
cargo run --release --locked
```

Stockfish runs as a separate process over UCI. Its official release archive is verified before extraction. Syzygy files are from the [Lichess archive](https://tablebase.lichess.ovh/tables/standard/). Icon credits in [licenses](licenses/lucide-react.txt).
