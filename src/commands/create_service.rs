use crate::files::service_file::service_file;
use crate::utils::{check_for_pom, create_dir, create_file, get_strings};

pub fn create_service(folder_name: &str, name: &str) {
    check_for_pom();
    println!("🔨 Adding element...");

    let (var, class) = get_strings(name);
    create_dir(format!("src/main/kotlin/com/{}/services", folder_name));
    create_file(
        format!("src/main/kotlin/com/{}/services/{}.kt", folder_name, class),
        service_file(folder_name, &class, &var),
    );
}