use crate::files::entity_file::entity_file;
use crate::utils::{check_for_pom, create_dir, create_file, get_strings};

pub fn create_entity(folder_name: &str, name: &str, entity_type: &str) {
    check_for_pom();
    println!("🔨 Adding element...");

    let (_var, class) = get_strings(name);
    create_dir(format!("src/main/resources/objects/{}/{}/sprites", entity_type, class));
    create_dir(format!("src/main/resources/objects/{}/{}/animations", entity_type, class));
    create_dir(format!("src/main/resources/objects/{}/{}/sounds", entity_type, class));
    create_dir(format!("src/main/kotlin/com/{}/objects/{}", folder_name, entity_type));
    create_file(
        format!("src/main/kotlin/com/{}/objects/{}/{}.kt", folder_name, entity_type, class),
        entity_file(folder_name, entity_type, &class),
    );
}