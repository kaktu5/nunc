mod ext;
mod system;

use anyhow::Result;
pub use ext::{ResultExt, TableExt};
use mlua::{Lua, Table};

use crate::modules::system::System;
pub use crate::register_fns;

pub trait Module {
    fn register(lua: &Lua, namespace: &Table) -> Result<()>;
}

pub fn register_all(lua: &Lua) -> Result<()> {
    let nunc = lua.create_table()?;

    System::register(lua, &nunc)?;

    lua.globals().set("nunc", nunc)?;

    Ok(())
}
