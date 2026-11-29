# CI: build, test and release

The workflow is [`.github/workflows/ci.yml`](.github/workflows/ci.yml). That file is the reference; this page explains what it does and what a release has to look like.

The Windows build is a cross-build: it runs on Linux and needs no Windows machine. CI calls the same scripts as a local build (`scripts/fetch-pdfium.sh [--windows]`, `scripts/package-windows.sh`, `scripts/package-linux.sh`, `packaging/flatpak/build.sh`). Nothing is code-signed; Velopack's `--signParams` would need `signtool.exe` on Windows, and we don't use it.

## When it runs

| Trigger | Jobs |
|---|---|
| Push to `main`, pull request | `check`, `package`, `linux`, `flatpak` |
| Pushed tag `v*` | the same, then `release` |

## Jobs

- **`check`** (Linux host): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. The tests need no Pdfium library.
- **`package`**: cross-builds `blattwerk.exe` for `x86_64-pc-windows-gnu`, packs it with `vpk` and uploads `dist/releases/` as the workflow artifact `Blattwerk-windows`. It fails if one of the release files below is missing or if the exe is not a GUI executable. On a tag it first compares the tag with the version in `Cargo.toml` and fails before the build if they differ.
  It also runs clippy for the Windows target, which the `check` job (Linux host) does not see.
- **`linux`**: builds the Linux binary on the Ubuntu runner and packs `blattwerk-<version>-linux-x86_64.tar.gz` (binary, `libpdfium.so`, `README.txt`, Pdfium licence) with `scripts/package-linux.sh`; artifact `Blattwerk-linux`. On a tag it checks the version against `Cargo.toml` and the metainfo.
- **`flatpak`**: in the container `flathub-infra/flatpak-github-actions:freedesktop-26.08`, fetches the crates with `packaging/flatpak/build.sh --vendor-only` and builds the manifest with `flatpak/flatpak-github-actions`; artifact `Blattwerk-flatpak`.
- **`release`** (tags only, needs all other jobs): creates the GitHub release `Blattwerk <version>` for the tag and attaches the files. The notes are the download text plus the section of this version from `CHANGELOG.md`. If the release already exists (re-run, or created by hand), the job only replaces its files and leaves title and notes alone.

Only `release` has write access to the repository (`contents: write`); the other jobs are read-only.

## Releasing

1. Bump `version` in `Cargo.toml` (and `Cargo.lock`), add the entry to `CHANGELOG.md` and a `<release>` line to `data/io.github.janbuegel.Blattwerk.metainfo.xml`, merge to `main`.
2. Tag that commit `v<version>` and push the tag.
3. The workflow publishes the release. A tag that doesn't match `Cargo.toml` fails in `package` and publishes nothing.

The release is published right away, not as a draft, and becomes "latest".

## Release contract

The Toolcase launcher installs Blattwerk from GitHub releases, and Velopack's `UpdateManager` reads the feed files. Both depend on these names:

| | |
|---|---|
| Tag | `v<version>`, same version as `Cargo.toml` |
| Portable build (Toolcase downloads this) | `Blattwerk-win-Portable.zip` |
| Installer | `Blattwerk-win-Setup.exe` |
| Velopack package | `Blattwerk-<version>-full.nupkg` |
| Velopack feed | `RELEASES`, `releases.win.json`, `assets.win.json` |
| Linux, Flatpak | `blattwerk-<version>-linux-x86_64.flatpak` (app id `io.github.janbuegel.Blattwerk`) |
| Linux, portable | `blattwerk-<version>-linux-x86_64.tar.gz` |

The names come from `vpk` and the `--packId Blattwerk` in `scripts/package-windows.sh`. Renaming the pack id breaks the launcher and the updates of installed copies. It was renamed once, from `SimplePDF` to `Blattwerk` (see `CHANGELOG.md`): installations from before that stay on SimplePDF and have to be replaced by hand.

**No delta packages.** `vpk` writes a `-delta.nupkg` only if the previous `-full.nupkg` is in `dist/releases/` when it runs. CI starts with an empty directory, so every release is a full package. To get deltas, download the last release first (`vpk download github --repoUrl …`) before `scripts/package-windows.sh`.

## What the build needs

| Piece | Local (Fedora) | GitHub Actions (ubuntu-latest) |
|---|---|---|
| Rust target `x86_64-pc-windows-gnu` | `rustup target add x86_64-pc-windows-gnu` | `dtolnay/rust-toolchain` with `targets` |
| MinGW cross-linker `x86_64-w64-mingw32-gcc` | `dnf install mingw64-gcc mingw64-winpthreads-static` | `apt-get install gcc-mingw-w64-x86-64` |
| .NET 8 SDK | `~/.dotnet` via dotnet-install.sh, or `dnf install dotnet-sdk-8.0` | `actions/setup-dotnet` |
| `vpk`, same version as the `velopack` crate | `dotnet tool install -g vpk --version <version>` | same; the version is read from `Cargo.lock` |
| `pdfium.dll` (x64) | `scripts/fetch-pdfium.sh --windows` | same |
| `libpdfium.so` (Linux tarball) | `scripts/fetch-pdfium.sh` | same |
| Flatpak | `org.flatpak.Builder` (Flatpak) or `flatpak-builder`, `org.freedesktop.Sdk//26.08`, `…Sdk.Extension.rust-stable//26.08` | container image with `flatpak-github-actions` |

`.cargo/config.toml` points the GNU target at the cross-linker.

## Conventions

- **Version:** `Cargo.toml` is the single source. Velopack won't update an installed copy to the same version.
- **vpk:** CI installs the `vpk` version that `Cargo.lock` lists for the `velopack` crate, so a crate update moves both. The version in `README.md`, `agent.md` and the header of `scripts/package-windows.sh` is for local builds; update it together with the crate.
- **Pdfium:** pinned to one bblanchon/pdfium-binaries release (`chromium/8179`) with SHA-256 checksums, in three places that move together: `scripts/fetch-pdfium.sh`, `scripts/fetch-pdfium.ps1` and the Flatpak manifest.
- **Changelog:** add an entry to `CHANGELOG.md` for every version that ships. Without one, the release gets notes without a "Neu in" section and the job prints a warning.
- **Cache:** `Swatinem/rust-cache` keys on `Cargo.lock`, so a dependency bump means a cold build.

## Sanity check for a cross-built exe

`file dist/pack/blattwerk.exe` should say `PE32+ executable (GUI) x86-64, for MS Windows`. `(GUI)` confirms `windows_subsystem = "windows"` took effect; `(console)` means a console window would open on the presentation PC. The `package` job checks this.
