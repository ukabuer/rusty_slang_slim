#[path = "build_support/json.rs"]
mod json;
#[path = "build_support/manifest.rs"]
mod manifest;
#[path = "build_support/sha256.rs"]
mod sha256;
#[path = "build_support/zip.rs"]
mod zip;

use manifest::{GitHubRelease, NativeManifest};
use sha256::Sha256;
use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};
use std::time::UNIX_EPOCH;

const MANIFEST_SCHEMA_VERSION: u32 = 1;
const ABI_VERSION: u32 = 2;
const SUPPORTED_TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-linux-android"];
const MERGED_LIBRARY_NAME: &str = "slang-slim";
const DEFAULT_RELEASE_BASE_URL: &str =
    "https://github.com/ukabuer/rusty_slang_slim/releases/download";
const DEFAULT_GITHUB_API_BASE_URL: &str = "https://api.github.com";
const DEFAULT_GITHUB_REPOSITORY: &str = "ukabuer/rusty_slang_slim";

const ENV_NATIVE_DIR: &str = "SLANG_SLIM_NATIVE_DIR";
const ENV_NATIVE_ARCHIVE: &str = "SLANG_SLIM_NATIVE_ARCHIVE";
const ENV_FROM_SOURCE: &str = "SLANG_SLIM_FROM_SOURCE";
const ENV_NATIVE_SHA256: &str = "SLANG_SLIM_NATIVE_SHA256";
const ENV_CACHE_DIR: &str = "SLANG_SLIM_CACHE_DIR";
const ENV_RELEASE_BASE_URL: &str = "SLANG_SLIM_RELEASE_BASE_URL";
const ENV_DISABLE_DOWNLOAD: &str = "SLANG_SLIM_DISABLE_DOWNLOAD";
const ENV_ANDROID_NDK_HOME: &str = "ANDROID_NDK_HOME";
const ENV_ANDROID_NDK_ROOT: &str = "ANDROID_NDK_ROOT";
const NATIVE_ARCHIVE_PREFIX: &str = "slang-slim-native-v";
const VERIFIED_STAMP_NAME: &str = ".slang-slim-verified";

#[derive(Clone, Copy, Eq, PartialEq)]
enum PayloadCheck {
    Full,
    Cached,
}

type BuildResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Clone, Copy)]
struct LocalLibrary {
    name: &'static str,
    relative_path: &'static str,
}

struct LocalNativeLayout {
    libraries: &'static [LocalLibrary],
    runtime_libraries: &'static [&'static str],
    system_libraries: &'static [&'static str],
    arguments: &'static [&'static str],
}

const WINDOWS_LOCAL_LIBRARIES: &[LocalLibrary] = &[
    LocalLibrary {
        name: "slang-slim-c-api",
        relative_path: "Release/slang-slim-c-api.lib",
    },
    LocalLibrary {
        name: "slang-compiler",
        relative_path: "slang/Release/lib/slang-compiler.lib",
    },
    LocalLibrary {
        name: "compiler-core",
        relative_path: "slang/Release/lib/compiler-core.lib",
    },
    LocalLibrary {
        name: "core",
        relative_path: "slang/Release/lib/core.lib",
    },
    LocalLibrary {
        name: "miniz",
        relative_path: "slang/external/miniz/Release/miniz.lib",
    },
    LocalLibrary {
        name: "lz4",
        relative_path: "slang/external/lz4/build/cmake/Release/lz4.lib",
    },
    LocalLibrary {
        name: "cmark-gfm",
        relative_path: "slang/external/cmark/src/Release/cmark-gfm.lib",
    },
];

const ANDROID_LOCAL_LIBRARIES: &[LocalLibrary] = &[
    LocalLibrary {
        name: "slang-slim-c-api",
        relative_path: "Release/libslang-slim-c-api.a",
    },
    LocalLibrary {
        name: "slang-compiler",
        relative_path: "slang/Release/lib/libslang-compiler.a",
    },
    LocalLibrary {
        name: "compiler-core",
        relative_path: "slang/Release/lib/libcompiler-core.a",
    },
    LocalLibrary {
        name: "core",
        relative_path: "slang/Release/lib/libcore.a",
    },
    LocalLibrary {
        name: "miniz",
        relative_path: "slang/external/miniz/Release/libminiz.a",
    },
    LocalLibrary {
        name: "lz4",
        relative_path: "slang/external/lz4/build/cmake/Release/liblz4.a",
    },
    LocalLibrary {
        name: "cmark-gfm",
        relative_path: "slang/external/cmark/src/Release/libcmark-gfm.a",
    },
];

const WINDOWS_RUNTIME_LIBRARIES: &[&str] = &[];
const WINDOWS_SYSTEM_LIBRARIES: &[&str] = &[
    "kernel32", "user32", "gdi32", "winspool", "shell32", "ole32", "oleaut32", "uuid", "comdlg32",
    "advapi32",
];
const WINDOWS_LINK_ARGUMENTS: &[&str] = &[];

const ANDROID_RUNTIME_LIBRARIES: &[&str] = &["c++_static", "c++abi"];
const ANDROID_SYSTEM_LIBRARIES: &[&str] = &["dl", "atomic", "m"];
const ANDROID_LINK_ARGUMENTS: &[&str] = &["-pthread"];

