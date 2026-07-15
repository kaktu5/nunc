mod directory;
mod ext;
mod style;
mod system;

use std::sync::Arc;

use anyhow::Result;
pub use ext::ResultExt;
use mlua::{Lua, Table};

pub use crate::register_fns;
use crate::{
    ipc::Ipc,
    modules::{directory::Directory, style::Style, system::System},
};

pub trait Module {
    fn register(lua: &Lua, namespace: &Table, ipc: Arc<Ipc>) -> Result<()>;
}

pub fn register_all(lua: &Lua, ipc: Arc<Ipc>) -> Result<()> {
    let nunc = lua.create_table()?;

    Directory::register(lua, &nunc, Arc::clone(&ipc))?;
    Style::register(lua, &nunc, Arc::clone(&ipc))?;
    System::register(lua, &nunc, ipc)?;

    lua.globals().set("nunc", nunc)?;

    Ok(())
}
