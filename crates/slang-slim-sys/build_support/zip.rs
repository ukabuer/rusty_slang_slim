use flate2::read::DeflateDecoder;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const EOCD: u32 = 0x0605_4b50;
const ZIP64_EOCD: u32 = 0x0606_4b50;
const ZIP64_LOCATOR: u32 = 0x0706_4b50;
const CENTRAL_FILE: u32 = 0x0201_4b50;
const LOCAL_FILE: u32 = 0x0403_4b50;
const DESCRIPTOR_SIGNATURE: u32 = 0x0807_4b50;
const DATA_DESCRIPTOR: u16 = 1 << 3;
const UTF8: u16 = 1 << 11;
const CENTRAL_HEADER_LEN: u64 = 46;
const LOCAL_HEADER_LEN: u64 = 30;
const MAX_ENTRIES: u64 = 1024;
const MAX_TOTAL_UNCOMPRESSED: u64 = 512 * 1024 * 1024;

type Archive = BufReader<File>;

pub fn extract(archive_path: &Path, destination: &Path) -> io::Result<()> {
    // The caller extracts into a new private directory and publishes it only after validation.
    if !fs::symlink_metadata(destination)?.is_dir() || destination.read_dir()?.next().is_some() {
        return Err(invalid("extraction destination must be an empty directory"));
    }
    let mut archive = BufReader::new(File::open(archive_path)?);
    let directory = Directory::read(&mut archive)?;
    if directory.count > MAX_ENTRIES {
        return Err(invalid(format!(
            "ZIP archive has {} entries, exceeding the limit of {MAX_ENTRIES}",
            directory.count
        )));
    }
    archive.seek(SeekFrom::Start(directory.offset))?;
    let mut total_uncompressed = 0_u64;
    for _ in 0..directory.count {
        let entry = Entry::read(&mut archive, directory.end)?;
        total_uncompressed = total_uncompressed
            .checked_add(entry.uncompressed)
            .filter(|&total| total <= MAX_TOTAL_UNCOMPRESSED)
            .ok_or_else(|| {
                invalid(format!(
                    "ZIP archive exceeds the {MAX_TOTAL_UNCOMPRESSED}-byte extraction limit"
                ))
            })?;
        let next = archive.stream_position()?;
        entry
            .extract(&mut archive, directory.offset, destination)
            .map_err(|error| {
                io::Error::new(error.kind(), format!("ZIP entry {:?}: {error}", entry.name))
            })?;
        archive.seek(SeekFrom::Start(next))?;
    }
    if archive.stream_position()? != directory.end {
        return Err(invalid(
            "central directory length does not match its entries",
        ));
    }
    Ok(())
}

struct Directory {
    offset: u64,
    end: u64,
    count: u64,
}

impl Directory {
    fn read(archive: &mut Archive) -> io::Result<Self> {
        const EOCD_LEN: usize = 22;
        let length = archive.seek(SeekFrom::End(0))?;
        let tail_length = length.min((EOCD_LEN + usize::from(u16::MAX)) as u64) as usize;
        let tail_start = length - tail_length as u64;
        archive.seek(SeekFrom::Start(tail_start))?;
        let mut tail = vec![0; tail_length];
        archive.read_exact(&mut tail)?;
        let mut last_error = None;
        for (index, end_record) in tail.windows(EOCD_LEN).enumerate().rev() {
            if le32(end_record, 0) != EOCD
                || index + EOCD_LEN + usize::from(le16(end_record, 20)) != tail_length
            {
                continue;
            }
            match Self::parse_candidate(archive, end_record, tail_start + index as u64) {
                Ok(directory) => return Ok(directory),
                Err(error) => last_error = Some(error),
            }
        }
        Err(last_error.unwrap_or_else(|| invalid("end of central directory not found")))
    }

