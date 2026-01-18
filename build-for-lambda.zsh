#!/usr/bin/env bash
set -euo pipefail

#######################################
# Config
#######################################
FUNCTION_NAME="lambda-rust-template"
OUTPUT_ZIP="lambda.zip"
ARCH="${1:-arm64}" # default: arm64, pass "x86_64" to override

#######################################
# Helpers
#######################################
err() {
  echo "❌ $1" >&2
  exit 1
}

info() {
  echo "ℹ️  $1"
}

#######################################
# Checks
#######################################
command -v cargo >/dev/null 2>&1 || err "cargo is not installed"
command -v zip >/dev/null 2>&1 || err "zip is not installed"
command -v cargo-lambda >/dev/null 2>&1 || err "cargo-lambda is not installed. Install with: cargo install cargo-lambda"

#######################################
# Build
#######################################
info "Building Lambda ($ARCH)..."

if [[ "$ARCH" == "arm64" ]]; then
  cargo lambda build --release --arm64
elif [[ "$ARCH" == "x86_64" ]]; then
  cargo lambda build --release
else
  err "Unsupported architecture: $ARCH (use arm64 or x86_64)"
fi

#######################################
# Validate output
#######################################
BOOTSTRAP_PATH="./target/lambda/${FUNCTION_NAME}/bootstrap"

[[ -f "$BOOTSTRAP_PATH" ]] || err "Build succeeded but bootstrap not found at: $BOOTSTRAP_PATH"

#######################################
# Package
#######################################
info "Packaging Lambda..."

rm -f "$OUTPUT_ZIP"
zip -j "$OUTPUT_ZIP" "$BOOTSTRAP_PATH"

info "✅ Done!"
info "Output: $OUTPUT_ZIP"
