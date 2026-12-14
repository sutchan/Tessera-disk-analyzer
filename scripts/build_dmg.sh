#!/usr/bin/env bash
# 构建 macOS DMG 安装包（仅 macOS 可运行）。
#
# 用法：
#   scripts/build_dmg.sh --bin-dir target/aarch64-apple-darwin/release \
#       --version 0.4.4 --out dist/tessera-0.4.4-macos-arm64.dmg
#
# 可选环境变量（存在时启用对应步骤）：
#   CSC_LINK                     Developer ID Application 证书（base64 的 p12）
#   CSC_KEY_PASSWORD             p12 口令
#   APPLE_NOTARY_PROFILE         notarytool keychain 配置名（用于公证）
#   APPLE_NOTARY_TEAM_ID         Apple Team ID
#
# 无凭据时产出未签名、未公证的 DMG，并在文件名与 Release 说明中明确标注。

set -euo pipefail

BIN_DIR=""
VERSION=""
OUT=""
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bin-dir) BIN_DIR="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    *) echo "未知参数：$1" >&2; exit 2 ;;
  esac
done

if [[ -z "$BIN_DIR" || -z "$VERSION" || -z "$OUT" ]]; then
  echo "用法：$0 --bin-dir <dir> --version <semver> --out <file.dmg>" >&2
  exit 2
fi

BIN_DIR="$(cd "$BIN_DIR" && pwd)"
mkdir -p "$(dirname "$OUT")"
OUT="$(cd "$(dirname "$OUT")" && pwd)/$(basename "$OUT")"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

APP="$STAGE/Tessera.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

# ---- 应用包内容 -----------------------------------------------------------
cp "$BIN_DIR/tessera" "$APP/Contents/MacOS/tessera"
cp "$BIN_DIR/tessera-cli" "$APP/Contents/MacOS/tessera-cli"
chmod +x "$APP/Contents/MacOS/tessera" "$APP/Contents/MacOS/tessera-cli"
cp "$REPO_ROOT/LICENSE" "$APP/Contents/Resources/LICENSE"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Tessera</string>
  <key>CFBundleDisplayName</key><string>Tessera</string>
  <key>CFBundleIdentifier</key><string>cn.tessera.diskanalyzer</string>
  <key>CFBundleExecutable</key><string>tessera</string>
  <key>CFBundleIconFile</key><string>tessera.icns</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>MIT License. Tessera Project.</string>
</dict>
</plist>
PLIST

# ---- 图标 (.icns) ---------------------------------------------------------
ICONSET="$STAGE/Tessera.iconset"
mkdir -p "$ICONSET"
BRAND="$REPO_ROOT/assets/brand"
cp "$BRAND/tessera-icon-16.png" "$ICONSET/icon_16x16.png"
cp "$BRAND/tessera-icon-32.png" "$ICONSET/icon_16x16@2x.png"
cp "$BRAND/tessera-icon-32.png" "$ICONSET/icon_32x32.png"
cp "$BRAND/tessera-icon-64.png" "$ICONSET/icon_32x32@2x.png"
cp "$BRAND/tessera-icon-64.png" "$ICONSET/icon_64x64.png"
cp "$BRAND/tessera-icon-128.png" "$ICONSET/icon_128x128.png"
cp "$BRAND/tessera-icon-256.png" "$ICONSET/icon_128x128@2x.png"
cp "$BRAND/tessera-icon-256.png" "$ICONSET/icon_256x256.png"
cp "$BRAND/tessera-icon-512.png" "$ICONSET/icon_256x256@2x.png"
cp "$BRAND/tessera-icon-512.png" "$ICONSET/icon_512x512.png"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/tessera.icns"

# ---- 签名 -----------------------------------------------------------------
SIGNED="no"
if [[ -n "${CSC_LINK:-}" ]]; then
  P12="$STAGE/identity.p12"
  echo "$CSC_LINK" | base64 --decode > "$P12"
  security create-keychain -p tessera-signing "$STAGE/build.keychain" >/dev/null 2>&1 || true
  security set-keychain-settings -lut 21600 "$STAGE/build.keychain" >/dev/null 2>&1 || true
  security unlock-keychain -p "$(cat "$STAGE/build.keychain" 2>/dev/null || echo tessera)" \
    "$STAGE/build.keychain" >/dev/null 2>&1 || true
  security import "$P12" -k "$STAGE/build.keychain" -P "${CSC_KEY_PASSWORD:-}" \
    -T /usr/bin/codesign -T /usr/bin/notarytool >/dev/null
  security list-keychain -d user -s "$STAGE/build.keychain" login.keychain-db >/dev/null
  codesign --force --deep --options runtime --timestamp \
    --sign "Developer ID Application" "$APP"
  codesign --verify --deep --strict --verbose=2 "$APP"
  SIGNED="yes"
else
  echo "[dmg] 未提供 CSC_LINK，跳过签名（产物未签名）"
fi

# ---- 生成 DMG -------------------------------------------------------------
DMG_ROOT="$STAGE/dmg"
mkdir -p "$DMG_ROOT"
cp -R "$APP" "$DMG_ROOT/Tessera.app"
ln -s /Applications "$DMG_ROOT/Applications"

hdiutil create -volname "Tessera ${VERSION}" -srcfolder "$DMG_ROOT" \
  -ov -format UDZO "$OUT" >/dev/null

# ---- 公证 -----------------------------------------------------------------
# 凭据齐全时默认使用 CI 注册的 tessera-notary 配置；否则跳过公证。
if [[ -z "${APPLE_NOTARY_PROFILE:-}" && -n "${APPLE_ID:-}" && -n "${APPLE_TEAM_ID:-}" && -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ]]; then
  APPLE_NOTARY_PROFILE="tessera-notary"
fi

if [[ -n "${APPLE_NOTARY_PROFILE:-}" ]]; then
  xcrun notarytool submit "$OUT" --keychain-profile "$APPLE_NOTARY_PROFILE" \
    --wait --timeout 30m
  xcrun stapler staple "$OUT"
  echo "[dmg] 公证与装订已完成"
else
  echo "[dmg] 未提供 APPLE_NOTARY_PROFILE，跳过公证（产物未公证）"
fi

echo "[dmg] 产物：$OUT（$(stat -f%z "$OUT") 字节，已签名：$SIGNED）"
