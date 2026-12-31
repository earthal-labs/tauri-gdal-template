//! Compiles GDAL and the libraries behind some of its formats into the app, straight from their official releases.
//!
//! To update one, change its address and checksum. To leave out formats, add settings to GDAL's list:
//! https://gdal.org/en/stable/development/building_from_source.html

use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;
use std::{env, fs};

struct Release {
    /// What GDAL calls it.
    name: &'static str,
    url: &'static str,
    sha256: &'static str,
    settings: &'static [(&'static str, &'static str)],
    /// Where its headers end up, and its library with the ones that go along with it.
    headers: &'static str,
    libraries: &'static [&'static str],
}

/// In the order they are compiled.
const RELEASES: [Release; 5] = [EXPAT, OPENJPEG, WEBP, BLOSC, GDAL];

const GDAL: Release = Release {
    name: "GDAL",
    url: "https://github.com/OSGeo/gdal/releases/download/v3.12.4/gdal-3.12.4.tar.gz",
    sha256: "68844ae29557b7efae4292c3b4cb3a3b8a79d14b765b89c5a7b17cbae7fa715a",
    settings: &[
        ("BUILD_APPS", "OFF"),
        ("BUILD_CSHARP_BINDINGS", "OFF"),
        ("BUILD_JAVA_BINDINGS", "OFF"),
        ("BUILD_PYTHON_BINDINGS", "OFF"),
        // `src/lib.rs` does this, with any compiler.
        ("EMBED_RESOURCE_FILES", "OFF"),
        // Use the libraries below and the ones that come with GDAL, never others on this computer.
        ("GDAL_USE_EXTERNAL_LIBS", "OFF"),
        ("GDAL_USE_INTERNAL_LIBS", "ON"),
        ("GDAL_FIND_PACKAGE_PROJ_MODE", "MODULE"),
        ("GDAL_CHECK_PACKAGE_EXPAT_NAMES", ""),
        ("GDAL_CHECK_PACKAGE_ZSTD_NAMES", ""),
        ("CURL_NO_CURL_CMAKE", "ON"),
        // GDAL's own check for this fails, because it tries Blosc without the ZSTD that Blosc needs.
        ("BLOSC_HAS_BLOSC_CBUFFER_VALIDATE", "ON"),
        ("ACCEPT_MISSING_LINUX_FS_HEADER", "ON"),
    ],
    headers: "include",
    libraries: &["gdal"],
};

/// XML: KML, GPX, GML, OpenStreetMap and spreadsheets.
const EXPAT: Release = Release {
    name: "EXPAT",
    url: "https://github.com/libexpat/libexpat/releases/download/R_2_11_0/expat-2.11.0.tar.gz",
    sha256: "b3e3fcbb629e4d357a9cc0af5b146b85959bcf1cefe87e529d2c0a9234be737f",
    settings: &[
        ("EXPAT_BUILD_TOOLS", "OFF"),
        ("EXPAT_BUILD_EXAMPLES", "OFF"),
        ("EXPAT_BUILD_TESTS", "OFF"),
        ("EXPAT_BUILD_DOCS", "OFF"),
        ("EXPAT_RELEASE_POSTFIX", ""),
    ],
    headers: "include",
    libraries: &["expat"],
};

/// JPEG 2000.
const OPENJPEG: Release = Release {
    name: "OPENJPEG",
    url: "https://github.com/uclouvain/openjpeg/archive/refs/tags/v2.5.4.tar.gz",
    sha256: "a695fbe19c0165f295a8531b1e4e855cd94d0875d2f88ec4b61080677e27188a",
    settings: &[("BUILD_CODEC", "OFF")],
    headers: "include/openjpeg-2.5",
    libraries: &["openjp2"],
};

