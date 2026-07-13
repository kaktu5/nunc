mod directory;
mod ext;
mod style;
mod system;

use anyhow::Result;
pub use ext::{ResultExt, TableExt};
use mlua::{Lua, Table};

use crate::modules::{directory::Directory, style::Style, system::System};
pub use crate::register_fns;

pub trait Module {
    fn register(lua: &Lua, namespace: &Table) -> Result<()>;
}

pub fn register_all(lua: &Lua) -> Result<()> {
    let nunc = lua.create_table()?;

    Directory::register(lua, &nunc)?;
    Style::register(lua, &nunc)?;
    System::register(lua, &nunc)?;

    lua.globals().set("nunc", nunc)?;

    Ok(())
}
