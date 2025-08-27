pub fn first_scene_file(name: &str) -> String {
    let content = format!(
        "package com.{}.scenes

import com.artengine.game
import com.artengine.types.GameScene
import com.{}.objects.ui.Button
import java.awt.Color

const val MAIN_MENU_SCENE = \"main_menu_scene\"
class MainMenu : GameScene(MAIN_MENU_SCENE) {{
    private val exit = createObject(\"exit\", Button::class)

    override fun onInit() {{
        backgroundColor = Color.BLACK

        exit.setText(\"Exit\")
        exit.method = {{ game.stop() }}
        exit.setAtCenterOfPoint(mainCamera.getCenterPoint().first, mainCamera.getCenterPoint().second)
    }}
}}", name, name);
    
    content
}