$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed' }
    $dir = New-Item -ItemType Directory -Force -Path 'dist/Gambit'
    Copy-Item -LiteralPath 'target/release/gambit.exe' -Destination "$dir/Gambit.exe"
    Copy-Item -LiteralPath 'engine/stockfish/stockfish-windows-x86-64-universal.exe' -Destination "$dir/stockfish.exe"
    Copy-Item -LiteralPath 'README.md','LICENSE','licenses/lucide-react.txt','engine/stockfish/Copying.txt' -Destination $dir
    Copy-Item -LiteralPath 'engine/stockfish/AUTHORS' -Destination "$dir/Stockfish-AUTHORS.txt"
    $sources=New-Item -ItemType Directory -Force -Path "$dir/Stockfish-source"
    Copy-Item -LiteralPath 'engine/stockfish/src' -Recurse -Force -Destination $sources
    if (Test-Path engine/stockfish/scripts) { Copy-Item -LiteralPath 'engine/stockfish/scripts' -Recurse -Force -Destination $sources }
    $docs=New-Item -ItemType Directory -Force -Path "$dir/docs"
    Copy-Item -Path 'docs/*.md' -Destination $docs
    $tables=New-Item -ItemType Directory -Force -Path "$dir/syzygy"
    foreach ($line in Get-Content -LiteralPath 'engine/syzygy/SHA256SUMS') {
        $hash,$name=$line -split '\s+'
        $file="engine/syzygy/$name"
        if ((Get-FileHash -LiteralPath $file).Hash -ne $hash) {throw "Invalid table: $name"}
        Copy-Item -LiteralPath $file -Destination $tables
    }
    Copy-Item -LiteralPath 'engine/syzygy/SHA256SUMS' -Destination $tables
    Write-Output "Ready: $dir/Gambit.exe"
} finally {
    Pop-Location
}
