#[path = "../build_support/json.rs"]
mod json;
#[path = "../build_support/manifest.rs"]
mod manifest;
#[path = "../build_support/sha256.rs"]
mod sha256;
#[path = "../build_support/zip.rs"]
mod zip;

use flate2::{Compression, write::DeflateEncoder};
use manifest::{GitHubRelease, NativeManifest};
use sha256::Sha256;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

#[test]
fn sha256_fips_vectors() {
    for (input, expected) in [
        (
            "",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            "abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmno\
             ijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1",
        ),
    ] {
        let mut hash = Sha256::new();
        hash.update(input.as_bytes());
        assert_eq!(sha256::hex(hash.finalize()), expected);
    }
}

#[test]
fn sha256_streams_across_block_and_read_boundaries() {
    let data = vec![b'a'; 1_000_000];
    for size in [1, 55, 56, 63, 64, 65, 64 * 1024] {
        let mut hash = Sha256::new();
        for chunk in data.chunks(size) {
            hash.update(chunk);
            hash.update(&[]);
        }
        assert_eq!(
            sha256::hex(hash.finalize()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
            "chunk size {size}",
        );
    }
}

#[test]
fn json_primitives_strings_and_nesting() {
    use json::Value::*;
    assert_eq!(
        json::parse(
            r#" {"a":[null,true,false,-0,0,12,-12.25E+2,0.1e-2,{"b":"é\u00e9\ud83d\uDE00"}]} "#,
        )
        .unwrap(),
        Object(vec![(
            "a".into(),
            Array(vec![
                Null,
                True,
                False,
                Number("-0"),
                Number("0"),
                Number("12"),
                Number("-12.25E+2"),
                Number("0.1e-2"),
                Object(vec![("b".into(), String("éé😀".into()))]),
            ]),
        )]),
    );
    assert_eq!(
        json::parse(r#""\"\\\/\b\f\n\r\t\u0000""#).unwrap(),
        String("\"\\/\x08\x0c\n\r\t\0".into()),
    );
}

#[test]
fn json_rejects_malformed_inputs() {
    for input in [
        "",
        "null true",
        "nul",
        "undefined",
        "[",
        "[1,]",
        "[1 2]",
        "[,1]",
        "{",
        "{1:2}",
        r#"{"a":}"#,
        r#"{"a" 1}"#,
        r#"{"a":1,}"#,
        r#"{"a":1}garbage"#,
        "-",
        "+1",
        "01",
        ".1",
        "1.",
        "1e",
        "1e+-1",
        "--1",
        "1-2",
        "\"unescaped\nline\"",
        "\"unterminated",
        r#""bad\q""#,
        r#""\u000Z""#,
        r#""\u000""#,
        r#""\ud800""#,
        r#""\udc00""#,
        r#""\ud800\u0041""#,
        "\u{a0}true",
    ] {
        assert!(json::parse(input).is_err(), "accepted {input:?}");
    }
    let deep = "[".repeat(256) + "0" + &"]".repeat(256);
    assert!(json::parse(&deep).is_err());
}

// Captured from the v0.1.2 Windows package and public GitHub Release API.
const NATIVE_MANIFEST: &str = include_str!("fixtures/manifest.json");
const RELEASE_RESPONSE: &str = include_str!("fixtures/github-release.json");

#[test]
fn native_manifest_contract() {
    let manifest = NativeManifest::parse(NATIVE_MANIFEST).unwrap();
    assert_eq!(manifest.schema_version, 1);
    assert_eq!(manifest.abi_version, 1);
    assert_eq!(manifest.package, "slang-slim-native");
    assert_eq!(manifest.version, "0.1.2");
    assert_eq!(manifest.target, "x86_64-pc-windows-msvc");
    assert_eq!(manifest.android_ndk_version, None);
    assert_eq!(manifest.link.kind, "static");

    let with_ndk = NativeManifest::parse(&NATIVE_MANIFEST.replace(
        r#""target": "x86_64-pc-windows-msvc","#,
        r#""target": "aarch64-linux-android", "android_ndk_version": "27.3.13750724","#,
    ))
    .unwrap();
    assert_eq!(
        with_ndk.android_ndk_version.as_deref(),
        Some("27.3.13750724")
    );
    assert_eq!(manifest.link.search_path, "lib");
    assert_eq!(manifest.link.libraries[0].name, "slang-slim");
    assert_eq!(manifest.link.libraries[0].path, manifest.files[1].path);
    assert_eq!(manifest.files[1].size, 122_091_374);
    assert_eq!(manifest.files[1].sha256.len(), 64);
    assert_eq!(manifest.link.system_libraries[0], "kernel32");
    assert!(manifest.link.runtime_libraries.is_empty());
    assert!(manifest.link.arguments.is_empty());

    for (field, replacement) in [
        (r#""schema_version": 1"#, r#""unknown": 1"#),
        (r#""schema_version": 1"#, r#""schema_version": 4294967296"#),
        (r#""schema_version": 1"#, r#""schema_version": 1.0"#),
        (
            r#""schema_version": 1"#,
            r#""schema_version": 1, "schema\u005fversion": 1"#,
        ),
        (r#""runtime_libraries": []"#, r#""runtime_libraries": null"#),
        (r#""size": 27053"#, r#""size": -1"#),
        (r#""size": 27053"#, r#""size": 18446744073709551616"#),
        (r#""size": 27053"#, r#""size": "27053""#),
    ] {
        assert!(NativeManifest::parse(&NATIVE_MANIFEST.replace(field, replacement)).is_err());
    }
}

#[test]
fn github_release_contract() {
    let release = GitHubRelease::parse(RELEASE_RESPONSE).unwrap();
    assert_eq!(release.assets.len(), 2);
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == "slang-slim-native-v0.1.2-x86_64-pc-windows-msvc.zip")
        .unwrap();
    assert_eq!(
        asset.digest.as_deref(),
        Some("sha256:0d8337cc2ae9a36e7c2ed006e60029b1714296e43a2e7bcb0a538a95f5e239a8"),
    );

    let release =
        GitHubRelease::parse(r#"{"assets":[{"name":"absent"},{"name":"null","digest":null}]}"#)
            .unwrap();
    assert!(release.assets.iter().all(|asset| asset.digest.is_none()));
    for input in [
        r#"{}"#,
        r#"{"assets":null}"#,
        r#"{"assets":[{"digest":null}]}"#,
        r#"{"assets":[{"name":"test","digest":42}]}"#,
        r#"{"assets":[{"name":"test","digest":null,"digest":null}]}"#,
    ] {
        assert!(GitHubRelease::parse(input).is_err(), "accepted {input}");
    }
}

#[test]
fn zip_stored_deflate_and_nested_directories() {
    let mut directory = Member::file("lib/", b"", 0);
    directory.mode = 0o040755;
    let stored = Member::file("lib/regular.a", b"123456789", 0xcbf4_3926);
    let mut deflated = Member::file("include/slang_c_api.h", b"123456789", 0xcbf4_3926);
    deflated.deflate = true;
    deflated.descriptor = true;
    let archive = make_zip(&[directory, stored, deflated], false);
    let fixture = ZipFixture::new();
    fixture.extract(&archive).unwrap();
    assert_eq!(
        fs::read(fixture.output.join("lib/regular.a")).unwrap(),
        b"123456789"
    );
    assert_eq!(
        fs::read(fixture.output.join("include/slang_c_api.h")).unwrap(),
        b"123456789"
    );
}

#[test]
fn zip64_directory_and_entry_metadata() {
    let mut member = Member::file("lib/archive.a", b"123456789", 0xcbf4_3926);
    member.deflate = true;
    member.descriptor = true;
    let fixture = ZipFixture::new();
    fixture.extract(&make_zip(&[member], true)).unwrap();
    assert_eq!(
        fs::read(fixture.output.join("lib/archive.a")).unwrap(),
        b"123456789"
    );

    // Streaming ZIP64 local header with zeroed 32-bit sizes, local ZIP64 extra field,
    // 64-bit data descriptor, and non-saturated 32-bit Central Directory sizes.
    let mut streaming = Member::file("lib/streaming.a", b"123456789", 0xcbf4_3926);
    streaming.deflate = true;
    streaming.descriptor = true;
    streaming.local_zip64_zero_sizes = true;
    let fixture = ZipFixture::new();
    fixture.extract(&make_zip(&[streaming], false)).unwrap();
    assert_eq!(
        fs::read(fixture.output.join("lib/streaming.a")).unwrap(),
        b"123456789"
    );

    // Offset-only ZIP64 in Central Directory (32-bit sizes, no local ZIP64 extra):
    // both 64-bit and 32-bit descriptors, with and without the 4-byte signature, must work.
    for wide_descriptor in [true, false] {
        for descriptor_signature in [true, false] {
            let mut offset_only = Member::file("lib/offset_only.a", b"123456789", 0xcbf4_3926);
            offset_only.deflate = true;
            offset_only.descriptor = true;
            offset_only.central_zip64_offset_only = true;
            offset_only.descriptor_wide = Some(wide_descriptor);
            offset_only.descriptor_signature = descriptor_signature;
            let fixture = ZipFixture::new();
            fixture.extract(&make_zip(&[offset_only], false)).unwrap();
            assert_eq!(
                fs::read(fixture.output.join("lib/offset_only.a")).unwrap(),
                b"123456789",
                "wide={wide_descriptor}, sig={descriptor_signature}",
            );
        }
    }
}

#[test]
fn zip_comment_with_eocd_signature_and_creator_os_attributes() {
    let regular = Member::file("lib/ok.a", b"123456789", 0xcbf4_3926);
    let mut fake_eocd = Vec::new();
    fake_eocd.extend(0x0605_4b50_u32.to_le_bytes());
    fake_eocd.extend([0_u8; 16]);
    fake_eocd.extend(0_u16.to_le_bytes()); // Comment length 0 reaches EOF, but bounds fail.
    fake_eocd[12..16].copy_from_slice(&999_u32.to_le_bytes()); // Invalid CD size
    let archive = make_zip_with_comment(&[regular], false, &fake_eocd);
    let fixture = ZipFixture::new();
    fixture.extract(&archive).unwrap();
    assert_eq!(
        fs::read(fixture.output.join("lib/ok.a")).unwrap(),
        b"123456789"
    );

    // DOS directory (creator_os = 0, DOS directory bit 0x10, no trailing '/').
    let mut dos_dir = Member::file("dos_dir", b"", 0);
    dos_dir.creator_os = 0;
    dos_dir.external_attr = Some(0x10);
    // Unknown/other creator OS with arbitrary host bits should not be misclassified.
    let mut other_os = Member::file("dos_dir/file.bin", b"123456789", 0xcbf4_3926);
    other_os.creator_os = 6; // OS/2
    other_os.external_attr = Some((0o120777 << 16) | 0x0408);
    let fixture = ZipFixture::new();
    fixture
        .extract(&make_zip(&[dos_dir, other_os], false))
        .unwrap();
    assert!(fixture.output.join("dos_dir").is_dir());
    assert_eq!(
        fs::read(fixture.output.join("dos_dir/file.bin")).unwrap(),
        b"123456789"
    );

    // Windows reparse point (0x0400) and DOS volume label (0x08) must be rejected.
    for (creator_os, attr) in [(10, 0x0400), (0, 0x08)] {
        let mut special = Member::file("special", b"123456789", 0xcbf4_3926);
        special.creator_os = creator_os;
        special.external_attr = Some(attr);
        let error = ZipFixture::new()
            .extract(&make_zip(&[special], false))
            .unwrap_err();
        assert!(error.to_string().contains("not a regular file"), "{error}");
    }
}

#[test]
fn zip_zero_byte_files_duplicates_collisions_and_budgets() {
    let stored_empty = Member::file("empty_stored.txt", b"", 0);
    let mut deflated_empty = Member::file("empty_deflated.txt", b"", 0);
    deflated_empty.deflate = true;
    let fixture = ZipFixture::new();
    fixture
        .extract(&make_zip(&[stored_empty, deflated_empty], false))
        .unwrap();
    assert_eq!(
        fs::read(fixture.output.join("empty_stored.txt")).unwrap(),
        b""
    );
    assert_eq!(
        fs::read(fixture.output.join("empty_deflated.txt")).unwrap(),
        b""
    );

    // Duplicate regular file must fail instead of overwriting.
    let dup = Member::file("dup.txt", b"123456789", 0xcbf4_3926);
    assert!(
        ZipFixture::new()
            .extract(&make_zip(&[dup, dup], false))
            .is_err()
    );

    // File/directory collisions in both orders must fail.
    let file_as_dir = Member::file("node", b"123456789", 0xcbf4_3926);
    let nested = Member::file("node/child.txt", b"123456789", 0xcbf4_3926);
    assert!(
        ZipFixture::new()
            .extract(&make_zip(&[file_as_dir, nested], false))
            .is_err()
    );
    let mut dir_entry = Member::file("node/", b"", 0);
    dir_entry.mode = 0o040755;
    assert!(
        ZipFixture::new()
            .extract(&make_zip(&[dir_entry, file_as_dir], false))
            .is_err()
    );

    // Entry count limit (> 1024) must be rejected before extraction.
    let names: Vec<String> = (0..1025).map(|i| format!("f{i}.txt")).collect();
    let members: Vec<Member<'_>> = names
        .iter()
        .map(|name| Member::file(name, b"", 0))
        .collect();
    let error = ZipFixture::new()
        .extract(&make_zip(&members, false))
        .unwrap_err();
    assert!(error.to_string().contains("exceeding the limit"), "{error}");

    // Cumulative uncompressed byte limit (> 512 MiB) must be rejected before extraction.
    let mut bomb = Member::file("bomb.bin", b"", 0);
    bomb.deflate = true;
    bomb.declared_uncompressed = Some(512 * 1024 * 1024 + 1);
    let error = ZipFixture::new()
        .extract(&make_zip(&[bomb], false))
        .unwrap_err();
    assert!(error.to_string().contains("extraction limit"), "{error}");
}

#[test]
fn zip_rejects_crc_mismatch_and_local_header_disagreement() {
    let mut member = Member::file("payload", b"123456780", 0xcbf4_3926);
    for deflate in [false, true] {
        member.deflate = deflate;
        let archive = make_zip(&[member], false);
        let error = ZipFixture::new().extract(&archive).unwrap_err();
        assert!(error.to_string().contains("CRC-32 mismatch"), "{error}");
    }
    let mut archive = make_zip(&[member], false);
    archive[30] = b'X'; // Change just the local filename.
    let error = ZipFixture::new().extract(&archive).unwrap_err();
    assert!(error.to_string().contains("local filename"), "{error}");
}

#[test]
fn zip_rejects_unsafe_paths_and_non_regular_entries() {
    for name in [
        "../outside",
        "lib/../../outside",
        "/absolute",
        "C:/absolute",
        "C:relative",
        r"lib\..\outside",
        "lib/alternate:stream",
        "lib/CON.txt",
        "lib/trailing. ",
        "lib//name",
    ] {
        let fixture = ZipFixture::new();
        let member = Member::file(name, b"123456789", 0xcbf4_3926);
        let error = fixture.extract(&make_zip(&[member], false)).unwrap_err();
        assert!(
            error.to_string().contains("unsafe ZIP path"),
            "{name}: {error}"
        );
        assert_eq!(fixture.output.read_dir().unwrap().count(), 0);
    }
    for mode in [0o120777, 0o010644, 0o060644] {
        let mut special = Member::file("special", b"123456789", 0xcbf4_3926);
        special.mode = mode;
        let error = ZipFixture::new()
            .extract(&make_zip(&[special], false))
            .unwrap_err();
        assert!(error.to_string().contains("not a regular file"), "{error}");
    }
}

#[test]
#[ignore = "set SLANG_SLIM_TEST_NATIVE_ARCHIVE to a package-native or repackage-native ZIP"]
fn real_native_archive() {
    let path = std::env::var_os("SLANG_SLIM_TEST_NATIVE_ARCHIVE")
        .expect("set SLANG_SLIM_TEST_NATIVE_ARCHIVE");
    let fixture = ZipFixture::new();
    zip::extract(Path::new(&path), &fixture.output).unwrap();
    let manifest =
        NativeManifest::parse(&fs::read_to_string(fixture.output.join("manifest.json")).unwrap())
            .unwrap();
    assert_eq!(manifest.package, "slang-slim-native");
    assert_eq!(manifest.schema_version, 1);
    for item in manifest.files {
        let mut file = File::open(fixture.output.join(&item.path)).unwrap();
        assert_eq!(file.metadata().unwrap().len(), item.size, "{}", item.path);
        let mut hash = Sha256::new();
        let mut buffer = [0; 64 * 1024];
        loop {
            let count = file.read(&mut buffer).unwrap();
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        assert_eq!(sha256::hex(hash.finalize()), item.sha256, "{}", item.path);
    }
}

struct ZipFixture {
    root: PathBuf,
    output: PathBuf,
}

impl ZipFixture {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = loop {
            let counter = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("slang-slim-zip-{}-{counter}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create fixture directory {path:?}: {error}"),
            }
        };
        let output = root.join("output");
        fs::create_dir(&output).unwrap();
        Self { root, output }
    }

    fn extract(&self, contents: &[u8]) -> std::io::Result<()> {
        let path = self.root.join("fixture.zip");
        fs::write(&path, contents)?;
        zip::extract(&path, &self.output)
    }
}

impl Drop for ZipFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[derive(Clone, Copy)]
struct Member<'a> {
    name: &'a str,
    contents: &'a [u8],
    crc: u32,
    creator_os: u8,
    mode: u32,
    external_attr: Option<u32>,
    deflate: bool,
    descriptor: bool,
    descriptor_signature: bool,
    descriptor_wide: Option<bool>,
    local_zip64_zero_sizes: bool,
    central_zip64_offset_only: bool,
    declared_uncompressed: Option<u32>,
}

impl<'a> Member<'a> {
    fn file(name: &'a str, contents: &'a [u8], crc: u32) -> Self {
        Self {
            name,
            contents,
            crc,
            creator_os: 3,
            mode: 0o100644,
            external_attr: None,
            deflate: false,
            descriptor: false,
            descriptor_signature: true,
            descriptor_wide: None,
            local_zip64_zero_sizes: false,
            central_zip64_offset_only: false,
            declared_uncompressed: None,
        }
    }
}

// Small single-disk archives with known CRCs and selectable ZIP64 and streaming metadata.
fn make_zip(members: &[Member<'_>], zip64: bool) -> Vec<u8> {
    make_zip_with_comment(members, zip64, &[])
}

fn make_zip_with_comment(members: &[Member<'_>], zip64: bool, comment: &[u8]) -> Vec<u8> {
    fn word(bytes: &mut Vec<u8>, value: u16) {
        bytes.extend(value.to_le_bytes());
    }
    fn long(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend(value.to_le_bytes());
    }
    fn wide(bytes: &mut Vec<u8>, value: u64) {
        bytes.extend(value.to_le_bytes());
    }

    let version = if zip64 { 45 } else { 20 };
    let mut data = Vec::new();
    let mut central = Vec::new();
    for member in members {
        let offset = data.len() as u32;
        let flags = if member.descriptor { 8 } else { 0 };
        let method = if member.deflate { 8 } else { 0 };
        let compressed = if member.deflate {
            let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(member.contents).unwrap();
            encoder.finish().unwrap()
        } else {
            member.contents.to_vec()
        };
        let uncompressed_size = member
            .declared_uncompressed
            .unwrap_or(member.contents.len() as u32);
        let sizes = [compressed.len() as u32, uncompressed_size];
        let name_length = member.name.len() as u16;

        long(&mut data, 0x0403_4b50);
        for field in [version, flags, method, 0, 0] {
            word(&mut data, field);
        }
        long(&mut data, if member.descriptor { 0 } else { member.crc });
        for size in sizes {
            long(
                &mut data,
                if zip64 {
                    u32::MAX
                } else if member.descriptor {
                    0
                } else {
                    size
                },
            );
        }
        let local_zip64 = zip64 || member.local_zip64_zero_sizes;
        word(&mut data, name_length);
        word(&mut data, if local_zip64 { 20 } else { 0 });
        data.extend(member.name.as_bytes());
        if local_zip64 {
            word(&mut data, 1);
            word(&mut data, 16);
            if member.local_zip64_zero_sizes {
                wide(&mut data, 0);
                wide(&mut data, 0);
            } else {
                wide(&mut data, u64::from(sizes[1]));
                wide(&mut data, u64::from(sizes[0]));
            }
        }
        data.extend(compressed);
        if member.descriptor {
            if member.descriptor_signature {
                long(&mut data, 0x0807_4b50);
            }
            long(&mut data, member.crc);
            let wide_descriptor = member.descriptor_wide.unwrap_or(local_zip64);
            for size in sizes {
                if wide_descriptor {
                    wide(&mut data, u64::from(size));
                } else {
                    long(&mut data, size);
                }
            }
        }

        let central_extra_len = if zip64 {
            28
        } else if member.central_zip64_offset_only {
            12
        } else {
            0
        };
        long(&mut central, 0x0201_4b50);
        for field in [
            (u16::from(member.creator_os) << 8) | version,
            version,
            flags,
            method,
            0,
            0,
        ] {
            word(&mut central, field);
        }
        long(&mut central, member.crc);
        for size in sizes {
            long(&mut central, if zip64 { u32::MAX } else { size });
        }
        for field in [name_length, central_extra_len, 0, 0, 0] {
            word(&mut central, field);
        }
        long(
            &mut central,
            member.external_attr.unwrap_or(member.mode << 16),
        );
        long(
            &mut central,
            if zip64 || member.central_zip64_offset_only {
                u32::MAX
            } else {
                offset
            },
        );
        central.extend(member.name.as_bytes());
        if zip64 {
            word(&mut central, 1);
            word(&mut central, 24);
            wide(&mut central, u64::from(sizes[1]));
            wide(&mut central, u64::from(sizes[0]));
            wide(&mut central, u64::from(offset));
        } else if member.central_zip64_offset_only {
            word(&mut central, 1);
            word(&mut central, 8);
            wide(&mut central, u64::from(offset));
        }
    }

    let central_offset = data.len() as u32;
    let central_size = central.len() as u32;
    let count = members.len() as u16;
    data.extend(central);
    if zip64 {
        let offset = data.len() as u64;
        long(&mut data, 0x0606_4b50);
        wide(&mut data, 44);
        word(&mut data, version);
        word(&mut data, version);
        long(&mut data, 0);
        long(&mut data, 0);
        wide(&mut data, u64::from(count));
        wide(&mut data, u64::from(count));
        wide(&mut data, u64::from(central_size));
        wide(&mut data, u64::from(central_offset));
        long(&mut data, 0x0706_4b50);
        long(&mut data, 0);
        wide(&mut data, offset);
        long(&mut data, 1);
    }
    long(&mut data, 0x0605_4b50);
    word(&mut data, 0);
    word(&mut data, 0);
    for _ in 0..2 {
        word(&mut data, if zip64 { u16::MAX } else { count });
    }
    long(&mut data, if zip64 { u32::MAX } else { central_size });
    long(&mut data, if zip64 { u32::MAX } else { central_offset });
    word(&mut data, comment.len() as u16);
    data.extend(comment);
    data
}
