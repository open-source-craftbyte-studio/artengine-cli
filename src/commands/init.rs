use crate::files::button_file::button_file;
use crate::files::first_scene_file::first_scene_file;
use crate::files::main_file::main_file;
use crate::files::pom_file::pom_file;
use crate::utils::{create_dir, create_file, get_strings};

pub fn init_repository(name: &str) {
    println!("🔨 Creating a repository...");

    let (name, _) = get_strings(name);
    let base_path = format!("{}/src/main/kotlin/com/{}", name, name);

    create_dir(format!("{}/scenes", base_path));
    create_file(format!("{}/scenes/MainMenu.kt", base_path), first_scene_file(&name));
    create_dir(format!("{}/src/main/resources/scenes/MainMenu/sprites", name));
    create_dir(format!("{}/src/main/resources/scenes/MainMenu/animations", name));
    create_dir(format!("{}/src/main/resources/scenes/MainMenu/sounds", name));

    create_dir(format!("{}/services", base_path));
    create_dir(format!("{}/objects/entities", base_path));
    create_dir(format!("{}/src/main/resources/objects/entities", name));

    create_dir(format!("{}/src/main/resources/objects/ui/Button/sprites", name));
    create_dir(format!("{}/src/main/resources/objects/ui/Button/animations", name));
    create_dir(format!("{}/src/main/resources/objects/ui/Button/sounds", name));
    create_dir(format!("{}/objects/ui", base_path));
    create_file(format!("{}/objects/ui/Button.kt", base_path), button_file(&name));

    create_file(format!("{}/Main.kt", base_path), main_file(&name));
    create_file(format!("{}/pom.xml", name), pom_file(&name));
}