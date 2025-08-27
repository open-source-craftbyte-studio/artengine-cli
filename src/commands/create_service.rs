use std::fs;
use crate::files::service_file::service_file;
use crate::utils::{check_for_pom, get_strings};

pub fn create_service(folder_name: &str, name: &str) {
    check_for_pom();
    println!("🔨 Adding service...");
    let (var, class) = get_strings(name);

    let folder_path = format!("src/main/kotlin/com/{}/services", folder_name);
    fs::create_dir_all(&folder_path).expect("❌ Failed to create folder.");

    let file_path = format!("{}/{}.kt", folder_path, class);
    let content = service_file(folder_name, &class, &var);
    fs::write(&file_path, content).expect("❌ Failed to write file.");
}