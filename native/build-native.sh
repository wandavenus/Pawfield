#!/bin/bash
# Builds libpawfield.so (Rust engine staticlib + C JNI shim) for arm64.
set -euo pipefail
cd "$(dirname "$0")"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/workspace/tmp-pitterpat/rustup}"
export CARGO_HOME="${CARGO_HOME:-$HOME/workspace/tmp-pitterpat/cargo}"
NDK="${ANDROID_NDK_HOME:-$HOME/workspace/tools/android-sdk/ndk/28.2.13676358}"
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
TARGET=aarch64-linux-android
API=26
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/${TARGET}${API}-clang"
export CC_aarch64_linux_android="$BIN/${TARGET}${API}-clang"
export AR_aarch64_linux_android="$BIN/llvm-ar"
"$CARGO_HOME/bin/cargo" build --release --target $TARGET
OUT=../app/src/main/jniLibs/arm64-v8a
mkdir -p "$OUT"
"$BIN/${TARGET}${API}-clang" -O2 -fPIC -shared \
  -I"$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include" \
  jni_shim.c \
  "target/$TARGET/release/libpawfield_pitterpat.a" \
  -o "$OUT/libpawfield.so" -lm -ldl -llog
"$BIN/llvm-strip" "$OUT/libpawfield.so"
ls -lh "$OUT/libpawfield.so"
