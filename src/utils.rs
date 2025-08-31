use std::{env, fs};
use std::path::Path;
use std::fs::Permissions;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

pub fn get_strings(variable: &str) -> (String, String) {
    let mut chars = variable.chars();
    let camel_case = match chars.next() {
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };

    let mut chars = variable.chars();
    let pascal_case = match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };

    (camel_case, pascal_case)
}

pub fn check_for_pom() {
    let current_dir = env::current_dir().expect("❌ Failed to get current directory.");
    let pom_lower = current_dir.join("pom.xml");
    let pom_upper = current_dir.join("Pom.xml");

    if !pom_lower.exists() && !pom_upper.exists() {
        panic!("❌ Error: This command must be run from a Maven project root (pom.xml not found).");
    }
}

pub fn get_current_dir_name() -> String {
    let current_dir = env::current_dir().expect("Failed to get current directory");
    let project_name = current_dir
        .file_name()
        .expect("Failed to get folder name.")
        .to_string_lossy()
        .to_string();

    project_name
}

pub fn is_valid_identifier(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    name.chars().all(|c| c.is_ascii_alphanumeric())
}

pub fn create_dir(path: String) {
    let dir = Path::new(&path);
    fs::create_dir_all(dir).expect("❌ Failed to create target directory.");
}

pub fn create_file(file_path: String, content: String) {
    fs::write(file_path, content).expect("❌ Failed to write file.");
}

pub fn set_executable(path: &str) {
    #[cfg(unix)]
    {
        if let Err(e) = fs::set_permissions(path, Permissions::from_mode(0o755)) {
            eprintln!("⚠️ Could not set executable permissions on {}: {}", path, e);
        }
    }
}