fn main() {
    for file in [
        "build.rs",
        "build_support/json.rs",
        "build_support/manifest.rs",
        "build_support/sha256.rs",
        "build_support/zip.rs",
    ] {
        println!("cargo::rerun-if-changed={file}");
    }
    let workspace_header = "../../native/include/slang_c_api.h";
    if Path::new(workspace_header).exists() {
        println!("cargo::rerun-if-changed={workspace_header}");
    }
    println!("cargo::rustc-check-cfg=cfg(slang_slim_native_linked)");
    for variable in [
        ENV_NATIVE_DIR,
        ENV_NATIVE_ARCHIVE,
        ENV_FROM_SOURCE,
        ENV_NATIVE_SHA256,
        ENV_CACHE_DIR,
        ENV_RELEASE_BASE_URL,
        ENV_DISABLE_DOWNLOAD,
        ENV_ANDROID_NDK_HOME,
        ENV_ANDROID_NDK_ROOT,
        "CARGO_NET_OFFLINE",
        "CARGO_HOME",
        "CARGO_CFG_TARGET_FEATURE",
        "CARGO_FEATURE_NATIVE",
        "DOCS_RS",
    ] {
        println!("cargo::rerun-if-env-changed={variable}");
    }

    if let Err(error) = run() {
        panic!("slang-slim-sys native setup failed: {error}");
    }
}

fn run() -> BuildResult<()> {
    if env::var_os("DOCS_RS").is_some() {
        println!("cargo::warning=slang-slim-sys skips native linking on docs.rs");
        return Ok(());
    }

    let target = required_env("TARGET")?;
    let version = required_env("CARGO_PKG_VERSION")?;
    let archive_name = native_archive_name(&version, &target);
    let native_dir = env::var_os(ENV_NATIVE_DIR);
    let native_archive = env::var_os(ENV_NATIVE_ARCHIVE);
    let from_source = env_truthy(ENV_FROM_SOURCE);
    if from_source {
        println!("cargo::rerun-if-changed=../../native");
        println!("cargo::rerun-if-changed=../../third_party/slang");
        if native_dir.is_some() || native_archive.is_some() {
            println!(
                "cargo::warning={ENV_FROM_SOURCE}=1 takes precedence over native archive/directory overrides"
            );
        }
    } else if native_dir.is_some() && native_archive.is_some() {
        return Err(format!("set only one of {ENV_NATIVE_DIR} and {ENV_NATIVE_ARCHIVE}").into());
    }

    let native_required = env::var_os("CARGO_FEATURE_NATIVE").is_some();
    if !native_required && native_dir.is_none() && native_archive.is_none() && !from_source {
        println!(
            "cargo::warning=slang-slim-sys built without feature `native`; native linking is skipped. Set {ENV_NATIVE_ARCHIVE}, {ENV_NATIVE_DIR}, or {ENV_FROM_SOURCE}=1 to exercise native linking"
        );
        return Ok(());
    }
    if !SUPPORTED_TARGETS.contains(&target.as_str()) {
        return Err(format!(
            "unsupported Rust target {target}; supported targets: {}",
            SUPPORTED_TARGETS.join(", ")
        )
        .into());
    }
    ensure_supported_runtime(&target)?;

    if from_source {
        let repository_root = repository_root()?;
        let _lock = acquire_source_build_lock(&repository_root)?;
        let build_root = build_native_from_source(&repository_root, &target)?;
        emit_local_build_link_instructions(&build_root, &target)?;
        return Ok(());
    }

    let (native_root, manifest) = if let Some(path) = native_dir {
        let path = resolve_user_path(path)?;
        println!(
            "cargo::rerun-if-changed={}",
            path.join("manifest.json").display()
        );
        let manifest = validate_native_root(&path, &target, &version, PayloadCheck::Full)?;
        (path, manifest)
    } else {
        let archive_source = native_archive.map(resolve_user_path).transpose()?;
        if let Some(path) = archive_source.as_ref() {
            println!("cargo::rerun-if-changed={}", path.display());
        }
        let release_base_url = release_base_url();
        let archive_url = if archive_source.is_none() {
            Some(native_archive_url(&release_base_url, &version, &target))
        } else {
            None
        };
        let release_api_url = if archive_source.is_none() {
            github_release_api_url(&release_base_url, &version)
        } else {
            None
        };
        let cache_root = cache_root()?;
        fs::create_dir_all(&cache_root)?;
        let lock_path = cache_root.join(format!("{target}.lock"));
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&lock_path)?;
        lock.lock()?;

        let expected_hash = resolve_archive_hash(
            &cache_root,
            &archive_name,
            archive_source.as_deref(),
            release_api_url.as_deref(),
        )?;
        let target_root = cache_root.join("artifacts").join(&target);
        let extracted_root = target_root.join(&expected_hash);
        if let Some(manifest) = try_reuse_extracted(&extracted_root, &target, &version) {
            (extracted_root, manifest)
        } else {
            let cached_archive = ensure_cached_archive(
                &cache_root,
                &archive_name,
                &expected_hash,
                archive_source.as_deref(),
                archive_url.as_deref(),
            )?;
            extract_archive(
                &target_root,
                &extracted_root,
                &cached_archive,
                &target,
                &version,
            )?
        }
    };

    emit_link_instructions(&native_root, &manifest)?;
    Ok(())
}

