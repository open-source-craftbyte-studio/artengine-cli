pub fn entity_file(project_name: &str, entity_type: &str, entity_name: &str) -> String {
    let content = format!(
        "package com.{}.objects.{}

import com.artengine.types.GameScene
import com.artengine.types.entity.*

class {}(name: String, scene: GameScene) : GameObject(name, scene) {{
    override fun update() {{
        // TODO: implement
    }}
}}", project_name, entity_type, entity_name);
    
    content
}