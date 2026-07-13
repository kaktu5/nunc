use anyhow::Result;
use mlua::{Lua, Table};

use super::{Module, TableExt as _, register_fns};

fn wrap(code: &str, text: &str) -> String {
    let reopened = text.replace("\x1b[0m", &format!("\x1b[0m\x1b[{code}m"));
    format!("\x1b[{code}m{reopened}\x1b[0m")
}

pub struct Style;

impl Module for Style {
    fn register(lua: &Lua, _: &Table) -> Result<()> {
        let string_table: Table = lua.globals().get("string")?;
        register_fns!(lua, string_table, {
            "red" => |_, text: String| Ok(wrap("31", &text)),
            "green" => |_, text: String| Ok(wrap("32", &text)),
            "blue" => |_, text: String| Ok(wrap("34", &text)),
        });

        Ok(())
    }
}
