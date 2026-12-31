<p align="center">
  <img src="src/assets/tauri.svg" alt="Tauri" height="80" />
  &nbsp;
  <img src="src/assets/gdal.svg" alt="GDAL" height="80" />
</p>

<h1 align="center">Tauri GDAL template</h1>

<p align="center"><strong>Write desktop map and data apps in Rust, with GDAL built in.</strong></p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#add-gdal-to-your-own-tauri-app">Add it to your own app</a> ·
  <a href="https://github.com/earthal-labs/tauri-gdal-template/releases">Downloads</a>
</p>

GDAL is compiled into the program, so you ship one app and the people who use it never have to install GDAL.

![The example app, showing the size, bands and coordinate system of a GeoTIFF on the web.](.github/screenshot.png)

## Why this template

- **Nothing for your users to install.** GDAL, PROJ and the coordinate system database are inside the app, which ignores any other
  GDAL on the computer.
- **184 formats.** GeoTIFF, GeoPackage, GeoJSON, shapefiles, file geodatabases, KML, GPX, MBTiles, PMTiles, JPEG 2000, GRIB, Zarr, CSV
  and more.
- **Cloud GeoTIFFs.** Open a file straight from its web address. GDAL downloads only the parts it needs, so a large one opens in about
  a second.
- **No install scripts.** A few lines in `Cargo.toml` replace library paths and environment variables.
- **Small.** The installers are 13 MB on Windows, 17 MB on macOS and 22 MB on Linux.
- **Permissive licences only.** Nothing compiled in is GPL or LGPL, so closed-source apps are fine too, as long as they
  include the licence texts.
- **Windows, macOS (12 or newer) and Linux.** One workflow tests the app and builds the installers for all three.

## Get started

1. Install [what Tauri needs](https://v2.tauri.app/start/prerequisites/) and [pnpm](https://pnpm.io/installation), then the tools that compile GDAL:

   | System         | Command                                                        |
   | -------------- | -------------------------------------------------------------- |
   | Windows        | `winget install Kitware.CMake Ninja-build.Ninja SQLite.SQLite` |
   | macOS          | `brew install cmake`                                           |
   | Debian, Ubuntu | `sudo apt install cmake sqlite3`                               |

   On Windows, open a new terminal afterwards so that it finds them.

2. Press **Use this template** at the top of this page and clone your new repository.
3. Start the app:

   ```bash
   pnpm install
   pnpm tauri dev
   ```

The first start compiles GDAL, which takes 5 to 25 minutes. After that it takes seconds.

## Make it yours

| To change          | Edit                                                                                       |
| ------------------ | ------------------------------------------------------------------------------------------ |
| What the app does  | `src-tauri/src/dataset.rs` (GDAL) and `src-tauri/src/lib.rs` (what the page can call)      |
| What it looks like | `index.html` and `src/`                                                                    |
| Its name and icon  | `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `package.json` and `src-tauri/icons/` |
| GDAL's version     | `src-tauri/gdal-src/build.rs`, which lists the releases it compiles                        |

## Add GDAL to your own Tauri app

1. Add these lines to `src-tauri/Cargo.toml`:

   ```toml
   [dependencies]
   gdal = "0.19"
   gdal-src = "0.3"
   gdal-sys = { version = "0.12", features = ["bundled"] }

   # The GDAL from this template, with all its formats.
   [patch.crates-io]
   gdal-src = { git = "https://github.com/earthal-labs/tauri-gdal-template" }

   # Make GDAL fast in development too, and its build much smaller.
   [profile.dev.package]
   libsqlite3-sys = { opt-level = 3, debug = false }
   proj-sys = { opt-level = 3, debug = false }
   zstd-sys = { opt-level = 3, debug = false }
   ```

2. Copy [`.cargo/config.toml`](.cargo/config.toml) and [`src-tauri/build.rs`](src-tauri/build.rs) from this template to the same places
   in your app, and the `macOS` and `linux` settings from [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json).
3. In `src-tauri/src/lib.rs`, call `gdal_src::load()` first thing in `run()`, as [this template](src-tauri/src/lib.rs) does.

Tauri's own SQL plugin works next to it. On Windows, the linker's warning LNK4098 is harmless.

## What isn't included

- **Formats:** netCDF, HDF5 and GeoParquet need large libraries of their own.
- **Geometry operations:** GDAL's buffer, intersection and union need an LGPL library, so they return an error here. Rust's
  [geo](https://crates.io/crates/geo) does the same work on GDAL's geometries.
- **Windows on ARM:** GDAL's Rust bindings don't support it yet, but the Intel version runs there. Run
  `rustup target add x86_64-pc-windows-msvc` once and add `--target x86_64-pc-windows-msvc` to the `pnpm tauri` commands.

## Release

`pnpm tauri build` makes the installers for the system you are on. The first time, it compiles GDAL again. For all three systems at
once, set `version` in `src-tauri/Cargo.toml`, push a tag with the same number and publish the draft release that the workflow prepares:

```bash
git tag v1.0.0
git push origin v1.0.0
```

For Intel Macs and ARM Linux too, add `macos-15-intel` and `ubuntu-22.04-arm` to the list of systems in
[the workflow](.github/workflows/build.yml).

The installers aren't signed. Tauri explains how for [Windows](https://v2.tauri.app/distribute/sign/windows/) and
[macOS](https://v2.tauri.app/distribute/sign/macos/).

## Licence

[MIT](LICENSE.md). If this saved you time, you can [buy us a coffee](https://buymeacoffee.com/earthallabs).
