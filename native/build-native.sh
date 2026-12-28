#!/bin/bash
# Builds libpawfield.so (Rust engine staticlib + C JNI shim) for arm64.
set -euo pipefail
cd "$(dirname "$0")"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/workspace/tmp-pitterpat/rustup}"
export CARGO_HOME="${CARGO_HOME:-$HOME/workspace/tmp-pitterpat/cargo}"
NDK="${ANDROID_NDK_HOME:-$HOME/workspace/tools/android-sdk/ndk/30.0.16248370}"
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
TARGET=aarch64-linux-android
API=26
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/${TARGET}${API}-clang"
export CC_aarch64_linux_android="$BIN/${TARGET}${API}-clang"
export AR_aarch64_linux_android="$BIN/llvm-ar"
"$CARGO_HOME/bin/cargo" build --release --locked --target $TARGET
OUT=../app/src/main/jniLibs/arm64-v8a
mkdir -p "$OUT"
# Ekspor cuma boundary JNI (version script), build-id sha1, dan
# alignment LOAD 16 KiB eksplisit (panduan skill rust-android-build).
"$BIN/${TARGET}${API}-clang" -O2 -fPIC -shared \
  -Wl,--version-script=exports.map \
  -Wl,--build-id=sha1 \
  -Wl,-z,max-page-size=16384 \
  -I"$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include" \
  jni_shim.c \
  "target/$TARGET/release/libpawfield_pitterpat.a" \
  -o "$OUT/libpawfield.so" -lm -ldl -llog
"$BIN/llvm-strip" "$OUT/libpawfield.so"
ls -lh "$OUT/libpawfield.so"
