use std::fs;
use crate::files::entity_file::entity_file;
use crate::utils::{check_for_pom, get_strings};

pub fn create_entity(folder_name: &str, name: &str, entity_type: &str) {
    check_for_pom();
    println!("🔨 Adding element...");
    let (_var, class) = get_strings(name);

    let folder_path = format!("src/main/kotlin/com/{}/objects/{}", folder_name, entity_type);
    fs::create_dir_all(&folder_path).expect("❌ Failed to create folder.");

    let file_path = format!("{}/{}.kt", folder_path, class);
    let content = entity_file(folder_name, entity_type, &class);
    fs::write(&file_path, content).expect("❌ Failed to write file.");
}