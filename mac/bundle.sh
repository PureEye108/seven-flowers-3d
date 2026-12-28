#!/bin/bash
# Makes the Mac app (Intel + Apple chip in one file) in out/. Run on a Mac after building both targets.
set -e
cd "$(dirname "$0")/.."
rm -rf out && mkdir out
one() { # program, name, icon, id
  A="out/$2.app/Contents"; mkdir -p "$A/MacOS" "$A/Resources"
  lipo -create -output "$A/MacOS/$1" "target/x86_64-apple-darwin/release/$1" "target/aarch64-apple-darwin/release/$1"
  sips -s format icns "assets/$3.png" --out "$A/Resources/icon.icns" >/dev/null
  cat > "$A/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>$2</string><key>CFBundleDisplayName</key><string>$2</string>
<key>CFBundleIdentifier</key><string>art.pureeye.$4</string><key>CFBundleExecutable</key><string>$1</string>
<key>CFBundleIconFile</key><string>icon</string><key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0.0</string><key>CFBundleVersion</key><string>1.0.0</string>
<key>LSMinimumSystemVersion</key><string>11.0</string><key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
  codesign --force --deep -s - "out/$2.app"
}
one SevenFlowers3D "The Valley of Seven Flowers 3D" flower sevenflowers3d
(cd out && zip -qry Seven-Flowers-3D-Mac.zip "The Valley of Seven Flowers 3D.app")
