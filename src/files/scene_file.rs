pub fn scene_file(project_name: &str, class: &str, var: &str) -> String {
    let content = format!(
        "package com.{}.scenes

import com.artengine.types.GameScene
import java.awt.Color

const val {}_SCENE = \"{}_scene\"
class {} : GameScene({}_SCENE) {{
    override fun onInit() {{
        backgroundColor = Color.BLACK
    }}

    override fun update() {{
        // TODO: implement
    }}
}}", project_name, var.to_uppercase(), var, class, var.to_uppercase());

    content
}