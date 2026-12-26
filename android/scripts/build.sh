#!/bin/sh
# Build the app: the Rust library for arm64 first, then gradle. Usage: scripts/build.sh [gradle tasks, default :app:assembleDebug]
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ -z "${JAVA_HOME:-}" ] || ! "$JAVA_HOME/bin/java" -version 2>&1 | grep -q 'version "17'; then JAVA_HOME=$(/usr/libexec/java_home -v 17); fi
ANDROID_HOME=${ANDROID_HOME:-$HOME/Library/Android/sdk}
export JAVA_HOME ANDROID_HOME ANDROID_SDK_ROOT=$ANDROID_HOME
NDK=$(ls -d "$ANDROID_HOME"/ndk/*/ | sort -V | tail -1)
BIN=$(echo "$NDK"toolchains/llvm/prebuilt/*/bin)
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/aarch64-linux-android31-clang"
export CC_aarch64_linux_android="$BIN/aarch64-linux-android31-clang" AR_aarch64_linux_android="$BIN/llvm-ar"
TARGET=${CARGO_TARGET_DIR:-$ROOT/../face/target}
# the rustup toolchain has the android target (a Homebrew cargo and rustc do not): name its compiler, cargo takes the first `rustc` of the PATH otherwise
RUSTC=$(rustup which rustc); export RUSTC
(cd "$ROOT/../face" && CARGO_TARGET_DIR="$TARGET" "$(rustup which cargo)" build --release --offline --target aarch64-linux-android)
mkdir -p "$ROOT/app/src/main/jniLibs/arm64-v8a"
cp "$TARGET/aarch64-linux-android/release/libbabydroid_face.so" "$ROOT/app/src/main/jniLibs/arm64-v8a/"
cd "$ROOT"
exec ./gradlew --no-daemon --offline "${@:-:app:assembleDebug}"