fn ensure_supported_runtime(target: &str) -> BuildResult<()> {
    if target != "x86_64-pc-windows-msvc" {
        return Ok(());
    }
    let target_features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    if target_features
        .split(',')
        .any(|feature| feature.trim() == "crt-static")
    {
        return Err(
            ("Windows native assets currently use the dynamic MSVC CRT (/MD); remove Rust "
                .to_owned()
                + "target feature `crt-static` or use a future static-CRT asset")
                .into(),
        );
    }
    Ok(())
}

fn required_env(name: &str) -> BuildResult<String> {
    env::var(name).map_err(|_| format!("Cargo did not provide {name}").into())
}

fn resolve_user_path(value: OsString) -> BuildResult<PathBuf> {
    let path = PathBuf::from(value);
    if path.is_absolute() {
        return Ok(path);
    }
    Ok(PathBuf::from(required_env("CARGO_MANIFEST_DIR")?).join(path))
}

fn resolve_archive_hash(
    cache_root: &Path,
    archive_name: &str,
    local_archive: Option<&Path>,
    remote_api_url: Option<&str>,
) -> BuildResult<String> {
    if let Some(value) = env::var_os(ENV_NATIVE_SHA256) {
        return normalize_sha256(&value.to_string_lossy());
    }
    if let Some(archive) = local_archive {
        return sha256_file(archive);
    }
    if let Some(api_url) = remote_api_url {
        return remote_asset_digest(cache_root, api_url, archive_name);
    }
    Err(format!(
        "no checksum source is available for the native archive; set {ENV_NATIVE_SHA256} when using a custom release mirror"
    )
    .into())
}

fn native_archive_name(version: &str, target: &str) -> String {
    format!("{NATIVE_ARCHIVE_PREFIX}{version}-{target}.zip")
}

fn native_archive_url(base_url: &str, version: &str, target: &str) -> String {
    format!(
        "{}/v{version}/{}",
        base_url.trim_end_matches('/'),
        native_archive_name(version, target)
    )
}

fn github_release_api_url(base_url: &str, version: &str) -> Option<String> {
    if base_url.trim_end_matches('/') != DEFAULT_RELEASE_BASE_URL {
        return None;
    }
    Some(format!(
        "{DEFAULT_GITHUB_API_BASE_URL}/repos/{DEFAULT_GITHUB_REPOSITORY}/releases/tags/v{version}"
    ))
}

fn release_base_url() -> String {
    env::var(ENV_RELEASE_BASE_URL)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_RELEASE_BASE_URL.to_owned())
}

fn normalize_sha256(value: &str) -> BuildResult<String> {
    let value = value.trim().to_ascii_lowercase();
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("invalid SHA-256 value {value:?}").into());
    }
    Ok(value)
}

fn cache_root() -> BuildResult<PathBuf> {
    if let Some(path) = env::var_os(ENV_CACHE_DIR) {
        return resolve_user_path(path);
    }
    if let Some(path) = env::var_os("CARGO_HOME") {
        return Ok(PathBuf::from(path).join("slang-slim/native"));
    }
    if let Some(path) = env::var_os("USERPROFILE") {
        return Ok(PathBuf::from(path).join(".cargo/slang-slim/native"));
    }
    if let Some(path) = env::var_os("HOME") {
        return Ok(PathBuf::from(path).join(".cargo/slang-slim/native"));
    }
    Ok(PathBuf::from(required_env("OUT_DIR")?).join("slang-slim-cache"))
}

