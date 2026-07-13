use std::fs;

use anyhow::Result;
use mlua::{Lua, chunk::Chunk};
use xdg::BaseDirectories;

use crate::Args;

const BUILTIN_CONFIG: &str = r##"local c = nunc.colors
local cwd = nunc.cwd()

local ro = nunc.is_readonly(cwd) and "[RO]" or ""

local level = tonumber(os.getenv("NIX_SHELL_LEVEL") or "0") or 0
local nix_shell = ""
if level > 0 then
    nix_shell = " 󱄅 shell" .. (level > 1 and "[" .. level .. "]" or "")
end

return string.format(
    "%s@%s %s%s%s\n> ",
    nunc.username():underline():fg("#676767"),
    nunc.hostname():italic():fg(c.green),
    cwd:bg(c.cyan):bold():fg(c.black),
    ro:fg(c.red),
    nix_shell:fg(c.blue)
)
"##;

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

    Ok(lua.load(code).set_name(config_path.display().to_string()))
}
