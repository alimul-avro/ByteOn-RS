#!/usr/bin/env bash
# Runs once when the Codespace is created. Keeps all build settings inside the
# container, so a local Windows checkout is not changed.
set -euo pipefail

TARGET="x86_64-pc-windows-gnu"
CONFIG_DIR="${HOME}/.cargo"
mkdir -p "${CONFIG_DIR}"

cat > "${CONFIG_DIR}/config.toml" <<EOF
# Written by .devcontainer/post-create.sh (container only).
[build]
target = "${TARGET}"

[target.${TARGET}]
linker = "x86_64-w64-mingw32-gcc"
ar = "x86_64-w64-mingw32-ar"
EOF

if command -v wine64 >/dev/null 2>&1; then
  cat >> "${CONFIG_DIR}/config.toml" <<EOF
runner = "wine64"
EOF
  export WINEDEBUG=-all
  wine64 wineboot --init >/dev/null 2>&1 || true
  echo "Wine found: 'cargo test' runs the Windows test binaries."
else
  echo "Wine not found: 'cargo test --no-run' builds the tests but cannot run them."
fi

echo
echo "Target: ${TARGET}"
echo "Build:  cargo build --release   -> target/${TARGET}/release/byteon-rs.exe"
echo "Test:   cargo test              (needs Wine)"
echo "Do the real Windows build and release with GitHub Actions: .github/workflows/"
