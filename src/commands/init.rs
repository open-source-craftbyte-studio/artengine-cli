use std::fs;
use std::path::Path;
use crate::files::button_file::button_file;
use crate::files::first_scene_file::first_scene_file;
use crate::files::main_file::main_file;
use crate::files::pom_file::pom_file;
use crate::utils::get_strings;

pub fn init_repository(name: &str) {
    let (name, _) = get_strings(name);

    let base_path = format!("{}/src/main/kotlin/com/{}", name, name);

    let path = format!("{}/scenes", base_path);
    let dir = Path::new(&path);
    fs::create_dir_all(dir).expect("❌ Failed to create target directory.");

    let path = format!("{}/objects/entities", base_path);
    let dir = Path::new(&path);
    fs::create_dir_all(dir).expect("❌ Failed to create target directory.");

    let path = format!("{}/objects/ui", base_path);
    let dir = Path::new(&path);
    fs::create_dir_all(dir).expect("❌ Failed to create target directory.");

    let path = format!("{}/src/main/resources", name);
    let dir = Path::new(&path);
    fs::create_dir_all(dir).expect("❌ Failed to create target directory.");

    let file_path = format!("{}/Main.kt", base_path);
    let content = main_file(&name);
    fs::write(&file_path, content).expect("❌ Failed to write file.");

    let file_path = format!("{}/pom.xml", name);
    let content = pom_file(&name);
    fs::write(&file_path, content).expect("❌ Failed to write file.");

    let file_path = format!("{}/scenes/MainMenu.kt", base_path);
    let content = first_scene_file(&name);
    fs::write(&file_path, content).expect("❌ Failed to write file.");

    let file_path = format!("{}/objects/ui/Button.kt", base_path);
    let content = button_file(&name);
    fs::write(&file_path, content).expect("❌ Failed to write file.");
}