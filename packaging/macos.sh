#!/bin/bash
# Builds dist/AntColony.app and dist/AntColony-macos.zip.
#
# Usage: packaging/macos.sh [target...]
# Without a target: for this Mac only. With several, one application runs on all of them:
#   packaging/macos.sh aarch64-apple-darwin x86_64-apple-darwin
set -euo pipefail
cd "$(dirname "$0")/.."

# The oldest macOS that Rust supports on Apple processors.
export MACOSX_DEPLOYMENT_TARGET=11.0
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
target_dir=${CARGO_TARGET_DIR:-target}
app=dist/AntColony.app

programs=()
if [ $# -eq 0 ]; then
    cargo build --release --locked -p forage_viz --features desktop
    programs+=("$target_dir/release/forage_viz")
fi
for target in "$@"; do
    cargo build --release --locked -p forage_viz --features desktop --target "$target"
    programs+=("$target_dir/$target/release/forage_viz")
done

rm -rf "$app" dist/AntColony-macos.zip
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create "${programs[@]}" -output "$app/Contents/MacOS/AntColony"
cp assets/icon/icon.icns LICENSE assets/fonts/OFL.txt "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>AntColony</string>
    <key>CFBundleDisplayName</key><string>AntColony</string>
    <key>CFBundleIdentifier</key><string>io.github.jul1111.antcolony</string>
    <key>CFBundleExecutable</key><string>AntColony</string>
    <key>CFBundleIconFile</key><string>icon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.education</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
# Signed for this computer only: Apple does not know the author (see the README).
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" dist/AntColony-macos.zip
echo "dist/AntColony-macos.zip"
