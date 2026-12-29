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

![The example app, showing the size, bands and coordinate system of a GeoTIFF.](.github/screenshot.png)

## Why this template

- **Nothing for your users to install.** GDAL, PROJ and the coordinate system database are inside the app.
- **No install scripts.** Three lines in `Cargo.toml` replace library paths and environment variables.
- **130 formats.** GeoTIFF, GeoPackage, GeoJSON, shapefiles, FlatGeobuf, file geodatabases, GRIB, CSV and more.
- **Small.** The installer is 9 MB on Windows, 13 MB on macOS and 16 MB on Debian and Ubuntu.
- **Permissive licences only.** Nothing compiled in is GPL or LGPL, so closed-source apps are fine too.
- **Windows, macOS and Linux.** One workflow tests the app and builds the installers for all three.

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

The first start compiles GDAL, which takes 5 to 20 minutes. After that it takes seconds.

## Make it yours

| To change          | Edit                                                                                       |
| ------------------ | ------------------------------------------------------------------------------------------ |
| What the app does  | `src-tauri/src/dataset.rs` (GDAL) and `src-tauri/src/lib.rs` (what the page can call)      |
| What it looks like | `index.html` and `src/`                                                                    |
| Its name and icon  | `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `package.json` and `src-tauri/icons/` |

## Add GDAL to your own Tauri app

1. Add these lines to `src-tauri/Cargo.toml`:

   ```toml
   [dependencies]
   gdal = "0.19"
   gdal-sys = { version = "0.12", features = ["bundled"] }
   gdal-src = { version = "0.3", features = ["internal_drivers", "driver_gpkg", "driver_sqlite"] }
   include_dir = "0.7"

   # Make GDAL fast in development too, and its build much smaller.
   [profile.dev.package]
   gdal-src = { opt-level = 3, debug = false }
   proj-sys = { opt-level = 3, debug = false }

   # On Windows the linker prints 25 warnings about GDAL's C files. They are harmless and would hide yours.
   [lints.rust]
   linker_messages = "allow"
   ```

2. Copy [`src-tauri/build.rs`](src-tauri/build.rs), [`src-tauri/src/gdal_data.rs`](src-tauri/src/gdal_data.rs) and
   [`.cargo/config.toml`](.cargo/config.toml) from this template to the same places in your app.
3. In `src-tauri/src/lib.rs`, add `mod gdal_data;` and call `gdal_data::load()` first thing in `run()`, as [this template](src-tauri/src/lib.rs) does.

Tauri's own SQL plugin works next to it. With `rusqlite`, stay on version 0.37.

## What isn't included

- **Formats:** KML, GPX, PMTiles, MBTiles, JPEG 2000 and GeoTIFFs compressed with ZSTD or WebP don't open. Rust has its own libraries
  for [KML](https://crates.io/crates/kml), [GPX](https://crates.io/crates/gpx) and [PMTiles](https://crates.io/crates/pmtiles).
- **Geometry operations:** GDAL's buffer, intersection and union need an LGPL library, so they return an error here. Rust's
  [geo](https://crates.io/crates/geo) does the same work on GDAL's geometries.
- **Files on the web:** GDAL opens only files on the computer. To open web addresses too, such as
  `/vsicurl/https://example.com/map.tif`, add `"curl-sys"` to the features of `gdal-src`. macOS also needs this:

  ```toml
  [target.'cfg(target_os = "macos")'.dependencies]
  curl-sys = { version = "0.4", features = ["static-ssl", "apple-sectrust"] }
  ```

- **Windows on ARM:** GDAL's Rust bindings don't support it yet, but the Intel version runs there. Run
  `rustup target add x86_64-pc-windows-msvc` once and add `--target x86_64-pc-windows-msvc` to the `pnpm tauri` commands.

## Release

`pnpm tauri build` makes the installers for the system you are on. For all three at once, set `version` in `src-tauri/Cargo.toml`,
push a tag with the same number and publish the draft release that the workflow prepares:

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
