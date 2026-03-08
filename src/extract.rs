/// List contents of a MAR file
pub fn list_mar(path: &str) -> io::Result<()> {
    let mut file = File::open(path)?;
    let file_size = file.metadata()?.len();

    let mut header = [0u8; 12];
    file.read_exact(&mut header)?;
    if &header[0..4] != b"MARC" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid MAR file signature",
        ));
    }
    let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
    if version != 3 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Unsupported MAR version: {}", version),
        ));
    }
    let file_count = u32::from_le_bytes(header[8..12].try_into().unwrap());
    let min_size = 12 + (file_count as u64) * 68;
    if file_size < min_size {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "File too small for header and file entries",
        ));
    }
    println!("MAR file contains {} files:", file_count);

    for _ in 0..file_count {
        let mut entry = [0u8; 68];
        file.read_exact(&mut entry)?;
        let filename = String::from_utf8_lossy(&entry[0..56])
            .trim_end_matches('\0')
            .to_string();
        let size = u32::from_le_bytes(entry[56..60].try_into().unwrap());
        let crc32 = u32::from_le_bytes(entry[60..64].try_into().unwrap());
        let start = u32::from_le_bytes(entry[64..68].try_into().unwrap());
        println!(
            "- {} (size: {}, crc32: {:08x}, offset: {})",
            filename, size, crc32, start
        );
    }
    Ok(())
}
use crc32fast::Hasher;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug)]
struct MarEntry {
    filename: String,
    size: u64,
    crc32: u32,
    start: u64,
}

pub fn extract_mar(path: &str, output_dir: Option<&str>) -> io::Result<()> {
    let mut file = File::open(path)?;
    let file_size = file.metadata()?.len();

    let mut header = [0u8; 12];
    file.read_exact(&mut header)?;
    if &header[0..4] != b"MARC" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid MAR file signature",
        ));
    }
    let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
    if version != 3 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Unsupported MAR version: {}", version),
        ));
    }
    let file_count = u32::from_le_bytes(header[8..12].try_into().unwrap());
    let min_size = 12 + (file_count as u64) * 68;
    if file_size < min_size {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "File too small for header and file entries",
        ));
    }
    println!("File contains {} files", file_count);

    let mut entries = Vec::with_capacity(file_count as usize);
    for _ in 0..file_count {
        let mut entry = [0u8; 68];
        file.read_exact(&mut entry)?;
        let filename = String::from_utf8_lossy(&entry[0..56])
            .trim_end_matches('\0')
            .to_string();
        let size = u32::from_le_bytes(entry[56..60].try_into().unwrap()) as u64;
        let crc32 = u32::from_le_bytes(entry[60..64].try_into().unwrap());
        let start = u32::from_le_bytes(entry[64..68].try_into().unwrap()) as u64;
        entries.push(MarEntry {
            filename,
            size,
            crc32,
            start,
        });
    }

    let mut file = File::open(path)?;
    let out_base = output_dir.unwrap_or(".");
    for (i, entry) in entries.iter().enumerate() {
        if file_size < entry.start + entry.size {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!(
                    "Entry {}: file too small for '{}' (start {} + size {})",
                    i, entry.filename, entry.start, entry.size
                ),
            ));
        }
        file.seek(SeekFrom::Start(entry.start))?;
        let mut data = vec![0u8; entry.size as usize];
        file.read_exact(&mut data)?;
        let out_path = Path::new(out_base).join(&entry.filename);
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
        match fs::write(&out_path, &data) {
            Ok(_) => println!("Extracted '{}' ({} bytes)", out_path.display(), entry.size),
            Err(e) => eprintln!("Error writing '{}': {}", out_path.display(), e),
        }
        let mut hasher = Hasher::new();
        hasher.update(&data);
        let computed_crc = hasher.finalize();
        if computed_crc != entry.crc32 {
            eprintln!(
                "Warning: Entry {}: CRC32 mismatch for '{}' (expected {:08x}, got {:08x})",
                i, entry.filename, entry.crc32, computed_crc
            );
        }
    }
    Ok(())
}
