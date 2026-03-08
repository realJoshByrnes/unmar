# MAR File Format Specification

## Overview

The MAR (Microsoft Archive Resource) file format is a simple, efficient archive structure used for bundling multiple files with integrity checks. This specification documents the binary layout and operational requirements for MAR files.

## File Structure

A MAR file consists of:
1. **Header**
2. **File Entry Table**
3. **File Data Section**

### 1. Header
- **Signature**: 4 bytes, ASCII "MARC"
- **Version**: 4 bytes, little-endian u32 (currently 3)
- **File Count**: 4 bytes, little-endian u32

### 2. File Entry Table
Each file entry is 68 bytes:
- **Filename**: 56 bytes, UTF-8, null-padded
- **Size**: 4 bytes, little-endian u32 (file size in bytes)
- **CRC32**: 4 bytes, little-endian u32 (integrity check)
- **Start Offset**: 4 bytes, little-endian u32 (absolute offset from file start)

### 3. File Data Section
- Concatenated file contents, in the order listed in the entry table.
- Each file's data begins at its specified start offset.

## Operational Requirements

- **Extraction**: Validate header, version, and file count. For each entry, ensure the file is large enough, extract the file, and verify CRC32.
- **Insertion**: When creating a MAR, calculate CRC32 for each file, and set start offsets to begin after all headers.
- **Integrity**: Extraction must fail gracefully if any header or file entry is invalid or if CRC32 does not match.

## Example Layout

```
Offset  Size    Description
0      4       Signature ("MARC")
4      4       Version (3)
8      4       File Count (N)
12     68*N    File Entry Table
12+68*N        File Data Section
```

## Limitations
- Maximum filename length: 56 bytes (longer names are truncated)
- Maximum file count: 2^32-1
- No compression or encryption

## Version History
- v3: Initial public specification

---

For implementation details, see the project README.