/// WebP pictures, also inside GeoTIFFs and map tiles.
const WEBP: Release = Release {
    name: "WEBP",
    url: "https://storage.googleapis.com/downloads.webmproject.org/releases/webp/libwebp-1.6.0.tar.gz",
    sha256: "e4ab7009bf0629fd11982d4c2aa83964cf244cffba7347ecd39019a9e38c4564",
    settings: &[
        ("WEBP_BUILD_ANIM_UTILS", "OFF"),
        ("WEBP_BUILD_CWEBP", "OFF"),
        ("WEBP_BUILD_DWEBP", "OFF"),
        ("WEBP_BUILD_EXTRAS", "OFF"),
        ("WEBP_BUILD_GIF2WEBP", "OFF"),
        ("WEBP_BUILD_IMG2WEBP", "OFF"),
        ("WEBP_BUILD_LIBWEBPMUX", "OFF"),
        ("WEBP_BUILD_VWEBP", "OFF"),
        ("WEBP_BUILD_WEBPINFO", "OFF"),
        ("WEBP_BUILD_WEBPMUX", "OFF"),
    ],
    headers: "include",
    libraries: &["webp", "sharpyuv"],
};

/// The usual compression of Zarr.
const BLOSC: Release = Release {
    name: "BLOSC",
    url: "https://github.com/Blosc/c-blosc/archive/refs/tags/v1.21.7.tar.gz",
    sha256: "3c81252accfeeabd236fa219a8bf564c4feed9feb7a3291c227b03a00adb976f",
    settings: &[
        ("BUILD_SHARED", "OFF"),
        ("BUILD_TESTS", "OFF"),
        ("BUILD_FUZZERS", "OFF"),
        ("BUILD_BENCHMARKS", "OFF"),
        ("DEACTIVATE_ZLIB", "ON"),
        ("PREFER_EXTERNAL_ZSTD", "ON"),
    ],
    headers: "include",
    libraries: &["blosc"],
};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let system = env::var("CARGO_CFG_TARGET_OS").unwrap();

    let mut libraries = vec![
        Library::from_package("PROJ", "proj"),
        Library::from_package("SQLite3", "sqlite3"),
        Library::from_package("ZSTD", "zstd"),
    ];
    if system == "macos" {
        libraries.push(Library::from_macos("CURL", "curl"));
        libraries.push(Library::from_macos("Iconv", "iconv"));
    } else {
        libraries.push(Library::from_package("CURL", "curl"));
    }

    // Compiling takes minutes. Skip it when exactly this was compiled here before.
    let recipe = format!(
        "{}{libraries:#?}{:?}",
        include_str!("build.rs"),
        env::var("MACOSX_DEPLOYMENT_TARGET")
    );
    let compiled = out.join("compiled.txt");
    if fs::read_to_string(&compiled).ok().as_ref() != Some(&recipe) {
        fs::remove_dir_all(&out).unwrap();
        compile(&out, &system, libraries);
        fs::write(&compiled, recipe).unwrap();
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");

    for release in RELEASES {
        let folder = release.folder(&out).join("lib");
        println!("cargo:rustc-link-search=native={}", folder.display());
        for library in release.libraries {
            let file = find(&folder, library);
            let name = file.file_name().unwrap().display();
            println!("cargo:rustc-link-lib=static:+verbatim={name}");
        }
    }
    match system.as_str() {
        "macos" => println!("cargo:rustc-link-lib=curl\ncargo:rustc-link-lib=iconv"),
        "windows" => println!("cargo:rustc-link-lib=wbemuuid"),
        _ => {}
    }

    // For `src/lib.rs`.
    let tables = GDAL.folder(&out).join("share/gdal");
    println!("cargo:rustc-env=GDAL_TABLES={}", tables.display());
}

