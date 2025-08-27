pub fn main_file(name: &str) -> String {
    let content = format!(
        "package com.{}

import com.artengine.game
import com.{}.scenes.MAIN_MENU_SCENE

fun main() {{
    game.window.setWindowTitle(\"{}\")
    game.window.toggleFpsCounter(true)
    game.window.setDimensions(500, 500)

    game.setTargetFPS(144)
    game.run(MAIN_MENU_SCENE)
}}", name, name, name);

    content
}
