# rc4

Control your computer from your phone on your home network: volume, media, apps, trackpad, desktops, power. The agent is written in Rust (Tauri 2) for macOS and Windows (Linux is planned); the remote opens in the iPhone or Android browser with nothing to install.

> **Beta.** rc4 is currently a beta app. Versions are `0.x.y`, starting with `0.0.1`.

## Layout

- `crates/` — Rust: `rc4-proto` (protocol), later crypto, core, server and OS adapters.
- `packages/` — TypeScript: `@rc4/proto-ts` (protocol types, generated from Rust).
- `apps/` (coming next) — `remote` (web remote) and `desktop` (Tauri 2).
- `proto/` — protocol JSON Schema, contract fixtures, Noise test vectors.

## Install

Download from the [site](https://mykhailobovtriuk.github.io/rc4/) or the [Releases](https://github.com/MykhailoBovtriuk/rc4/releases) page: `rc4-macos-<arm64|x64>.dmg` for macOS 13+ (Apple Silicon or Intel), and `rc4-windows-<x64|arm64|x86>-setup.exe` for Windows 10 and 11. Linux is in progress; open an issue if you want it.

## Development

Right now the repository holds only the protocol library: the Rust crate `rc4-proto` and the TypeScript package generated from it. There is no app to run yet; the commands below build the code and run its tests.

### Prerequisites

1. Rust through [rustup](https://rustup.rs). The exact version is pinned in `rust-toolchain.toml` and installed automatically on the first `cargo` command.

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Node.js 26, for example through [nvm](https://github.com/nvm-sh/nvm):

   ```bash
   nvm install 26
   ```

3. pnpm through corepack, which picks the version pinned in `package.json`:

   ```bash
   npm install -g corepack && corepack enable
   ```

### Build and test

```bash
git clone https://github.com/MykhailoBovtriuk/rc4.git
cd rc4
pnpm install
cargo test --workspace
pnpm test
```

### Run the app

```bash
nvm use
pnpm dev
```

This starts the desktop app with `tauri dev`. A change in Rust rebuilds and restarts it, a change in the window UI (`apps/desktop`) shows at once, and a change in the phone remote (`apps/remote`) is rebuilt on save: reload the page on the phone to see it. Arguments after `--` go to `tauri dev`, for example `pnpm dev -- --features fake`.

### After changing the protocol

`proto/schema/rc4-protocol.schema.json` and `packages/proto-ts/src/generated.ts` are generated from `crates/rc4-proto`. Regenerate them and commit the result; CI fails if they are out of date.

```bash
pnpm gen
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
