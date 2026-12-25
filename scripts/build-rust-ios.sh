#!/bin/bash
# 把 Rust 核心编译成 iOS 静态库：vloc/build/ios/libvloc_core.a
set -euo pipefail

if [ "${SKIP_RUST_BUILD:-0}" = "1" ]; then
  echo "⏭️ SKIP_RUST_BUILD=1，跳过 Rust 编译"
  exit 0
fi

cd "$(dirname "$0")/../core"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
export PATH="$HOME/.cargo/bin:$PATH"

# Xcode 构建阶段调用时会带 PLATFORM_NAME；手动调用默认真机
PLATFORM="${PLATFORM_NAME:-iphoneos}"
if [ "$PLATFORM" = "iphonesimulator" ]; then
  TARGET=aarch64-apple-ios-sim
else
  TARGET=aarch64-apple-ios
fi

# Xcode 环境变量会干扰 cargo 的 host 构建（build.rs），清掉
env -u SDKROOT -u IPHONEOS_DEPLOYMENT_TARGET -u PLATFORM_NAME \
  IPHONEOS_DEPLOYMENT_TARGET=17.0 \
  cargo build --release --lib --target "$TARGET"

OUT="../build/ios"
mkdir -p "$OUT"
cp "target/$TARGET/release/libvloc_core.a" "$OUT/libvloc_core.a"
echo "✅ $OUT/libvloc_core.a ($TARGET)"
