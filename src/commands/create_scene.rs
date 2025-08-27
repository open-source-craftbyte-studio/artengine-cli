use crate::files::scene_file::scene_file;
use crate::utils::{check_for_pom, create_dir, create_file, get_strings};

pub fn create_scene(folder_name: &str, name: &str) {
    check_for_pom();
    println!("🔨 Adding element...");
    
    let (var, class) = get_strings(name);
    create_dir(format!("src/main/resources/scenes/{}/sprites", name));
    create_dir(format!("src/main/resources/scenes/{}/animations", name));
    create_dir(format!("src/main/resources/scenes/{}/sounds", name));
    create_dir(format!("src/main/kotlin/com/{}/scenes", folder_name));
    create_file(
        format!("src/main/kotlin/com/{}/scenes/{}.kt", folder_name, class),
        scene_file(folder_name, &class, &var),
    );
}