    fn parse_candidate(
        archive: &mut Archive,
        end_record: &[u8],
        end_offset: u64,
    ) -> io::Result<Self> {
        const LOCATOR_LEN: u64 = 20;
        if le16(end_record, 4) != 0 || le16(end_record, 6) != 0 {
            return Err(invalid(
                "ZIP archives spanning multiple disks are unsupported",
            ));
        }
        let disk_count = le16(end_record, 8);
        let count = le16(end_record, 10);
        let size = le32(end_record, 12);
        let offset = le32(end_record, 16);

        let mut locator = [0; LOCATOR_LEN as usize];
        if let Some(locator_offset) = end_offset.checked_sub(LOCATOR_LEN) {
            archive.seek(SeekFrom::Start(locator_offset))?;
            archive.read_exact(&mut locator)?;
            if le32(&locator, 0) == ZIP64_LOCATOR {
                let (directory, size64) = Self::read_zip64(archive, &locator, locator_offset)?;
                if (disk_count != u16::MAX && u64::from(disk_count) != directory.count)
                    || (count != u16::MAX && u64::from(count) != directory.count)
                    || (size != u32::MAX && u64::from(size) != size64)
                    || (offset != u32::MAX && u64::from(offset) != directory.offset)
                {
                    return Err(invalid("ZIP64 directory does not match the end record"));
                }
                return Ok(directory);
            }
        }
        if disk_count != count || size == u32::MAX || offset == u32::MAX {
            return Err(invalid(
                "unsupported multi-disk ZIP or missing ZIP64 directory",
            ));
        }
        Self::checked(
            u64::from(offset),
            u64::from(size),
            u64::from(count),
            end_offset,
        )
    }

    fn read_zip64(
        archive: &mut Archive,
        locator: &[u8],
        locator_offset: u64,
    ) -> io::Result<(Self, u64)> {
        let offset = le64(locator, 8);
        if le32(locator, 4) != 0 || le32(locator, 16) != 1 {
            return Err(invalid(
                "ZIP64 archives spanning multiple disks are unsupported",
            ));
        }
        check_range(offset, 56, locator_offset)?;
        archive.seek(SeekFrom::Start(offset))?;
        let record = read_array::<56>(archive)?;
        let record_size = le64(&record, 4);
        if le32(&record, 0) != ZIP64_EOCD
            || record_size < 44
            || record_size != locator_offset - offset - 12
        {
            return Err(invalid("invalid ZIP64 end record"));
        }
        let count = le64(&record, 32);
        if le32(&record, 16) != 0 || le32(&record, 20) != 0 || le64(&record, 24) != count {
            return Err(invalid(
                "ZIP64 archives spanning multiple disks are unsupported",
            ));
        }
        let size = le64(&record, 40);
        Ok((Self::checked(le64(&record, 48), size, count, offset)?, size))
    }

    fn checked(offset: u64, size: u64, count: u64, end: u64) -> io::Result<Self> {
        if end.checked_sub(offset) != Some(size) || count > size / CENTRAL_HEADER_LEN {
            return Err(invalid("invalid central directory bounds or entry count"));
        }
        Ok(Self { offset, end, count })
    }
}

struct Entry {
    name: String,
    directory: bool,
    method: u16,
    flags: u16,
    crc: u32,
    compressed: u64,
    uncompressed: u64,
    zip64_sizes: bool,
    central_zip64: bool,
    offset: u64,
}

#[derive(Clone, Copy)]
enum DescriptorWidth {
    Narrow,
    Wide,
    Either,
}

impl Entry {
    fn read(archive: &mut Archive, end: u64) -> io::Result<Self> {
        check_range(archive.stream_position()?, CENTRAL_HEADER_LEN, end)?;
        let header = read_array::<{ CENTRAL_HEADER_LEN as usize }>(archive)?;
        if le32(&header, 0) != CENTRAL_FILE {
            return Err(invalid("invalid central directory entry signature"));
        }
        let flags = le16(&header, 8);
        let method = le16(&header, 10);
        let allowed_flags = DATA_DESCRIPTOR | UTF8 | if method == 8 { 0x0006 } else { 0 };
        if flags & !allowed_flags != 0 || !matches!(method, 0 | 8) {
            return Err(invalid("unsupported ZIP compression method or flags"));
        }
        let name_length = le16(&header, 28);
        let extra_length = le16(&header, 30);
        let comment_length = le16(&header, 32);
        check_range(
            archive.stream_position()?,
            u64::from(name_length) + u64::from(extra_length) + u64::from(comment_length),
            end,
        )?;
        let name = String::from_utf8(read_bytes(archive, name_length)?)
            .map_err(|_| invalid("ZIP filename is not valid UTF-8"))?;
        let extra = read_bytes(archive, extra_length)?;
        archive.seek_relative(i64::from(comment_length))?;

        let creator_os = header[5];
        let attributes = le32(&header, 38);
        let directory = match creator_os {
            3 | 19 => {
                let file_type = (attributes >> 16) & 0o170000;
                if !matches!(file_type, 0 | 0o040000 | 0o100000) {
                    return Err(invalid(format!(
                        "ZIP entry {name:?} is not a regular file or directory"
                    )));
                }
                name.ends_with('/') || file_type == 0o040000
            }
            0 | 10 | 14 => {
                // DOS/Windows attributes: reject volume labels (0x08) and reparse points (0x0400).
                if attributes & 0x0408 != 0 {
                    return Err(invalid(format!(
                        "ZIP entry {name:?} is not a regular file or directory"
                    )));
                }
                name.ends_with('/') || attributes & 0x10 != 0
            }
            _ => name.ends_with('/'),
        };
        let size = le32(&header, 24);
        let compressed_size = le32(&header, 20);
        let mut zip64 = zip64_extra(&extra)?;
        let central_zip64 = !zip64.is_empty();
        let uncompressed = expand(&mut zip64, size)?;
        let compressed = expand(&mut zip64, compressed_size)?;
        let offset = expand(&mut zip64, le32(&header, 42))?;
        let disk = match le16(&header, 34) {
            u16::MAX => le32(&read_array::<4>(&mut zip64)?, 0),
            disk => u32::from(disk),
        };
        if disk != 0 {
            return Err(invalid(
                "ZIP archives spanning multiple disks are unsupported",
            ));
        }
        if (method == 0 && compressed != uncompressed) || (directory && uncompressed != 0) {
            return Err(invalid(format!("invalid sizes for ZIP entry {name:?}")));
        }
        Ok(Self {
            name,
            directory,
            method,
            flags,
            crc: le32(&header, 16),
            compressed,
            uncompressed,
            zip64_sizes: size == u32::MAX || compressed_size == u32::MAX,
            central_zip64,
            offset,
        })
    }

