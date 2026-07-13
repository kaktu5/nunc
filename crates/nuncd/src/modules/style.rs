use std::sync::Arc;

use anyhow::Result;
use mlua::{Lua, Table, Value};

use super::{Module, register_fns};
use crate::{
    ipc::Ipc,
    utils::ansi::{COLOR_NAMES, color_to_bg_code, color_to_fg_code, wrap},
};

pub struct Style;

impl Module for Style {
    fn register(lua: &Lua, namespace: &Table, _: Arc<Ipc>) -> Result<()> {
        let colors = lua.create_table()?;
        for (i, color) in COLOR_NAMES.iter().enumerate() {
            colors.set(*color, i)?;
        }
        namespace.set("colors", colors)?;

        let string_table: Table = lua.globals().get("string")?;
        register_fns!(lua, string_table, {
            "bg" => |_, (text, value): (String, Value)| {
                let code = color_to_bg_code(&value)?;
                Ok(wrap(&code, &text))
            },
            "fg" => |_, (text, value): (String, Value)| {
                let code = color_to_fg_code(&value)?;
                Ok(wrap(&code, &text))
            },
            "bold" => |_, text: String| Ok(wrap("1", &text)),
            "italic" => |_, text: String| Ok(wrap("3", &text)),
            "underline" => |_, text: String| Ok(wrap("4", &text)),
        });

        Ok(())
    }
}
