use std::env;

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