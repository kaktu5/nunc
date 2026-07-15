use std::sync::Arc;

use anyhow::Result;
use mlua::{Lua, Table};
use whoami::hostname;

use super::{Module, ResultExt as _, register_fns};
use crate::ipc::Ipc;

pub struct System;

impl Module for System {
    fn register(lua: &Lua, namespace: &Table, ipc: Arc<Ipc>) -> Result<()> {
        let ipc_user = ipc;

        register_fns!(lua, namespace, {
            "hostname" => |_, ()| hostname().lua_err("failed to get hostname"),
            "username" => move |_, ()| {
                ipc_user.get_user().lua_err("failed to get username")
            },
        });

        Ok(())
    }
}
