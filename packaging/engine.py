"""Fetch the official Stockfish 19 binary for this host and verify its archive."""
import hashlib
import pathlib
import platform
import shutil
import tarfile
import tempfile
import urllib.request
import zipfile

builds = {
    "Windows": ("windows-x86-64-universal.zip", "3c8bf1f9ea66a09350a40df4f632288285ac206d99f33ab5842c408fc30b48a7"),
    "Linux": ("linux-x86-64-universal.tar.gz", "9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f"),
    "Darwin": ("macos-universal.tar.gz", "a1f0e3bcc5a6927a11fe6fc8e54a779754645f3c2bae2cf13420fd1957adaa77"),
}
name, digest = builds[platform.system()]
archive = "stockfish-" + name
out = pathlib.Path("engine/stockfish")
out.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory() as tmp:
    path = pathlib.Path(tmp) / archive
    urllib.request.urlretrieve("https://github.com/official-stockfish/Stockfish/releases/download/sf_19/" + archive, path)
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise SystemExit("Stockfish checksum mismatch")
    if name.endswith(".zip"):
        with zipfile.ZipFile(path) as z:
            z.extractall(tmp)
        binary = "stockfish-windows-x86-64-universal.exe"
    else:
        with tarfile.open(path) as t:
            t.extractall(tmp, filter="data")
        binary = "stockfish"
    root = pathlib.Path(tmp) / "stockfish"
    exe, = [p for p in root.glob("stockfish-*") if p.is_file()]
    shutil.copyfile(exe, out / binary)
    (out / binary).chmod(0o755)
    for folder in ("src", "scripts"):
        if (root / folder).exists():
            shutil.copytree(root / folder, out / folder, dirs_exist_ok=True)
    for file in ("AUTHORS", "Copying.txt"):
        shutil.copyfile(root / file, out / file)
