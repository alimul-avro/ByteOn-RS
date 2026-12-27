# Cloud build image for ByteOn-RS.
# The app is a Windows x64 program, so this Linux image cross-compiles with
# MinGW-w64 and runs the test binaries with Wine.
FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

ENV DEBIAN_FRONTEND=noninteractive

RUN set -eux; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
        mingw-w64 \
        ca-certificates \
        xz-utils \
        xauth \
        xvfb; \
    # Wine is best-effort. Without it you can still build the Windows exe.
    if apt-get install -y --no-install-recommends wine64; then \
        ln -sf /usr/lib/wine/wine64 /usr/local/bin/wine64 || true; \
    fi; \
    rm -rf /var/lib/apt/lists/*

USER vscode

# Rust target for Windows x64 (GNU toolchain).
RUN rustup target add x86_64-pc-windows-gnu