    fn extract(&self, archive: &mut Archive, data_end: u64, destination: &Path) -> io::Result<()> {
        let path = destination.join(safe_path(&self.name)?);
        self.seek_to_data(archive, data_end)?;
        if self.directory {
            self.copy_data(archive, &mut io::sink())?;
            fs::create_dir_all(path)?;
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            self.copy_data(archive, &mut File::create_new(path)?)?;
        }
        Ok(())
    }

    fn seek_to_data(&self, archive: &mut Archive, data_end: u64) -> io::Result<()> {
        check_range(self.offset, LOCAL_HEADER_LEN, data_end)?;
        archive.seek(SeekFrom::Start(self.offset))?;
        let header = read_array::<{ LOCAL_HEADER_LEN as usize }>(archive)?;
        if le32(&header, 0) != LOCAL_FILE
            || le16(&header, 6) != self.flags
            || le16(&header, 8) != self.method
        {
            return Err(invalid("local header does not match the central directory"));
        }
        let name_length = le16(&header, 26);
        let extra_length = le16(&header, 28);
        let variable_length = u64::from(name_length) + u64::from(extra_length);
        check_range(self.offset + LOCAL_HEADER_LEN, variable_length, data_end)?;
        let data_offset = self.offset + LOCAL_HEADER_LEN + variable_length;
        check_range(data_offset, self.compressed, data_end)?;
        if read_bytes(archive, name_length)? != self.name.as_bytes() {
            return Err(invalid(
                "local filename does not match the central directory",
            ));
        }
        let extra = read_bytes(archive, extra_length)?;
        let crc = le32(&header, 14);
        let size = le32(&header, 22);
        let compressed_size = le32(&header, 18);
        let mut zip64 = zip64_extra(&extra)?;
        let has_local_zip64 = !zip64.is_empty();
        let uncompressed = expand(&mut zip64, size)?;
        let compressed = expand(&mut zip64, compressed_size)?;
        let descriptor = self.flags & DATA_DESCRIPTOR != 0;
        let matches = |local, central| local == central || (descriptor && local == 0);
        if !matches(u64::from(crc), u64::from(self.crc))
            || !matches(uncompressed, self.uncompressed)
            || !matches(compressed, self.compressed)
        {
            return Err(invalid(
                "local CRC or sizes do not match the central directory",
            ));
        }
        if descriptor {
            let width = if self.zip64_sizes || has_local_zip64 {
                DescriptorWidth::Wide
            } else if self.central_zip64 {
                DescriptorWidth::Either
            } else {
                DescriptorWidth::Narrow
            };
            self.check_descriptor(archive, data_offset + self.compressed, data_end, width)?;
            archive.seek(SeekFrom::Start(data_offset))?;
        }
        Ok(())
    }

