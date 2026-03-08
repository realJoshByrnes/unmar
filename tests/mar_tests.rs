#[test]
fn test_list_mar() {
    let temp = tempfile::tempdir().unwrap();
    let test_dir = temp.path().join("input");
    let mar_file = temp.path().join("archive.mar");

    // Setup: create test files
    std::fs::create_dir_all(&test_dir).unwrap();
    let file1_path = test_dir.join("file1.txt");
    let file2_path = test_dir.join("file2.txt");
    let mut file1 = std::fs::File::create(&file1_path).unwrap();
    let mut file2 = std::fs::File::create(&file2_path).unwrap();
    file1.write_all(b"Hello World!").unwrap();
    file2.write_all(b"Rust Testing").unwrap();

    // Insert MAR (from input dir)
    unmar::insert::insert_mar(mar_file.to_str().unwrap(), Some(test_dir.to_str().unwrap())).unwrap();

    // List MAR
    unmar::extract::list_mar(mar_file.to_str().unwrap()).unwrap();
}
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use unmar::extract;
use unmar::insert;

#[test]
fn test_insert_and_extract_roundtrip() {
    let temp = tempfile::tempdir().unwrap();
    let test_dir = temp.path().join("input");
    let extract_dir = temp.path().join("output");
    let mar_file = temp.path().join("archive.mar");

    // Setup: create test files
    fs::create_dir_all(&test_dir).unwrap();
    let file1_path = test_dir.join("file1.txt");
    let file2_path = test_dir.join("file2.txt");
    let mut file1 = File::create(&file1_path).unwrap();
    let mut file2 = File::create(&file2_path).unwrap();
    file1.write_all(b"Hello World!").unwrap();
    file2.write_all(b"Rust Testing").unwrap();

        // Insert MAR (from input dir)
        insert::insert_mar(mar_file.to_str().unwrap(), Some(test_dir.to_str().unwrap())).unwrap();

    // Extract MAR (to output dir)
    extract::extract_mar(mar_file.to_str().unwrap(), Some(extract_dir.to_str().unwrap())).unwrap();

    // Verify contents
    let extracted_file1 = fs::read(extract_dir.join("file1.txt")).unwrap();
    let extracted_file2 = fs::read(extract_dir.join("file2.txt")).unwrap();
    assert_eq!(extracted_file1, b"Hello World!");
    assert_eq!(extracted_file2, b"Rust Testing");
    // tempdir cleanup happens automatically
}
