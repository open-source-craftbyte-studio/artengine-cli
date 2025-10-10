pub fn main_file(name: &str) -> String {
    let content = format!(
        "package com.{}

import com.artengine.Engine
import com.{}.scenes.MAIN_MENU_SCENE

val artEngine = Engine()

fun main() {{
    artEngine.window.setWindowTitle(\"{}\")
    artEngine.window.toggleFpsCounter(true)

    artEngine.setTargetFPS(144)
    artEngine.run(MAIN_MENU_SCENE)
}}", name, name, name);

    content
}
