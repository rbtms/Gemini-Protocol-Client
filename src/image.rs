use std::fs::File;
use std::io::Write;
use std::process::{Command, Stdio};

const IMAGE_PATH:    &str = "/tmp/gemini_image.png";
const IMAGE_OPEN_COMMAND: &str = "gwenview";

/// Writes raw image bytes to a temporary file and returns the file path.
///
/// Parameters:
/// - data: A slice of bytes representing the image data to write.
///
/// Returns:
/// - A string representing the path to the written file.
fn write_image_on_tmp(data: &[u8]) -> String {
    let path = IMAGE_PATH;

    // Write the image bytes to file
    let mut file = File::create(path).unwrap();
    file.write_all(data).unwrap();

    path.to_string()
}

// Opens the image in the given path with the defined command.
// The viewer is launched in detached mode with no output to the terminal.
fn open_image(path: String) {
    let _child = Command::new(IMAGE_OPEN_COMMAND)
        .arg(&path)
        // Detach from terminal by redirecting stdio to null
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Writes image data to a temporary file and opens it using a viewer.
///
/// Parameters:
/// - data: A slice of bytes representing the image data.
///
/// Returns:
/// - A string path to the written image file.
pub fn show_image(data: &[u8]) {
    let path = write_image_on_tmp(data);
    open_image(path);
}