fn ensure_cached_archive(
    cache_root: &Path,
    archive_name: &str,
    expected_hash: &str,
    local_archive: Option<&Path>,
    remote_url: Option<&str>,
) -> BuildResult<PathBuf> {
    validate_single_line("archive name", archive_name)?;
    if Path::new(archive_name)
        .file_name()
        .and_then(|name| name.to_str())
        != Some(archive_name)
    {
        return Err(format!("archive name must be a plain file name: {archive_name}").into());
    }

    let expected_hash = normalize_sha256(expected_hash)?;
    let download_directory = cache_root.join("downloads").join(&expected_hash);
    fs::create_dir_all(&download_directory)?;
    let cached_archive = download_directory.join(archive_name);
    if cached_archive.is_file() {
        if sha256_file(&cached_archive)? == expected_hash {
            return Ok(cached_archive);
        }
        fs::remove_file(&cached_archive)?;
    }

    let temporary = unique_temporary_path(&download_directory, "archive.part")?;
    let result: BuildResult<()> = (|| {
        let source_description = if let Some(source) = local_archive {
            fs::copy(source, &temporary)?;
            format!("native archive {}", source.display())
        } else {
            let url = remote_url.ok_or_else(|| {
                format!("a remote archive URL is required when {ENV_NATIVE_ARCHIVE} is not set")
            })?;
            if downloads_disabled() {
                return Err(format!(
                    "native archive is not cached and downloads are disabled; provide {ENV_NATIVE_ARCHIVE}"
                )
                .into());
            }
            download(url, &temporary)?;
            format!("downloaded {url}")
        };
        let actual_hash = sha256_file(&temporary)?;
        if actual_hash != expected_hash {
            return Err(format!(
                "{source_description} has SHA-256 {actual_hash}, expected {expected_hash}"
            )
            .into());
        }
        fs::rename(&temporary, &cached_archive)?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(cached_archive)
}

fn remote_asset_digest(
    cache_root: &Path,
    api_url: &str,
    archive_name: &str,
) -> BuildResult<String> {
    let digest_directory = cache_root.join("digests");
    fs::create_dir_all(&digest_directory)?;
    let cache_key = format!("{api_url}\n{archive_name}");
    let digest_path =
        digest_directory.join(format!("{}.digest", sha256_bytes(cache_key.as_bytes())));
    if digest_path.is_file() {
        match normalize_github_digest(&fs::read_to_string(&digest_path)?) {
            Ok(hash) => return Ok(hash),
            Err(error) if downloads_disabled() => {
                return Err(format!(
                    "cached native release digest {} is invalid and downloads are disabled: {error}",
                    digest_path.display()
                )
                .into());
            }
            Err(_) => fs::remove_file(&digest_path)?,
        }
    }
    if downloads_disabled() {
        return Err(format!(
            "native release asset digest is not cached and downloads are disabled; provide {ENV_NATIVE_SHA256} or {ENV_NATIVE_ARCHIVE}"
        )
        .into());
    }

    println!("cargo::warning=querying native asset digest from {api_url}");
    let headers = [
        "Accept: application/vnd.github+json",
        "X-GitHub-Api-Version: 2022-11-28",
        "User-Agent: slang-slim-sys",
    ];
    let body = String::from_utf8(fetch(api_url, &headers, None)?.stdout)?;
    let release = GitHubRelease::parse(&body)
        .map_err(|error| format!("invalid GitHub Release API response from {api_url}: {error}"))?;
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == archive_name)
        .ok_or_else(|| format!("GitHub Release API response has no asset named {archive_name}"))?;
    let digest = asset.digest.as_deref().ok_or_else(|| {
        format!(
            "GitHub Release asset {archive_name} has no SHA-256 digest; set {ENV_NATIVE_SHA256}"
        )
    })?;
    let hash = normalize_github_digest(digest)?;
    let temporary = unique_temporary_path(&digest_directory, "digest.part")?;
    let result: BuildResult<String> = (|| {
        let mut output = File::create(&temporary)?;
        output.write_all(digest.as_bytes())?;
        output.flush()?;
        fs::rename(&temporary, &digest_path)?;
        Ok(hash)
    })();
    if result.is_err() && temporary.exists() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn normalize_github_digest(value: &str) -> BuildResult<String> {
    let (algorithm, digest) = value
        .trim()
        .split_once(':')
        .ok_or_else(|| format!("invalid GitHub asset digest {value:?}"))?;
    if !algorithm.eq_ignore_ascii_case("sha256") {
        return Err(format!("unsupported GitHub asset digest algorithm {algorithm:?}").into());
    }
    normalize_sha256(digest)
}

fn sha256_bytes(value: &[u8]) -> String {
    let mut digest = Sha256::new();
    digest.update(value);
    sha256::hex(digest.finalize())
}

fn downloads_disabled() -> bool {
    env_truthy(ENV_DISABLE_DOWNLOAD) || env_truthy("CARGO_NET_OFFLINE")
}

fn env_truthy(name: &str) -> bool {
    env::var(name)
        .map(|value| {
            matches!(
                value.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn download(url: &str, destination: &Path) -> BuildResult<()> {
    println!("cargo::warning=downloading slang-slim native asset from {url}");
    fetch(url, &[], Some(destination))?;
    Ok(())
}

fn fetch(url: &str, headers: &[&str], destination: Option<&Path>) -> BuildResult<Output> {
    const OFFLINE: &str =
        "provide SLANG_SLIM_NATIVE_ARCHIVE or SLANG_SLIM_NATIVE_DIR for offline builds";
    if !url.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
    }) {
        return Err(format!("native asset URL must use HTTP or HTTPS: {url}; {OFFLINE}").into());
    }
    let mut curl = Command::new("curl");
    curl.args([
        "-q",
        "-fsSL",
        "--globoff",
        "--proto",
        "=http,https",
        "--proto-redir",
        "=http,https",
    ]);
    for header in headers {
        curl.args(["-H", header]);
    }
    if let Some(path) = destination {
        curl.arg("-o").arg(path);
    }
    let output = curl
        .args(["--", url])
        .output()
        .map_err(|error| format!("could not run curl for {url}: {error}; {OFFLINE}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let details = stderr.trim();
        return Err(format!(
            "curl failed for {url} ({}): {}; {OFFLINE}",
            output.status,
            if details.is_empty() {
                "no stderr output"
            } else {
                details
            },
        )
        .into());
    }
    Ok(output)
}

fn try_reuse_extracted(
    extracted_root: &Path,
    target: &str,
    version: &str,
) -> Option<NativeManifest> {
    if !extracted_root.is_dir() {
        return None;
    }
    if let Ok(manifest) =
        validate_native_root(extracted_root, target, version, PayloadCheck::Cached)
    {
        return Some(manifest);
    }
    if let Ok(manifest) = validate_native_root(extracted_root, target, version, PayloadCheck::Full)
    {
        let _ = write_verified_stamp(extracted_root, &manifest);
        return Some(manifest);
    }
    None
}

fn extract_archive(
    target_root: &Path,
    extracted_root: &Path,
    archive_path: &Path,
    target: &str,
    version: &str,
) -> BuildResult<(PathBuf, NativeManifest)> {
    fs::create_dir_all(target_root)?;
    if extracted_root.is_dir() {
        remove_cache_directory(target_root, extracted_root)?;
    }

    let temporary = unique_temporary_path(target_root, "extract.part")?;
    fs::create_dir(&temporary)?;
    let extraction_result = (|| -> BuildResult<NativeManifest> {
        zip::extract(archive_path, &temporary)
            .map_err(|error| format!("could not extract {}: {error}", archive_path.display()))?;
        let manifest = validate_native_root(&temporary, target, version, PayloadCheck::Full)?;
        write_verified_stamp(&temporary, &manifest)?;
        fs::rename(&temporary, extracted_root)?;
        Ok(manifest)
    })();
    if extraction_result.is_err() && temporary.exists() {
        let _ = remove_cache_directory(target_root, &temporary);
    }
    Ok((extracted_root.to_path_buf(), extraction_result?))
}

fn unique_temporary_path(parent: &Path, stem: &str) -> BuildResult<PathBuf> {
    for counter in 0..1000_u32 {
        let candidate = parent.join(format!(".{stem}-{}-{counter}", std::process::id()));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "could not allocate a temporary path below {}",
        parent.display()
    )
    .into())
}

fn remove_cache_directory(parent: &Path, path: &Path) -> BuildResult<()> {
    let parent = parent.canonicalize()?;
    let path = path.canonicalize()?;
    if path == parent || !path.starts_with(&parent) {
        return Err(format!("refusing to remove cache path {}", path.display()).into());
    }
    fs::remove_dir_all(path)?;
    Ok(())
}

fn file_modified_stamp(metadata: &fs::Metadata) -> BuildResult<(u64, u32)> {
    let modified = metadata.modified()?;
    let duration = modified.duration_since(UNIX_EPOCH).unwrap_or_default();
    Ok((duration.as_secs(), duration.subsec_nanos()))
}

fn format_verified_stamp(native_root: &Path, manifest: &NativeManifest) -> BuildResult<String> {
    let mut output = String::new();
    for file in &manifest.files {
        let relative = safe_relative_path(&file.path)?;
        let path = native_root.join(&relative);
        let metadata = fs::metadata(&path)?;
        let (secs, nanos) = file_modified_stamp(&metadata)?;
        let hash = normalize_sha256(&file.sha256)?;
        output.push_str(&format!(
            "{}\t{secs}\t{nanos}\t{hash}\t{}\n",
            file.size, file.path
        ));
    }
    Ok(output)
}

fn write_verified_stamp(native_root: &Path, manifest: &NativeManifest) -> BuildResult<()> {
    let content = format_verified_stamp(native_root, manifest)?;
    let stamp_path = native_root.join(VERIFIED_STAMP_NAME);
    let temporary = unique_temporary_path(native_root, "verified.part")?;
    let result: BuildResult<()> = (|| {
        let mut output = File::create(&temporary)?;
        output.write_all(content.as_bytes())?;
        output.flush()?;
        fs::rename(&temporary, &stamp_path)?;
        Ok(())
    })();
    if result.is_err() && temporary.exists() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn validate_native_root(
    native_root: &Path,
    expected_target: &str,
    expected_version: &str,
    payload_check: PayloadCheck,
) -> BuildResult<NativeManifest> {
    let manifest_path = native_root.join("manifest.json");
    let manifest =
        NativeManifest::parse(&fs::read_to_string(&manifest_path)?).map_err(|error| {
            format!(
                "invalid native manifest {}: {error}",
                manifest_path.display()
            )
        })?;
    if manifest.schema_version != MANIFEST_SCHEMA_VERSION
        || manifest.package != "slang-slim-native"
        || manifest.abi_version != ABI_VERSION
        || manifest.target != expected_target
        || manifest.version != expected_version
    {
        return Err(format!(
            "{} does not match package slang-slim-native ABI {ABI_VERSION}, version \
             {expected_version}, target {expected_target}",
            manifest_path.display()
        )
        .into());
    }
    if manifest.link.kind != "static" {
        return Err(format!("unsupported native link kind {}", manifest.link.kind).into());
    }

    let expected_library_path = merged_library_path(expected_target)?;
    if manifest.link.libraries.len() != 1 {
        return Err(format!(
            "native package must expose exactly one merged library named {MERGED_LIBRARY_NAME}; found {}",
            manifest.link.libraries.len()
        )
        .into());
    }
    let merged_library = &manifest.link.libraries[0];
    if merged_library.name != MERGED_LIBRARY_NAME || merged_library.path != expected_library_path {
        return Err(format!(
            "native package must expose {MERGED_LIBRARY_NAME} at {expected_library_path}; found {} at {}",
            merged_library.name, merged_library.path
        )
        .into());
    }

    let search_relative = safe_relative_path(&manifest.link.search_path)?;
    let mut recorded_paths = HashSet::new();
    let expected_stamp = match payload_check {
        PayloadCheck::Full => None,
        PayloadCheck::Cached => {
            let stamp_path = native_root.join(VERIFIED_STAMP_NAME);
            Some(fs::read_to_string(&stamp_path)?)
        }
    };
    let mut computed_stamp = String::new();
    for file in &manifest.files {
        let relative = safe_relative_path(&file.path)?;
        if !recorded_paths.insert(relative.clone()) {
            return Err(format!("duplicate manifest file {}", file.path).into());
        }
        let path = native_root.join(relative);
        let metadata = fs::metadata(&path)?;
        if !metadata.is_file() || metadata.len() != file.size {
            return Err(format!("native payload size mismatch for {}", path.display()).into());
        }
        let expected_hash = normalize_sha256(&file.sha256)?;
        match payload_check {
            PayloadCheck::Full => {
                let actual_hash = sha256_file(&path)?;
                if actual_hash != expected_hash {
                    return Err(format!(
                        "native payload {} has SHA-256 {actual_hash}, expected {expected_hash}",
                        path.display()
                    )
                    .into());
                }
            }
            PayloadCheck::Cached => {
                let (secs, nanos) = file_modified_stamp(&metadata)?;
                computed_stamp.push_str(&format!(
                    "{}\t{secs}\t{nanos}\t{expected_hash}\t{}\n",
                    file.size, file.path
                ));
            }
        }
    }
    if let Some(expected_stamp) = expected_stamp
        && expected_stamp != computed_stamp
    {
        return Err("cached native payload stamp mismatch".into());
    }

    for library in &manifest.link.libraries {
        validate_link_name(&library.name)?;
        let relative = safe_relative_path(&library.path)?;
        if !relative.starts_with(&search_relative)
            || !recorded_paths.contains(&relative)
            || !native_root.join(relative).is_file()
        {
            return Err(format!(
                "native library {} is missing from the payload",
                library.path
            )
            .into());
        }
    }
    for library in &manifest.link.runtime_libraries {
        validate_link_name(library)?;
    }
    for library in &manifest.link.system_libraries {
        validate_link_name(library)?;
    }
    for argument in &manifest.link.arguments {
        validate_single_line("link argument", argument)?;
    }
    Ok(manifest)
}

fn merged_library_path(target: &str) -> BuildResult<&'static str> {
    match target {
        "x86_64-pc-windows-msvc" => Ok("lib/slang-slim.lib"),
        "aarch64-linux-android" => Ok("lib/libslang-slim.a"),
        _ => Err(format!("unsupported Rust target {target} for merged native library").into()),
    }
}

fn safe_relative_path(value: &str) -> BuildResult<PathBuf> {
    validate_single_line("relative path", value)?;
    let path = PathBuf::from(value);
    if path.as_os_str().is_empty()
        || path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(format!("unsafe relative path {value:?}").into());
    }
    Ok(path)
}

fn validate_link_name(value: &str) -> BuildResult<()> {
    validate_single_line("link library", value)?;
    if value.is_empty()
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'+' | b'.'))
    {
        return Err(format!("invalid link library name {value:?}").into());
    }
    Ok(())
}

fn validate_single_line(label: &str, value: &str) -> BuildResult<()> {
    if value.contains('\r') || value.contains('\n') {
        return Err(format!("{label} must be a single line").into());
    }
    Ok(())
}

fn repository_root() -> BuildResult<PathBuf> {
    let manifest_dir = PathBuf::from(required_env("CARGO_MANIFEST_DIR")?);
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "could not determine the repository root".into())
}

