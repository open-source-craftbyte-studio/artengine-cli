pub fn button_file(name: &str) -> String {
    let content = format!(
        "package com.{}.objects.ui

import com.artengine.Engine
import com.artengine.types.entity.*
import com.artengine.types.entity.impl.Entity
import com.artengine.types.input.KEY
import com.artengine.types.misc.HorizontalAlignment
import com.artengine.types.misc.TextOverflowStyle
import com.artengine.types.misc.VerticalAlignment
import com.artengine.types.scene.impl.Scene
import com.{}.artEngine
import java.awt.BasicStroke
import java.awt.Color
import java.awt.Cursor

class Button(name: String, engine: Engine, scene: Scene) : Entity(name, engine, scene) {{
    var method: () -> Unit = {{}}

    init {{
        setType(EntityType.TEXT)
        enable()
    }}

    fun setText(message: String) {{
        getText().set(
            message,
            100,
            100,
            Color.WHITE,
            BasicStroke(2f),
            artEngine.utils.loadFont(\"/fonts/PS2P.ttf\", 0, 14),
            TextOverflowStyle.RESIZE,
            HorizontalAlignment.CENTER,
            VerticalAlignment.MIDDLE,
            1
        )
    }}

    override fun onMouseOver() {{
        artEngine.utils.setNewCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR))
        if (artEngine.inputManager.onMousePress(KEY._MOUSE_BUTTON_1)) {{
            method()
        }}
    }}

    override fun onMouseLeave() {{
        artEngine.utils.setNewCursor(Cursor.getDefaultCursor())
    }}
}}", name, name);
    
    content
}