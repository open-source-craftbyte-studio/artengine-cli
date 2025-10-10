pub fn scene_file(project_name: &str, class: &str, var: &str) -> String {
    let content = format!(
        "package com.{}.scenes

import com.artengine.types.scene.impl.Scene
import com.{}.artEngine
import java.awt.Color

const val {}_SCENE = \"{}_scene\"
class {} : Scene({}_SCENE, artEngine) {{
    override fun onInit() {{
        setBackgroundColor(Color.BLACK)
    }}

    override fun update() {{
        // TODO: implement
    }}
}}", project_name, project_name, var.to_uppercase(), var, class, var.to_uppercase());

    content
}