fn acquire_source_build_lock(repository_root: &Path) -> BuildResult<File> {
    let build_directory = repository_root.join("build");
    fs::create_dir_all(&build_directory)?;
    let lock_path = build_directory.join("slang-slim-source.lock");
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path)?;
    lock.lock()?;
    Ok(lock)
}

fn run_cmake<I, S>(
    source_directory: &Path,
    arguments: I,
    environment: &[(&str, &OsStr)],
    description: &str,
) -> BuildResult<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new("cmake");
    command.current_dir(source_directory);
    for argument in arguments {
        command.arg(argument);
    }
    for (name, value) in environment {
        command.env(name, value);
    }
    let status = command
        .status()
        .map_err(|error| format!("{description}: failed to start CMake: {error}"))?;
    if !status.success() {
        return Err(format!("{description} failed with {status}").into());
    }
    Ok(())
}

fn ensure_cmake_configured(
    source_directory: &Path,
    build_directory: &Path,
    preset: &str,
    environment: &[(&str, &OsStr)],
) -> BuildResult<()> {
    if build_directory.join("CMakeCache.txt").is_file() {
        return Ok(());
    }
    run_cmake(
        source_directory,
        ["--preset", preset],
        environment,
        &format!("configure CMake preset {preset}"),
    )
}