fn compile(out: &Path, system: &str, mut libraries: Vec<Library>) {
    for release in RELEASES {
        let folder = release.folder(out);
        let mut config = cmake::Config::new(release.download(&folder));
        config
            .out_dir(&folder)
            .profile("Release")
            .define("CMAKE_INSTALL_LIBDIR", "lib")
            .define("BUILD_SHARED_LIBS", "OFF")
            .define("BUILD_TESTING", "OFF");
        for (name, value) in release.settings {
            config.define(name, value);
        }
        // Each release only looks at the libraries it knows.
        for library in &libraries {
            let name = library.name;
            config
                .define(format!("GDAL_USE_{}", name.to_uppercase()), "ON")
                .define(format!("{name}_INCLUDE_DIR"), &library.headers)
                .define(format!("{name}_LIBRARY"), &library.file);
        }
        if system == "linux" {
            // The system itself can convert text from other encodings.
            config.define("GDAL_USE_ICONV", "ON");
        }
        if system == "windows" {
            // These libraries are inside the app, so there are no DLLs to ask Windows for.
            for name in ["CURL_STATICLIB", "OPJ_STATIC", "PROJ_DLL=", "XML_STATIC"] {
                config
                    .cflag(format!("-D{name}"))
                    .cxxflag(format!("-D{name}"));
            }
        }
        config.build();

        // Only the results are needed from here on. Nothing goes wrong if some of the rest stays behind, for example
        // because a virus scanner on Windows still has it open.
        for unneeded in ["build", "source"] {
            let _ = fs::remove_dir_all(folder.join(unneeded));
        }
        let headers = folder.join(release.headers);
        libraries.push(Library::new(
            release.name,
            headers,
            &folder,
            release.libraries[0],
        ));
    }
}

impl Release {
    fn folder(&self, out: &Path) -> PathBuf {
        out.join(self.name.to_lowercase())
    }

    /// Downloads the source code and returns its folder. CMake can do this on every system.
    fn download(&self, folder: &Path) -> PathBuf {
        let source = folder.join("source");
        fs::create_dir_all(&source).unwrap();
        let script = folder.join("download.cmake");
        let commands = format!(
            "file(DOWNLOAD {} release.tar.gz EXPECTED_HASH SHA256={} INACTIVITY_TIMEOUT 30)\n\
             file(ARCHIVE_EXTRACT INPUT release.tar.gz)\n\
             file(REMOVE release.tar.gz)",
            self.url, self.sha256
        );
        fs::write(&script, commands).unwrap();
        let mut cmake = Command::new(env::var("CMAKE").unwrap_or("cmake".into()));
        cmake.arg("-P").arg(script).current_dir(&source);
        // Try again after a while, because a connection can fail for a moment.
        let done = [0, 5, 20, 60].into_iter().any(|seconds| {
            sleep(Duration::from_secs(seconds));
            cmake.status().expect("CMake is not installed").success()
        });
        assert!(done, "could not download {}", self.url);
        let mut folders = fs::read_dir(&source).unwrap();
        folders.next().unwrap().unwrap().path()
    }
}

/// A library that GDAL or one of the other releases uses.
#[derive(Debug)]
struct Library {
    name: &'static str,
    headers: String,
    file: String,
}

impl Library {
    fn new(name: &'static str, headers: PathBuf, folder: &Path, file: &str) -> Library {
        // CMake reads `\` as the start of a special character.
        let text = |path: PathBuf| path.to_str().unwrap().replace('\\', "/");
        Library {
            name,
            headers: text(headers),
            file: text(find(folder, file)),
        }
    }

    /// One that another Rust package has compiled. It says where in variables such as `DEP_PROJ_ROOT`.
    fn from_package(name: &'static str, file: &str) -> Library {
        let variable = |end| env::var(format!("DEP_{}_{end}", name.to_uppercase()));
        let folder = variable("ROOT").or(variable("LIB_DIR")).unwrap();
        let headers = variable("INCLUDE").unwrap_or(format!("{folder}/include"));
        Library::new(name, headers.into(), folder.as_ref(), file)
    }

    /// One that comes with macOS.
    fn from_macos(name: &'static str, file: &str) -> Library {
        let mut xcrun = Command::new("xcrun");
        let run = xcrun.args(["--sdk", "macosx", "--show-sdk-path"]).output();
        let sdk = String::from_utf8(run.unwrap().stdout).unwrap();
        let folder = Path::new(sdk.trim()).join("usr");
        Library::new(name, folder.join("include"), &folder, file)
    }
}

/// Finds a library's file. Every system has its own way to name it.
fn find(folder: &Path, library: &str) -> PathBuf {
    for inside in ["", "lib", "lib64", "build"] {
        for name in ["_.lib", "lib_.lib", "lib_.a", "lib_.tbd"] {
            let file = folder.join(inside).join(name.replace('_', library));
            if file.exists() {
                return file;
            }
        }
    }
    panic!("no {library} library in {}", folder.display())
}
