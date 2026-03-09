use crc32fast::Hasher;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Recursively collect all files in the current directory
fn collect_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_files(&path)?);
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(files)
}

#[derive(Debug)]
struct MarEntry {
    filename: String,
    size: u32,
    crc32: u32,
    start: u32,
}

/// Insert files from the specified directory into a MAR file
pub fn insert_mar(output_filename: &str, source_dir: Option<&str>) -> io::Result<()> {
    let dir = source_dir.unwrap_or(".");
    let files = collect_files(Path::new(dir))?;
    let file_count = files.len() as u32;
    let header_size = 12 + (file_count as usize) * 68;
    let mut entries = Vec::with_capacity(file_count as usize);
    let mut file_data = Vec::with_capacity(file_count as usize);
    let mut start = header_size as u32;

    for file_path in &files {
        let rel_path = file_path.strip_prefix(dir).unwrap_or(file_path);
        let mut filename = rel_path.to_string_lossy().to_string();
        // Replace backslashes with forward slashes for compatibility
        filename = filename.replace("\\", "/");
        let mut data = Vec::new();
        File::open(file_path)?.read_to_end(&mut data)?;
        let size = data.len() as u32;
        let mut hasher = Hasher::new();
        hasher.update(&data);
        let crc32 = hasher.finalize();
        entries.push(MarEntry {
            filename,
            size,
            crc32,
            start,
        });
        file_data.push(data);
        start += size;
    }

    let mut out = File::create(output_filename)?;

    // Write MARC signature
    out.write_all(b"MARC")?;
    // Write version (3)
    out.write_all(&3u32.to_le_bytes())?;
    // Write file count
    out.write_all(&file_count.to_le_bytes())?;

    // Write file headers
    for entry in &entries {
        let mut name_bytes = [0u8; 56];
        let name = entry.filename.as_bytes();
        let len = name.len().min(56);
        name_bytes[..len].copy_from_slice(&name[..len]);
        out.write_all(&name_bytes)?;
        out.write_all(&entry.size.to_le_bytes())?;
        out.write_all(&entry.crc32.to_le_bytes())?;
        out.write_all(&entry.start.to_le_bytes())?;
    }

    // Write file data
    for data in &file_data {
        out.write_all(data)?;
    }

    println!(
        "Created MAR file '{}' with {} files.",
        output_filename, file_count
    );
    Ok(())
}