fn android_ndk_home(repository_root: &Path) -> BuildResult<OsString> {
    for variable in [ENV_ANDROID_NDK_HOME, ENV_ANDROID_NDK_ROOT] {
        if let Some(value) = env::var_os(variable) {
            if Path::new(&value).is_dir() {
                return Ok(value);
            }
            return Err(format!(
                "{variable} does not point to a directory: {}",
                Path::new(&value).display()
            )
            .into());
        }
    }
    let bundled = repository_root.join("build/toolchains/android-ndk-r27d");
    if bundled.is_dir() {
        return Ok(bundled.into_os_string());
    }
    Err(format!(
        "Android source builds require {ENV_ANDROID_NDK_HOME} or {ENV_ANDROID_NDK_ROOT}, or build/toolchains/android-ndk-r27d"
    )
    .into())
}

fn ensure_android_host_tools(
    repository_root: &Path,
    source_directory: &Path,
    environment: &[(&str, &OsStr)],
) -> BuildResult<()> {
    let host_tools = repository_root.join("build/native/host-tools");
    let generator = host_tools.join("bin/slang-generate.exe");
    if generator.is_file() {
        return Ok(());
    }

    let windows_build = repository_root.join("build/native/windows-x64");
    ensure_cmake_configured(source_directory, &windows_build, "windows-x64", &[])?;
    run_cmake(
        source_directory,
        [
            "--build",
            "--preset",
            "windows-x64-generators",
            "--parallel",
        ],
        &[],
        "build Slang host generators",
    )?;

    let arguments = vec![
        OsString::from("--install"),
        windows_build.as_os_str().to_os_string(),
        OsString::from("--config"),
        OsString::from("Release"),
        OsString::from("--prefix"),
        host_tools.as_os_str().to_os_string(),
        OsString::from("--component"),
        OsString::from("generators"),
    ];
    run_cmake(
        source_directory,
        arguments,
        environment,
        "install Slang host generators",
    )
}

