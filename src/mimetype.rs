use std::fs::File;
use std::io::Write;

/// Writes raw image bytes to a temporary file and returns the file path.
///
/// Parameters:
/// - data: A slice of bytes representing the image data to write.
///
/// Returns:
/// - A string representing the path to the written file.
fn write_file_to_tmp(data: &[u8], resource_name: &str) -> String {
    let path = format!("/tmp/{resource_name}");

    let mut file = File::create(&path).unwrap();
    file.write_all(data).unwrap();

    path.to_string()
}

/// Writes image data to a temporary file and opens it using a viewer.
///
/// Parameters:
/// - data: A slice of bytes representing the image data.
///
/// Returns:
/// - A string path to the written image file.
pub fn download_and_open_file(data: &[u8], resource_name: &str) -> String {
    let path = write_file_to_tmp(data, resource_name);
    open::that(&path).unwrap();
    path
}
