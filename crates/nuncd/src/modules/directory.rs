use std::{path::PathBuf, sync::Arc};

use anyhow::Result;
use mlua::{Error as LuaError, Lua, Table};

use super::{Module, ResultExt as _, register_fns};
use crate::ipc::Ipc;

pub struct Directory;

impl Module for Directory {
    fn register(lua: &Lua, namespace: &Table, ipc: Arc<Ipc>) -> Result<()> {
        let ipc_cwd = ipc.clone();
        let ipc_ro = ipc.clone();

        register_fns!(lua, namespace, {
            "cwd" => move |_, ()| {
                ipc_cwd.get_cwd()
                    .map(|p| p.to_string_lossy().into_owned())
                    .lua_err("failed to get cwd")
            },
            "is_readonly" => move |_, path: Option<String>| {
                let p = path.map(PathBuf::from).unwrap_or_default();
                ipc_ro.is_readonly(p).lua_err("failed to check read-only status")
            },
        });

        Ok(())
    }
}