fn build_native_from_source(repository_root: &Path, target: &str) -> BuildResult<PathBuf> {
    let source_directory = repository_root.join("native");
    if !source_directory.join("CMakePresets.json").is_file() {
        return Err(format!(
            "native CMake source tree is missing {}",
            source_directory.display()
        )
        .into());
    }

    match target {
        "x86_64-pc-windows-msvc" => {
            let build_directory = repository_root.join("build/native/windows-x64");
            ensure_cmake_configured(&source_directory, &build_directory, "windows-x64", &[])?;
            run_cmake(
                &source_directory,
                ["--build", "--preset", "windows-x64-release", "--parallel"],
                &[],
                "build Windows native Slang",
            )?;
            Ok(build_directory)
        }
        "aarch64-linux-android" => {
            let ndk_home = android_ndk_home(repository_root)?;
            let environment = [(ENV_ANDROID_NDK_HOME, ndk_home.as_os_str())];
            ensure_android_host_tools(repository_root, &source_directory, &environment)?;

            let build_directory = repository_root.join("build/native/android-arm64");
            ensure_cmake_configured(
                &source_directory,
                &build_directory,
                "android-arm64",
                &environment,
            )?;
            run_cmake(
                &source_directory,
                ["--build", "--preset", "android-arm64-release", "--parallel"],
                &environment,
                "build Android native Slang",
            )?;
            Ok(build_directory)
        }
        _ => Err(format!("unsupported Rust target {target} for source build").into()),
    }
}

fn local_native_layout(target: &str) -> Option<LocalNativeLayout> {
    match target {
        "x86_64-pc-windows-msvc" => Some(LocalNativeLayout {
            libraries: WINDOWS_LOCAL_LIBRARIES,
            runtime_libraries: WINDOWS_RUNTIME_LIBRARIES,
            system_libraries: WINDOWS_SYSTEM_LIBRARIES,
            arguments: WINDOWS_LINK_ARGUMENTS,
        }),
        "aarch64-linux-android" => Some(LocalNativeLayout {
            libraries: ANDROID_LOCAL_LIBRARIES,
            runtime_libraries: ANDROID_RUNTIME_LIBRARIES,
            system_libraries: ANDROID_SYSTEM_LIBRARIES,
            arguments: ANDROID_LINK_ARGUMENTS,
        }),
        _ => None,
    }
}

fn emit_local_build_link_instructions(native_build_root: &Path, target: &str) -> BuildResult<()> {
    if !native_build_root.is_dir() {
        return Err(format!(
            "local native build directory {} does not exist",
            native_build_root.display()
        )
        .into());
    }
    let layout = local_native_layout(target)
        .ok_or_else(|| format!("unsupported Rust target {target} for local native build"))?;

    let mut search_paths = Vec::new();
    for library in layout.libraries {
        let relative = safe_relative_path(library.relative_path)?;
        let path = native_build_root.join(&relative);
        if !path.is_file() {
            return Err(format!(
                "local native library {} is missing; build the Release target before running Cargo",
                path.display()
            )
            .into());
        }
        println!("cargo::rerun-if-changed={}", path.display());
        let parent = path
            .parent()
            .ok_or_else(|| format!("local native library {} has no parent", path.display()))?;
        if !search_paths.iter().any(|candidate| candidate == parent) {
            search_paths.push(parent.to_owned());
        }
    }

    for search_path in search_paths {
        println!("cargo::rustc-link-search=native={}", search_path.display());
    }
    emit_runtime_link_search_path(
        target,
        layout
            .runtime_libraries
            .iter()
            .any(|library| matches!(*library, "c++_static" | "c++abi")),
        None,
    )?;
    for library in layout.libraries {
        println!("cargo::rustc-link-lib=static={}", library.name);
    }
    for library in layout.runtime_libraries {
        println!("cargo::rustc-link-lib=static={library}");
    }
    for library in layout.system_libraries {
        println!("cargo::rustc-link-lib={library}");
    }
    for argument in layout.arguments {
        println!("cargo::rustc-link-arg={argument}");
    }
    println!(
        "cargo::warning=using local native CMake build at {}; downloads are skipped",
        native_build_root.display()
    );
    println!(
        "cargo::metadata=native_root={}",
        native_build_root.display()
    );
    println!("cargo::rustc-cfg=slang_slim_native_linked");
    Ok(())
}

