# Installation

RustMotion Studio v0.1.0 ships as a Linux x86_64 CLI tarball and a
Tauri editor package on the
[GitHub Releases page](https://github.com/turjaun985123/rustmotion-studio/releases),
and builds from source with Cargo. The exact assets attached to a
release are whatever is listed on that release's page — check there
rather than assuming a particular package exists.

## Requirements

| Need | For | Notes |
| --- | --- | --- |
| Vulkan driver | `render`, `preview`, `export`, `render-chunk`, editor preview | Real GPU driver (e.g. Mesa RADV on AMD) or Mesa lavapipe software Vulkan. On Linux the renderer is Vulkan-only by design. |
| FFmpeg + ffprobe on `PATH` | `export`, `assemble` | Frame-sequence, WAV, and subtitle export work without them. Missing FFmpeg is exit code 6, not a crash. |
| Rust toolchain | Building from source | Pinned by `rust-toolchain.toml` (channel 1.100.1, with rustfmt + clippy); rustup picks it up automatically. Workspace `rust-version` is 1.87. |
| Node 24 + WebKitGTK dev libraries | Editor from source | See [EDITOR.md](EDITOR.md). Not needed for the CLI. |

Debian/Ubuntu packages for software rendering and export:

```sh
sudo apt install mesa-vulkan-drivers libvulkan1 ffmpeg
```

`mesa-vulkan-drivers` provides lavapipe (llvmpipe), the software
Vulkan adapter CI uses. On a machine with a real GPU you want your
GPU's Vulkan driver instead; lavapipe is the fallback that makes
headless rendering work anywhere.

## Option 1: release CLI tarball (Linux x86_64)

Download the CLI tarball from the release page, extract it, and put
the `rustmotion` binary on your `PATH`:

```sh
tar -xzf rustmotion-*-linux-x86_64.tar.gz
./rustmotion --version
./rustmotion --help
```

The binary is self-contained except for the runtime requirements
above (Vulkan driver; FFmpeg only for MP4 export/assembly). Bundled
fonts are embedded in the binary — Bangla subtitle shaping does not
depend on system fonts.

## Option 2: editor package

The editor is a Tauri 2 desktop app. The release includes a `.deb`
package for Debian/Ubuntu; `editor/src-tauri/tauri.conf.json`
configures `deb` and `appimage` bundle targets, so an AppImage may
also be attached when the CI bundle step succeeds — the release
page is the authority on which assets a given release actually
carries. Do not assume an AppImage exists for v0.1.0 without
checking.

The editor still needs a Vulkan driver for preview rendering and
FFmpeg for MP4 export, same as the CLI.

> Honest status: the editor is proven in CI as a built binary plus a
> headless-Chrome screenshot of the demo-mode UI. Real-display
> interaction on an actual desktop is not yet verified by the
> maintainer — see [EDITOR.md](EDITOR.md).

## Option 3: build from source

```sh
git clone https://github.com/turjaun985123/rustmotion-studio.git
cd rustmotion-studio

# Build the CLI (release profile)
cargo build --release -p rm-cli
./target/release/rustmotion --version

# Or run it through Cargo without installing
cargo run --release -p rm-cli -- --help
```

The editor shell is a separate Cargo workspace
(`editor/src-tauri`, excluded from the root workspace) because it
needs WebKitGTK system libraries; the headless core never depends
on a GUI stack:

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
cd editor
npm ci
npm run tauri dev     # desktop app, hot-reload frontend
npm run tauri build   # packaged app (.deb / AppImage targets)
```

## Verify the install

```sh
rustmotion validate projects/examples/spinning-cube
rustmotion render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube
rustmotion verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360
```

The `render.start` JSON line reports the adapter actually used
(name, backend, device type). If it says llvmpipe / Cpu, you are
software-rendering — correct output, slower. Pass
`--force-fallback-adapter` to *require* the software adapter (that
is what CI does, so its proof never depends on a physical GPU).

Next: [GETTING_STARTED.md](GETTING_STARTED.md). Problems:
[TROUBLESHOOTING.md](TROUBLESHOOTING.md).
