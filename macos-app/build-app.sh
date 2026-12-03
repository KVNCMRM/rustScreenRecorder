#!/bin/sh
# Builds the SwiftUI shell and packages it into a minimal .app bundle
# (SwiftPM has no Xcode-style app-bundling step of its own).
set -e
cd "$(dirname "$0")"

swift build

APP="build/rustScreenRecorderApp.app"
mkdir -p "$APP/Contents/MacOS"
cp Resources/Info.plist "$APP/Contents/Info.plist"
cp .build/debug/rustScreenRecorderApp "$APP/Contents/MacOS/rustScreenRecorderApp"

echo "Built $APP"
