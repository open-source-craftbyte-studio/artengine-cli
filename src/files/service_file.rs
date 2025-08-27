pub fn service_file(project_name: &str, class: &str, var: &str) -> String {
    let content = format!(
        "package com.{}.services

val {} = {}()

class {} {{
   // TODO: implement
}}", project_name, var, class, class);
    
    content
}