    fn check_descriptor(
        &self,
        archive: &mut Archive,
        offset: u64,
        end: u64,
        width: DescriptorWidth,
    ) -> io::Result<()> {
        let min_length = match width {
            DescriptorWidth::Wide => 20,
            DescriptorWidth::Narrow | DescriptorWidth::Either => 12,
        };
        check_range(offset, min_length, end)?;
        archive.seek(SeekFrom::Start(offset))?;
        let mut bytes = [0; 24];
        let available = (end - offset).min(bytes.len() as u64) as usize;
        archive.read_exact(&mut bytes[..available])?;
        let data = &bytes[..available];
        let matches = |wide: bool| {
            let length = if wide { 20 } else { 12 };
            let fields_match = |slice: &[u8]| {
                let (compressed, uncompressed) = if wide {
                    (le64(slice, 4), le64(slice, 12))
                } else {
                    (u64::from(le32(slice, 4)), u64::from(le32(slice, 8)))
                };
                le32(slice, 0) == self.crc
                    && compressed == self.compressed
                    && uncompressed == self.uncompressed
            };
            (data.len() >= length && fields_match(data))
                || (data.len() >= length + 4
                    && le32(data, 0) == DESCRIPTOR_SIGNATURE
                    && fields_match(&data[4..]))
        };
        let ok = match width {
            DescriptorWidth::Narrow => matches(false),
            DescriptorWidth::Wide => matches(true),
            DescriptorWidth::Either => matches(true) || matches(false),
        };
        if ok {
            return Ok(());
        }
        Err(invalid(
            "data descriptor does not match the central directory",
        ))
    }

    fn copy_data(&self, archive: &mut Archive, output: &mut impl Write) -> io::Result<()> {
        let mut input = archive.take(self.compressed);
        if self.method == 8 {
            let mut decoder = DeflateDecoder::new(input);
            self.copy_checked(&mut decoder, output)?;
            if decoder.total_in() != self.compressed {
                return Err(invalid("compressed size mismatch"));
            }
        } else {
            self.copy_checked(&mut input, output)?;
        }
        Ok(())
    }

    fn copy_checked(&self, input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
        let mut buffer = [0; 64 * 1024];
        let mut remaining = self.uncompressed;
        let mut crc = !0;
        loop {
            let count = input.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            remaining = remaining
                .checked_sub(count as u64)
                .ok_or_else(|| invalid("uncompressed size mismatch"))?;
            update_crc(&mut crc, &buffer[..count]);
            output.write_all(&buffer[..count])?;
        }
        if remaining != 0 {
            return Err(invalid("uncompressed size mismatch"));
        }
        if !crc != self.crc {
            return Err(invalid("CRC-32 mismatch"));
        }
        Ok(())
    }
}

fn safe_path(name: &str) -> io::Result<PathBuf> {
    let mut path = PathBuf::new();
    for component in name.strip_suffix('/').unwrap_or(name).split('/') {
        // Reject Windows prefixes, ADS, device aliases and path separators on every host.
        let stem = component
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                matches!(
                    stem.strip_prefix(prefix),
                    Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
                )
            });
        if component.is_empty()
            || component.ends_with(['.', ' '])
            || component.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
            || component.chars().any(char::is_control)
            || device
        {
            return Err(invalid("unsafe ZIP path"));
        }
        path.push(component);
    }
    Ok(path)
}

fn zip64_extra(mut extra: &[u8]) -> io::Result<&[u8]> {
    let mut zip64 = None;
    while !extra.is_empty() {
        let header = read_array::<4>(&mut extra)?;
        let (value, rest) = extra
            .split_at_checked(usize::from(le16(&header, 2)))
            .ok_or_else(|| invalid("truncated ZIP extra field"))?;
        if le16(&header, 0) == 1 && zip64.replace(value).is_some() {
            return Err(invalid("duplicate ZIP64 extra field"));
        }
        extra = rest;
    }
    Ok(zip64.unwrap_or_default())
}

// ZIP64 stores only the fields whose 32-bit values are saturated, in ZIP header order.
fn expand(zip64: &mut &[u8], value: u32) -> io::Result<u64> {
    if value == u32::MAX {
        return Ok(le64(&read_array::<8>(zip64)?, 0));
    }
    Ok(u64::from(value))
}

fn check_range(start: u64, length: u64, end: u64) -> io::Result<()> {
    if start > end || length > end - start {
        return Err(invalid("ZIP record extends past its enclosing data"));
    }
    Ok(())
}

fn read_bytes(input: &mut impl Read, length: u16) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; usize::from(length)];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn read_array<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn le16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn le32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn le64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn update_crc(crc: &mut u32, bytes: &[u8]) {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < table.len() {
            let mut crc = i as u32;
            let mut bit = 0;
            while bit < 8 {
                crc = (crc >> 1) ^ (0xedb8_8320 & 0_u32.wrapping_sub(crc & 1));
                bit += 1;
            }
            table[i] = crc;
            i += 1;
        }
        table
    };
    for &byte in bytes {
        *crc = (*crc >> 8) ^ TABLE[usize::from(*crc as u8 ^ byte)];
    }
}
