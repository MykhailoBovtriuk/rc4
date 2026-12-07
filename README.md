# rc4

Control your computer from your phone on your home network: volume, media, apps, trackpad, desktops, power. The agent is written in Rust (Tauri 2) for macOS, Windows and Linux; the remote opens in the iPhone or Android browser with nothing to install.

> **Beta.** rc4 is currently a beta app. Versions are `0.x.y`, starting with `0.0.1`.

## Layout

- `crates/` — Rust: `rc4-proto` (protocol), later crypto, core, server and OS adapters.
- `packages/` — TypeScript: `@rc4/proto-ts` (protocol types, generated from Rust).
- `apps/` (coming next) — `remote` (web remote) and `desktop` (Tauri 2).
- `proto/` — protocol JSON Schema, contract fixtures, Noise test vectors.

## Install

There is nothing to install yet. The first release (`0.0.1`) will ship as `rc4-macos`, `rc4-windows` and `rc4-linux` on the [Releases](https://github.com/MykhailoBovtriuk/rc4/releases) page, with step-by-step instructions here.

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

### After changing the protocol

`proto/schema/rc4-protocol.schema.json` and `packages/proto-ts/src/generated.ts` are generated from `crates/rc4-proto`. Regenerate them and commit the result; CI fails if they are out of date.

```bash
pnpm gen
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
