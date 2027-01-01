<div align="center">

<img src="packages/oneclient_app/assets/logo.svg" alt="Bolt Client" width="300" />

# Bolt Client
An independent community rebrand of the open-source OneClient Minecraft launcher, maintained by BoltMC-server.

Bolt Client is a Minecraft launcher and mod-management client with packaged and pre-configured mod support.

</div>

> **Project origin:** Bolt Client is a community rebrand and derivative of Polyfrost's OneClient / OneLauncher. Original authorship, third-party notices, and the GPL-3.0 license are retained. Bolt Client is not an official Polyfrost product.

## Installing

Bolt Client release builds will be published on the [GitHub Releases page](https://github.com/BoltMC-server/Bolt-Launcher/releases) when a Bolt Client build is available. Until then, use the source-build instructions below.

Automatic in-app updates are temporarily disabled until Bolt Client has its own release-signing key and build pipeline. Use the Releases page to check for new builds.

This project is derived from Polyfrost's OneClient / OneLauncher. See [ATTRIBUTION.md](./ATTRIBUTION.md) for original authorship and third-party notices, and [LICENSE](./LICENSE) for the GPL-3.0-only terms.

## Contributing

We welcome contributions! Please read our [contributing guidelines](CONTRIBUTING.md) before getting started.


### Requirements

The project targets **Rust 1.97** or later. You can install Rust via [rustup](https://rustup.rs/).


### Building & Running

```sh
# Run the app
cargo run -p oneclient_app

# Build a release binary
cargo build -p oneclient_app --release
```


### Packaging / Releasing

Installers are produced with [**cargo-packager**](https://github.com/crabnebula-dev/cargo-packager)
(the standalone bundler spun out of the Tauri bundler). Config lives in
[`packages/oneclient_app/Cargo.toml`](./packages/oneclient_app/Cargo.toml) under
`[package.metadata.packager]`.

```sh
cargo install cargo-packager --locked

# Build the binary, then bundle it for the current OS:
cargo build --release -p oneclient_app
cargo packager --release -p oneclient_app --formats <targets>
#   Windows: nsis      macOS: app,dmg      Linux: deb,appimage
```


### Versioning

The workspace shares a single version, defined in the root [`Cargo.toml`](./Cargo.toml) under `[workspace.package]`.

Versions and release notes come from [Knope](https://knope.tech) change files in [`.changeset/`](./.changeset).
Add one per user-facing change with `knope document-change` (installed via `cargo install knope`). The
`Bolt Client Release Build` workflow consumes them, bumps the version, writes [`CHANGELOG.md`](./CHANGELOG.md),
and uses the new entry as the GitHub release body, which is what the launcher's changelog page shows.


## Code signing

This program uses free code signing provided by [SignPath.io](https://signpath.io?utm_source=foundation&utm_medium=github&utm_campaign=0install), and a certificate by the [SignPath Foundation](https://signpath.org?utm_source=foundation&utm_medium=github&utm_campaign=0install). We thank them very much to their contributions to OSS software!
