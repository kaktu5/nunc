use std::sync::Arc;

use anyhow::Result;
use mlua::{Error as LuaError, Lua, Table};
use nunc_core::Query;
use whoami::hostname;

use super::{Module, ResultExt as _, register_fns};
use crate::ipc::Ipc;

pub struct System;

impl Module for System {
    fn register(lua: &Lua, namespace: &Table, ipc: Arc<Ipc>) -> Result<()> {
        let ipc_user = ipc.clone();

        register_fns!(lua, namespace, {
            "hostname" => |_, ()| hostname().lua_err("failed to get hostname"),
            "username" => move |_, ()| {
                ipc_user.get_user().lua_err("failed to get username")
            },
        });

        Ok(())
    }
}
