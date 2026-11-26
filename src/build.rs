use std::{
    env, fmt, fs,
    fs::File,
    path::{Path, PathBuf, MAIN_SEPARATOR},
};

const DRIVER_VERSION: &str = "1.11.0-1620331022000";
const MIN_DRIVER_SIZE: u64 = 10_000_000;

fn main() {
    let out_dir: PathBuf = env::var_os("OUT_DIR").unwrap().into();
    let dest = out_dir.join("driver.zip");
    let platform = PlaywrightPlatform::default();
    fs::write(out_dir.join("platform"), platform.to_string()).unwrap();
    download(&url(platform), &dest, platform);
    println!("cargo:rerun-if-changed=src/build.rs");
    println!("cargo:rustc-env=SEP={}", MAIN_SEPARATOR);
}

#[cfg(all(not(feature = "only-for-docs-rs"), not(unix)))]
fn download(url: &str, dest: &Path, _platform: PlaywrightPlatform) {
    let mut resp = reqwest::blocking::get(url).unwrap();
    let mut dest = File::create(dest).unwrap();
    resp.copy_to(&mut dest).unwrap();
}

#[cfg(all(not(feature = "only-for-docs-rs"), unix))]
fn download(url: &str, dest: &Path, platform: PlaywrightPlatform) {
    // Persistent cache location: /tmp does not survive reboots or target
    // cleanups, and the driver CDN URL of this old driver version is dead, so
    // a wiped /tmp cache broke every rebuild. $HOME/.cache survives both.
    let cache_dir = match env::var_os("HOME") {
        Some(home) => PathBuf::from(home).join(".cache/build-playwright-rust"),
        None => PathBuf::from("/tmp/build-playwright-rust"),
    };
    let cached = cache_dir.join(format!("driver-{DRIVER_VERSION}-{platform}.zip"));
    // Keep accepting the old cache name so existing local checkouts can build
    // without downloading the driver again. The cache is useful in release
    // builds too, where the previous implementation always accessed the CDN.
    let legacy_cached = cache_dir.join("driver.zip");
    for cached in [&cached, &legacy_cached] {
        if is_valid_driver(cached) {
            fs::copy(cached, dest).unwrap();
            check_size(dest);
            return;
        }
    }

    let mut resp = reqwest::blocking::get(url)
        .unwrap_or_else(|error| {
            panic!(
                "failed to download Playwright driver from {}: {}",
                url, error
            )
        })
        .error_for_status()
        .unwrap_or_else(|error| panic!("Playwright driver download failed for {}: {}", url, error));
    let mut dest_file = File::create(dest).unwrap();
    resp.copy_to(&mut dest_file).unwrap();
    check_size(dest);
    fs::create_dir_all(cache_dir).unwrap();
    fs::copy(dest, cached).unwrap();
}

fn is_valid_driver(path: &Path) -> bool {
    path.is_file() && size(path) > MIN_DRIVER_SIZE
}

fn size(p: &Path) -> u64 {
    let maybe_metadata = p.metadata().ok();
    let size = maybe_metadata
        .as_ref()
        .map(fs::Metadata::len)
        .unwrap_or_default();
    size
}

fn check_size(p: &Path) {
    let actual_size = size(p);
    assert!(
        actual_size > MIN_DRIVER_SIZE,
        "downloaded Playwright driver is unexpectedly small: {} bytes ({})",
        actual_size,
        p.display()
    );
}

// No network access
#[cfg(feature = "only-for-docs-rs")]
fn download(_url: &str, dest: &Path, _platform: PlaywrightPlatform) {
    File::create(dest).unwrap();
}

fn url(platform: PlaywrightPlatform) -> String {
    // let next = DRIVER_VERSION
    //    .contains("next")
    //    .then(|| "/next")
    //    .unwrap_or_default();
    let next = "/next";
    format!(
        "https://playwright.azureedge.net/builds/driver{}/playwright-{}-{}.zip",
        next, DRIVER_VERSION, platform
    )
}

#[derive(Clone, Copy)]
enum PlaywrightPlatform {
    Linux,
    Win32,
    Win32x64,
    Mac,
}

impl fmt::Display for PlaywrightPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Linux => write!(f, "linux"),
            Self::Win32 => write!(f, "win32"),
            Self::Win32x64 => write!(f, "win32_x64"),
            Self::Mac => write!(f, "mac"),
        }
    }
}

impl Default for PlaywrightPlatform {
    fn default() -> Self {
        match env::var("CARGO_CFG_TARGET_OS").as_deref() {
            Ok("linux") => return PlaywrightPlatform::Linux,
            Ok("macos") => return PlaywrightPlatform::Mac,
            _ => (),
        };
        if env::var("CARGO_CFG_WINDOWS").is_ok() {
            if env::var("CARGO_CFG_TARGET_POINTER_WIDTH").as_deref() == Ok("64") {
                PlaywrightPlatform::Win32x64
            } else {
                PlaywrightPlatform::Win32
            }
        } else if env::var("CARGO_CFG_UNIX").is_ok() {
            PlaywrightPlatform::Linux
        } else {
            panic!("Unsupported plaform");
        }
    }
}
