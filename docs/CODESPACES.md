# Work in the cloud (GitHub Codespace)

ByteOn-RS is a Windows x64 app, so this repository is set up so that all builds
and tests run on GitHub, not on your PC.

| What | Where it runs |
| --- | --- |
| Edit files | GitHub Codespace (browser) or your PC |
| `cargo build` / `cargo test` | GitHub Codespace |
| Real Windows build, installer, release | GitHub Actions (`windows-latest`) |

This makes the cloud the source of truth. Your PC is only an editor: you change
files, commit and push, and the Codespace pulls the commit.

## Start the Codespace

1. Open <https://github.com/codespaces> and choose **New codespace**.
2. Pick the `alimul-avro/ByteOn-RS` repository and the `main` branch.
3. Choose the **4-core** machine type, then **Create codespace**.

The dev container installs Rust, the `x86_64-pc-windows-gnu` target, MinGW-w64
and Wine. The first start takes a few minutes.

## Commands in the Codespace

```bash
cargo build --release    # target/x86_64-pc-windows-gnu/release/byteon-rs.exe
cargo test               # runs the Windows test binaries under Wine
```

The GUI cannot open in a Linux container. To look at the app, run the Windows
build on a Windows machine, or download the release from GitHub Releases.

## Rules to keep the code in the cloud

- Do not run `cargo build` on your PC unless you need to. Commit and push the
  change, then build in the Codespace.
- Push to `main` and the **CI** workflow tests the change on a cloud Windows
  runner. Check the result in the **Actions** tab.
- A `v*` tag still runs **Release** and publishes the installer, as before.

## Change from your PC

1. Edit the files in your local copy.
2. `git add -A && git commit -m "..."` and `git push`.
3. In the Codespace, run `git pull`.

The container settings stay in the cloud. Nothing is written to `%APPDATA%`, the
registry, or your Cargo config on Windows.
