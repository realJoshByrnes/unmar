# unmar

A command-line tool for extracting, creating, and listing MAR (Microsoft Archive Resource) files.

## Features
- Extract MAR files to a directory
- Create MAR files from a directory
- List contents of MAR files

## Usage

### Extract
Extract a MAR file to a directory (default: current directory):

```
unmar -e <archive.mar> [output_dir]
```

### Insert
Create a MAR file from a directory (default: current directory):

```
unmar -i <archive.mar> [source_dir]
```

### List
List the contents of a MAR file:

```
unmar -l <archive.mar>
```

## Examples

Extract to a directory:
```
unmar -e market.mar ./output
```

Create a MAR from a directory:
```
unmar -i archive.mar ./input_files
```

List contents:
```
unmar -l archive.mar
```

## Building

Requires Rust 1.70+.

```
cargo build
```

## Testing

```
cargo test
```

## License

Licensed under the Apache License, Version 2.0. See LICENSE for details.

---

For technical details, see the MAR file specification in `SPEC.md`.
