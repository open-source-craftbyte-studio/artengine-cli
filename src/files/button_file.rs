pub fn button_file(name: &str) -> String {
    let content = format!(
        "package com.{}.objects.ui

import com.artengine.types.GameScene
import com.artengine.types.entity.*
import com.artengine.managers.inputManager
import com.artengine.managers.KEY
import com.artengine.utils
import java.awt.BasicStroke
import java.awt.Color
import java.awt.Cursor

class Button(name: String, scene: GameScene) : GameObject(name, scene) {{
    var method: () -> Unit = {{}}

    init {{
        type = GameObjectType.TEXT
        enable()
    }}

    fun setText(message: String) {{
        text.set(
            message,
            100,
            100,
            Color.WHITE,
            BasicStroke(2f),
            utils.loadFont(\"/fonts/PS2P.ttf\", 0, 14),
            TextOverflowStyle.RESIZE,
            HorizontalAlignment.CENTER,
            VerticalAlignment.MIDDLE,
            1
        )
    }}

    override fun onMouseOver() {{
        utils.setNewCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR))
        if (inputManager.onMousePress(KEY._MOUSE_BUTTON_1)) {{
            method()
        }}
    }}

    override fun onMouseLeave() {{
        utils.setNewCursor(Cursor.getDefaultCursor())
    }}
}}", name);
    
    content
}