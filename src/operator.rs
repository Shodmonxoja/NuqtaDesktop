use std::fs::File;
use std::io::prelude::*;
use std::path::{PathBuf};
use std::process::Command;

use super::models::desktop_file::DesktopFile;

pub fn export_to_desktop_file(file_data: DesktopFile, destination: PathBuf) {
  let path = destination.as_path().join(format!("{}.desktop", file_data.name));
  let display = path.display();
  let mut file = match File::create(&path) {
      Err(why) => panic!("couldn't create {}: {}", display, why),
      Ok(file) => file
  };
  let output_text: &str = &file_data.to_string();
  match file.write_all(output_text.as_bytes()) {
    Err(why) => panic!("failed: {}: {}", display, why),
    Ok(_) => println!("success: {}", display)
  }
}

pub fn give_execute_permission(exec_path: String) {
    let output = Command::new("chmod")
        .args(["+x"])
        .arg(exec_path)
        .output()
        .expect("Failed to add permission to execute");

    if !output.status.success() {
        eprintln!(
            "chmod failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
