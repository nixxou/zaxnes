//! LIBRETRO-PORTABLE L9: a `.zip` or `.7z` the frontend hands over as it is (the core declares
//! `block_extract`), read as the application reads one (`zax-app/src/emulation/rom_file.rs`):
//! its game, and beside it the floppy images and tapes of a machine. Everything is read into
//! memory: a NES archive is small, and each file is bounded.

use std::io::{Cursor, Read};

/// The largest file read out of an archive, as the application.
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

/// The first bytes of a zip and of a 7z.
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const SEVEN_ZIP_MAGIC: &[u8] = &[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C];

/// Whether `bytes` are an archive the core opens.
#[must_use]
pub fn is_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(ZIP_MAGIC) || bytes.starts_with(SEVEN_ZIP_MAGIC)
}

/// The files of the archive `bytes` (not its folders), in its order, each with its name in the
/// archive and its bytes.
///
/// # Errors
/// The archive is damaged, or a file is too large.
pub fn read_all(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    if bytes.starts_with(ZIP_MAGIC) {
        read_zip(bytes)
    } else if bytes.starts_with(SEVEN_ZIP_MAGIC) {
        read_seven_zip(bytes)
    } else {
        Err("not a zip or 7z archive".to_owned())
    }
}

fn read_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let damaged = |_| "the zip archive is damaged".to_owned();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(damaged)?;
    let mut files = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(damaged)?;
        if entry.is_dir() {
            continue;
        }
        if entry.size() > MAX_ENTRY_BYTES {
            return Err(format!("{} is too large", entry.name()));
        }
        let name = entry.name().to_owned();
        let mut data = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));
        entry
            .take(MAX_ENTRY_BYTES)
            .read_to_end(&mut data)
            .map_err(|error| error.to_string())?;
        files.push((name, data));
    }
    Ok(files)
}

fn read_seven_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut reader =
        sevenz_rust2::ArchiveReader::new(Cursor::new(bytes), sevenz_rust2::Password::empty())
            .map_err(|_| "the 7z archive is damaged".to_owned())?;
    reader.set_thread_count(1);
    let mut files = Vec::new();
    reader
        .for_each_entries(|entry, data| {
            if entry.is_directory || !entry.has_stream {
                return Ok(true);
            }
            if entry.size > MAX_ENTRY_BYTES {
                return Err(std::io::Error::other("entry too large").into());
            }
            let mut bytes = Vec::with_capacity(usize::try_from(entry.size).unwrap_or(0));
            data.read_to_end(&mut bytes)?;
            files.push((entry.name.clone(), bytes));
            Ok(true)
        })
        .map_err(|_| "the 7z archive is damaged".to_owned())?;
    Ok(files)
}

/// The name of a file of an archive without its folders.
#[must_use]
pub fn base_name(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // test code
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn a_zip_gives_its_files_in_order() {
        let mut bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut bytes));
            let options = zip::write::SimpleFileOptions::default();
            writer.add_directory("disks/", options).unwrap();
            writer.start_file("disks/01.ima", options).unwrap();
            writer.write_all(b"disk").unwrap();
            writer.start_file("SB-2000.nes", options).unwrap();
            writer.write_all(b"NES\x1a").unwrap();
            writer.finish().unwrap();
        }
        assert!(is_archive(&bytes));
        let files = read_all(&bytes).unwrap();
        let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(vec!["disks/01.ima", "SB-2000.nes"], names);
        assert_eq!(b"disk".as_slice(), files[0].1.as_slice());
        assert_eq!("01.ima", base_name(&files[0].0));
        assert!(read_all(b"NES\x1a").is_err());
    }
}
