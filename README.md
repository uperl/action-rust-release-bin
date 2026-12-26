# action-rust-release-bin

A reusable GitHub Actions workflow that releases a Rust crate: it watches
`Cargo.toml`, and whenever `[package].version` changes it tags the commit,
creates a GitHub release with generated notes, cross-compiles the binary
(binaries, if the crate has more than one -- see `extra-bin-names`) for a
matrix of targets, and uploads archives, a Debian package, and a Windows
installer.

The Windows **NSIS installer script is generated at build time** from the crate
name and the bundled files, so a repo using this workflow does **not** need to
check in an `installer.nsi`.

## Usage

Add `.github/workflows/release.yml` to your crate:

```yaml
name: Release

on:
  push:
    branches: [main]

permissions:
  contents: write

jobs:
  release:
    uses: uperl/action-rust-release-bin/.github/workflows/release.yml@v1
    with:
      publisher: "Graham Ollis"
```

That's the whole caller. Push a commit that bumps the version in `Cargo.toml`
and the release is built.

## What gets published

For each matrix target, attached to the `v<version>` release:

| Asset | When |
| --- | --- |
| `<bin>-v<version>-<target>.tar.gz` | non-Windows targets |
| `<bin>-v<version>-<target>.zip` | Windows targets |
| a `.deb` package | Linux targets except musl, `deb: true` (default) |
| `<bin>-v<version>-<target>-installer.exe` | Windows targets, `windows-installer: true` (default) |

The generated installer installs into `Program Files`: the binary (plus any
`extra-bin-names`) go under a `bin\` subdirectory, which is what's added to
the system `PATH`, while `extra-files` and the uninstaller stay at the
install directory's top level -- so the uninstaller itself never ends up on
`PATH` alongside the real binaries. It also writes a matching *Add/Remove
Programs* entry.

## Inputs

| Input | Default | Description |
| --- | --- | --- |
| `bin-name` | `[package].name` from the manifest | Primary binary name; also names the archives/installer. |
| `extra-bin-names` | `""` | Whitespace-separated names of further binaries (built from the same manifest/target as `bin-name`) to also bundle into every archive and the installer. Leave empty for a single-binary crate. |
| `manifest-path` | `Cargo.toml` | Path to the manifest, relative to the repo root. |
| `targets` | 6-target matrix (see below) | JSON `{"include":[{"target","os"}, ...]}`. |
| `extra-files` | `README.md LICENSE` | Whitespace-separated files bundled into every archive and the installer. Missing files are skipped. |
| `license-file` | `LICENSE` | File shown on the installer's license page. Empty / missing skips the page. |
| `publisher` | the binary name | Publisher / copyright string embedded in the installer. |
| `tag-prefix` | `v` | Prefix for the release tag and asset names. |
| `deb` | `true` | Build a Debian package on Linux, except for musl targets (needs `[package.metadata.deb]` in the manifest). |
| `windows-installer` | `true` | Build the NSIS installer on Windows. |
| `cargo-build-flags` | `""` | Extra flags appended to `cargo build --release --locked --target <target>`. |
| `dry-run` | `false` | Build and package every target, whatever the version, but do not tag or release anything. The files become artifacts of the workflow run. |

### Default target matrix

```
x86_64-unknown-linux-gnu    ubuntu-latest
i686-unknown-linux-gnu      ubuntu-latest
aarch64-unknown-linux-gnu   ubuntu-latest
aarch64-apple-darwin        macos-15
x86_64-pc-windows-msvc      windows-latest
i686-pc-windows-msvc        windows-latest
```

Override it, e.g. Linux + Windows x86_64 only:

```yaml
    with:
      targets: >-
        {"include":[
        {"target":"x86_64-unknown-linux-gnu","os":"ubuntu-latest"},
        {"target":"x86_64-pc-windows-msvc","os":"windows-latest"}
        ]}
```

### Static Linux binaries

The `gnu` binaries need a glibc at least as new as the one on the runner, so they
do not run on older distributions. For binaries that run on any Linux
distribution, add `musl` targets. They are not in the default matrix, and setting
`targets` replaces that, so list every target you want:

```yaml
    with:
      targets: >-
        {"include":[
        {"target":"x86_64-unknown-linux-gnu","os":"ubuntu-latest"},
        {"target":"x86_64-unknown-linux-musl","os":"ubuntu-latest"},
        {"target":"i686-unknown-linux-musl","os":"ubuntu-latest"},
        {"target":"aarch64-unknown-linux-musl","os":"ubuntu-latest"}
        ]}
```

They are built with [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild),
so crates that compile C code work. A crate that needs a system library, such as
OpenSSL, has to build it from source. The build fails if a binary turns out not to
be static.

## Outputs

| Output | Description |
| --- | --- |
| `version` | Version read from the manifest. |
| `changed` | `'true'` when it differs from the previous commit (a release was made). |

## Requirements

- The caller job must grant `permissions: contents: write`.
- `Cargo.lock` must be committed (`--locked` is used).
- For `.deb` output, add a `[package.metadata.deb]` section to `Cargo.toml`.
- The `aarch64` package needs a runner that can install arm64 packages with APT:
  Ubuntu 26.04 (`ubuntu-latest`) or later, or an arm64 one.
- The `i686` / `aarch64` / `musl` Linux targets get their cross-compilers
  installed automatically; other targets are expected to build with the stable toolchain.

## Notes

- Version detection compares `HEAD` against `HEAD~1`, so squash- or
  rebase-merging a version bump to the default branch triggers exactly one
  release.
- `VIProductVersion` in the installer requires a numeric `x.y.z` version;
  pre-release strings like `1.2.0-rc1` are not supported by NSIS here.

## Development

CI does a dry run of the workflow on `test/fixture`, a small crate that compiles C
code, for the default targets and musl. Then it runs the musl binaries in a
container that has neither glibc nor musl's shared library, and installs each
Debian package on Debian 13. It never makes a release.
