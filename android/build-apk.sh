#!/usr/bin/env bash
# Bygger debug-APK på Linux aarch64 (t.ex. Oracle-servern) med verktygen i .toolchain/.
# Googles aapt2 finns bara för x86_64, så en arm64-aapt2 används via aapt2FromMavenOverride.
set -euo pipefail
cd "$(dirname "$0")"
. ./env.sh
extra=()
if [ "$(uname -m)" = "aarch64" ]; then
  extra+=("-Pandroid.aapt2FromMavenOverride=$PWD/.toolchain/aapt2-arm64/aapt2")
fi
[ $# -eq 0 ] && set -- testDebugUnitTest assembleDebug
./gradlew --no-daemon "${extra[@]}" "$@"
