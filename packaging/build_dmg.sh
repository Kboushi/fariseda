#!/bin/zsh
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="FarisEDA"
BUNDLE_ID="com.fariseda.FarisEDA"
BIN_NAME="fariseda"
VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -1)"
VERSION="${VERSION:-0.1.0}"
ARCH="$(uname -m)"
DIST="$ROOT/dist"
BUILD="$ROOT/build"
ICON_SRC="$ROOT/crates/fariseda-app/assets/icon.png"
ICONSET="$BUILD/icon.iconset"
ICON="$BUILD/AppIcon.icns"
STAGE="$BUILD/dmg"
RW_DMG="$BUILD/$APP_NAME-rw.dmg"
DMG="$DIST/$APP_NAME-$VERSION-$ARCH.dmg"
APP="$DIST/$APP_NAME.app"

for tool in cargo sips iconutil hdiutil codesign; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "缺少工具：$tool" >&2
    exit 1
  fi
done

if [ -d "/Volumes/$APP_NAME" ]; then
  echo "检测到 /Volumes/$APP_NAME 已挂载，请先推出它再重新运行。" >&2
  exit 1
fi

echo "==> 编译 release 二进制（Rust）"
cd "$ROOT"
cargo build --release -p fariseda-app

echo "==> 生成应用图标 AppIcon.icns"
rm -rf "$ICONSET" "$ICON"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$ICON_SRC" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size * 2))" "$((size * 2))" "$ICON_SRC" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$ICON"

echo "==> 组装 $APP_NAME.app"
rm -rf "$APP" "$STAGE" "$RW_DMG"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/release/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
cp "$ICON" "$APP/Contents/Resources/AppIcon.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>$APP_NAME</string>
  <key>CFBundleDisplayName</key>
  <string>$APP_NAME</string>
  <key>CFBundleIdentifier</key>
  <string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key>
  <string>$BIN_NAME</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>$VERSION</string>
  <key>CFBundleVersion</key>
  <string>$VERSION</string>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.developer-tools</string>
</dict>
</plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"

echo "==> 临时签名并校验"
codesign --force --deep -s - "$APP"
codesign --verify --deep --strict "$APP"

echo "==> 准备 DMG 内容"
mkdir -p "$DIST" "$STAGE"
cp -R "$APP" "$STAGE/$APP_NAME.app"
ln -s /Applications "$STAGE/Applications"

echo "==> 生成可读写 DMG 并设置 Finder 窗口布局"
hdiutil create -volname "$APP_NAME" -srcfolder "$STAGE" -ov -format UDRW -fs HFS+ "$RW_DMG" >/dev/null
MOUNT_DIR="$(hdiutil attach -noverify -noautoopen -readwrite "$RW_DMG" | tail -1 | awk -F'\t' '{print $NF}')"
if [ -d "$MOUNT_DIR" ]; then
  osascript <<APPLESCRIPT >/dev/null 2>&1 || true
tell application "Finder"
  tell disk "$APP_NAME"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {300, 164, 960, 612}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 128
    set position of item "$APP_NAME.app" of container window to {170, 195}
    set position of item "Applications" of container window to {490, 195}
    update without registering applications
    delay 1
    close
  end tell
end tell
APPLESCRIPT
  sleep 1
  if ! hdiutil detach "$MOUNT_DIR" >/dev/null 2>&1; then
    sleep 2
    hdiutil detach "$MOUNT_DIR" -force >/dev/null 2>&1 || true
  fi
fi

echo "==> 压缩为只读 DMG：$DMG"
rm -f "$DMG"
hdiutil convert "$RW_DMG" -format UDZO -imagekey zlib-level=9 -o "$DMG" >/dev/null
rm -f "$RW_DMG"

echo
echo "构建完成："
ls -lh "$DMG"
echo "SHA-256：$(shasum -a 256 "$DMG" | awk '{print $1}')"