fn emit_link_instructions(native_root: &Path, manifest: &NativeManifest) -> BuildResult<()> {
    let search_path = native_root.join(safe_relative_path(&manifest.link.search_path)?);
    if !search_path.is_dir() {
        return Err(format!("native link directory {} is missing", search_path.display()).into());
    }
    println!("cargo::rustc-link-search=native={}", search_path.display());
    emit_runtime_link_search_path(
        &manifest.target,
        manifest
            .link
            .runtime_libraries
            .iter()
            .any(|library| matches!(library.as_str(), "c++_static" | "c++abi")),
        manifest.android_ndk_version.as_deref(),
    )?;
    for library in &manifest.link.libraries {
        println!("cargo::rustc-link-lib=static={}", library.name);
    }
    for library in &manifest.link.runtime_libraries {
        println!("cargo::rustc-link-lib=static={library}");
    }
    for library in &manifest.link.system_libraries {
        println!("cargo::rustc-link-lib={library}");
    }
    for argument in &manifest.link.arguments {
        println!("cargo::rustc-link-arg={argument}");
    }
    println!("cargo::metadata=native_root={}", native_root.display());
    println!("cargo::rustc-cfg=slang_slim_native_linked");
    Ok(())
}

fn emit_runtime_link_search_path(
    target: &str,
    needs_android_cxx_runtime: bool,
    expected_ndk_version: Option<&str>,
) -> BuildResult<()> {
    if target != "aarch64-linux-android" || !needs_android_cxx_runtime {
        return Ok(());
    }
    let library_directory = android_ndk_cxx_library_directory(expected_ndk_version)?;
    println!(
        "cargo::rustc-link-search=native={}",
        library_directory.display()
    );
    Ok(())
}

fn read_android_ndk_revision(ndk_root: &Path) -> Option<String> {
    let content = fs::read_to_string(ndk_root.join("source.properties")).ok()?;
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "Pkg.Revision" {
            let revision = value.trim();
            if !revision.is_empty() {
                return Some(revision.to_owned());
            }
        }
    }
    None
}

fn ndk_major_version(revision: &str) -> Option<&str> {
    let major = revision.trim().split('.').next()?;
    (!major.is_empty() && major.bytes().all(|byte| byte.is_ascii_digit())).then_some(major)
}

fn android_ndk_cxx_library_directory(expected_ndk_version: Option<&str>) -> BuildResult<PathBuf> {
    let mut configured_roots: Vec<PathBuf> = [ENV_ANDROID_NDK_HOME, ENV_ANDROID_NDK_ROOT]
        .into_iter()
        .filter_map(|name| {
            env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        })
        .collect();
    if configured_roots.is_empty()
        && let Ok(repo_root) = repository_root()
    {
        let bundled = repo_root.join("build/toolchains/android-ndk-r27d");
        if bundled.is_dir() {
            configured_roots.push(bundled);
        }
    }
    if configured_roots.is_empty() {
        return Err(format!(
            "Android native linking requires {ENV_ANDROID_NDK_HOME} or {ENV_ANDROID_NDK_ROOT} (or build/toolchains/android-ndk-r27d for a source build) to locate libc++_static.a and libc++abi.a"
        )
        .into());
    }

    let expected_major = expected_ndk_version.and_then(ndk_major_version);
    let mut diagnostics = Vec::new();
    let mut unversioned_fallback = None;

    for ndk_root in configured_roots {
        if !ndk_root.is_dir() {
            diagnostics.push(format!("{} is not a directory", ndk_root.display()));
            continue;
        }
        let prebuilt_root = ndk_root.join("toolchains/llvm/prebuilt");
        let entries = match fs::read_dir(&prebuilt_root) {
            Ok(entries) => entries,
            Err(error) => {
                diagnostics.push(format!("{}: {error}", prebuilt_root.display()));
                continue;
            }
        };
        let mut hosts: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        hosts.sort();
        let mut found_dir = None;
        for host in hosts {
            let library_directory = host.join("sysroot/usr/lib/aarch64-linux-android");
            if library_directory.join("libc++_static.a").is_file()
                && library_directory.join("libc++abi.a").is_file()
            {
                found_dir = Some(library_directory);
                break;
            }
        }
        let Some(library_directory) = found_dir else {
            diagnostics.push(format!(
                "{} has no aarch64-linux-android libc++_static.a and libc++abi.a",
                ndk_root.display()
            ));
            continue;
        };

        if let Some(expected_version) = expected_ndk_version {
            match read_android_ndk_revision(&ndk_root) {
                Some(actual_version) => {
                    let actual_major = ndk_major_version(&actual_version);
                    if expected_major.is_some() && actual_major != expected_major {
                        diagnostics.push(format!(
                            "{} is Android NDK {actual_version}, but the native package was built with NDK {expected_version} (major version mismatch can cause libc++ ABI link errors)",
                            ndk_root.display()
                        ));
                        continue;
                    }
                    return Ok(library_directory);
                }
                None => {
                    if unversioned_fallback.is_none() {
                        unversioned_fallback = Some((ndk_root, library_directory));
                    }
                }
            }
        } else {
            return Ok(library_directory);
        }
    }

    if let Some((ndk_root, library_directory)) = unversioned_fallback {
        println!(
            "cargo::warning=Android NDK at {} has no source.properties; skipping NDK version check against {}",
            ndk_root.display(),
            expected_ndk_version.unwrap_or("unknown")
        );
        return Ok(library_directory);
    }

    let detail = if diagnostics.is_empty() {
        String::new()
    } else {
        format!(" ({})", diagnostics.join("; "))
    };
    Err(format!(
        "could not locate a compatible Android NDK providing libc++_static.a and libc++abi.a via {ENV_ANDROID_NDK_HOME} or {ENV_ANDROID_NDK_ROOT}{detail}"
    )
    .into())
}

fn sha256_file(path: &Path) -> BuildResult<String> {
    let mut file = BufReader::new(File::open(path)?);
    let mut digest = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(sha256::hex(digest.finalize()))
}
