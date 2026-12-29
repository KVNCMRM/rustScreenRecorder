#!/bin/sh
# Builds the SwiftUI shell and packages it into a minimal .app bundle
# (SwiftPM has no Xcode-style app-bundling step of its own).
set -e
cd "$(dirname "$0")"

swift build

APP="build/rustScreenRecorderApp.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp Resources/Info.plist "$APP/Contents/Info.plist"
cp Resources/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
cp .build/debug/rustScreenRecorderApp "$APP/Contents/MacOS/rustScreenRecorderApp"
rm -rf "$APP/Contents/Resources/rustScreenRecorderApp_rustScreenRecorderApp.bundle"
cp -R .build/debug/rustScreenRecorderApp_rustScreenRecorderApp.bundle "$APP/Contents/Resources/rustScreenRecorderApp_rustScreenRecorderApp.bundle"

echo "Built $APP"
