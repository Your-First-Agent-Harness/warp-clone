#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)"
TARGET="$(rustc -vV | sed -n 's/^host: //p')"
OUT_DIR="${OUT_DIR:-$ROOT_DIR/dist}"
PACKAGE="termblock-${VERSION}-${TARGET}"
STAGING="$(mktemp -d "${TMPDIR:-/tmp}/termblock-package.XXXXXX")"
trap 'rm -rf "$STAGING"' EXIT

mkdir -p "$OUT_DIR"
(cd "$ROOT_DIR" && cargo build --release)

mkdir -p "$STAGING/$PACKAGE"
install -m 0755 "$ROOT_DIR/target/release/termblock" "$STAGING/$PACKAGE/termblock"
cp "$ROOT_DIR/README.md" "$ROOT_DIR/LICENSE" "$ROOT_DIR/THIRD_PARTY_NOTICES.md" "$STAGING/$PACKAGE/"

ARCHIVE="$OUT_DIR/$PACKAGE.tar.gz"
rm -f "$ARCHIVE" "$ARCHIVE.sha256"
 tar -C "$STAGING" -czf "$ARCHIVE" "$PACKAGE"
shasum -a 256 "$ARCHIVE" > "$ARCHIVE.sha256"

VERIFY="$(mktemp -d "${TMPDIR:-/tmp}/termblock-verify.XXXXXX")"
trap 'rm -rf "$STAGING" "$VERIFY"' EXIT
 tar -xzf "$ARCHIVE" -C "$VERIFY"
OUTPUT="$("$VERIFY/$PACKAGE/termblock" --selftest)"
test "$OUTPUT" = "termblock selftest OK"
printf 'release archive: %s\nsha256: %s\nlocal execution: %s\n' \
  "$ARCHIVE" "$(cut -d ' ' -f 1 "$ARCHIVE.sha256")" "$OUTPUT"
