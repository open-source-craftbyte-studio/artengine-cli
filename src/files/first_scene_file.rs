pub fn first_scene_file(name: &str) -> String {
    let content = format!(
        "package com.{}.scenes

import com.artengine.shared.CreateItemConfig
import com.artengine.types.scene.impl.Scene
import com.{}.artEngine
import com.{}.objects.ui.Button
import java.awt.Color

const val MAIN_MENU_SCENE = \"main_menu_scene\"
class MainMenu : Scene(MAIN_MENU_SCENE, artEngine) {{
    private val exit = entities.createItem<Button>(CreateItemConfig.Entity(\"exit\", Button::class, 0, 0, true))

    override fun onInit() {{
        setBackgroundColor(Color.BLACK)

        exit.setText(\"Exit\")
        exit.method = {{ artEngine.stop() }}
        exit.setAtCenterOfPoint(
            getMainCamera().getCenterPoint().first,
            getMainCamera().getCenterPoint().second
        )
    }}
}}", name, name, name);
    
    content
}