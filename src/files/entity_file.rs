pub fn entity_file(project_name: &str, entity_type: &str, entity_name: &str) -> String {
    let content = format!(
        "package com.{}.objects.{}

import com.artengine.Engine
import com.artengine.types.entity.impl.Entity
import com.artengine.types.scene.impl.Scene

class {}(name: String, engine: Engine, scene: Scene) : Entity(name, engine, scene) {{
    override fun update() {{
        // TODO: implement
    }}
}}", project_name, entity_type, entity_name);
    
    content
}