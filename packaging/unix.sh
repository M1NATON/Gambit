#!/usr/bin/env bash
set -euo pipefail
mkdir -p dist
if [[ $(uname) == Darwin ]]; then
    root=target/package-mac/Applications/Gambit.app/Contents
    bin=$root/MacOS
    res=$root/Resources
    mkdir -p "$bin" "$res"
    cat > "$root/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Gambit</string>
<key>CFBundleExecutable</key><string>gambit</string>
<key>CFBundleIdentifier</key><string>io.github.m1naton.gambit</string>
<key>CFBundleVersion</key><string>0.6.0</string>
<key>CFBundleShortVersionString</key><string>0.6.0</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Gambit.icns</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
    mkdir -p target/Gambit.iconset
    for s in 16 32 128 256 512; do
      for scale in 1 2; do
        suffix=""; if [[ $scale == 2 ]]; then suffix=@2x; fi
        size=$((s * scale))
        sips -s format png -z "$size" "$size" gambit.ico --out "target/Gambit.iconset/icon_${s}x${s}${suffix}.png"
      done
    done
    iconutil -c icns target/Gambit.iconset -o "$res/Gambit.icns"
else
    root=target/package-deb
    bin=$root/opt/gambit
    res=$bin
    mkdir -p "$bin" "$root/DEBIAN" "$root/usr/share/applications" "$root/usr/share/icons/hicolor/scalable/apps"
    cp assets/logo.svg "$root/usr/share/icons/hicolor/scalable/apps/gambit.svg"
    cat > "$root/usr/share/applications/gambit.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Gambit
Name[ru]=Гамбит
Exec=/opt/gambit/gambit
Icon=gambit
Categories=Game;BoardGame;
EOF
    cat > "$root/DEBIAN/control" <<'EOF'
Package: gambit-chess
Version: 0.6.0
Section: games
Priority: optional
Architecture: amd64
Maintainer: M1NATON <123746211+M1NATON@users.noreply.github.com>
Depends: libc6 (>= 2.39), libxkbcommon-x11-0, libx11-xcb1, libxcb1, libfontconfig1, libvulkan1, libasound2t64, libssl3t64
Description: Offline chess coach with Stockfish 19 and Syzygy
EOF
fi
(cd engine/syzygy && shasum -a 256 -c SHA256SUMS)
cp target/release/gambit engine/stockfish/stockfish "$bin/"
mkdir -p "$res/Stockfish-source"
cp -R engine/stockfish/src "$res/Stockfish-source/"
if [[ -d engine/stockfish/scripts ]]; then cp -R engine/stockfish/scripts "$res/Stockfish-source/"; fi
cp -R engine/syzygy "$res/"
mkdir -p "$res/docs"
cp docs/*.md "$res/docs/"
cp README.md LICENSE licenses/*.txt engine/stockfish/{AUTHORS,Copying.txt} "$res/"
if [[ $(uname) == Darwin ]]; then
    codesign --force --sign - "$bin/stockfish"
    codesign --force --sign - target/package-mac/Applications/Gambit.app
    codesign --verify --deep --strict target/package-mac/Applications/Gambit.app
    pkgbuild --root target/package-mac --identifier io.github.m1naton.gambit --version 0.6.0 --install-location / "dist/Gambit-macOS-$(uname -m).pkg"
else
    dpkg-deb --build --root-owner-group "$root" dist/Gambit-Linux-amd64.deb
    dpkg-deb --info dist/*.deb
fi
