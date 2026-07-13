use std::fs;

use anyhow::Result;
use mlua::{Lua, chunk::Chunk};
use xdg::BaseDirectories;

use crate::Args;

const BUILTIN_CONFIG: &str = r#"return "nunc > "
"#;

pub fn load_or_create_config<'lua>(lua: &'lua Lua, args: &Args) -> Result<Chunk<'lua>> {
    let config_path = if let &Some(ref path) = &args.config {
        path
    } else {
        &BaseDirectories::with_prefix("nunc").place_config_file("init.lua")?
    };

    if !config_path.exists() {
        fs::write(config_path, BUILTIN_CONFIG)?;
    }

    let code = fs::read(config_path)?;

    Ok(lua.load(code))
}
