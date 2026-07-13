use anyhow::Result;
use mlua::{Lua, Table};
use whoami::{hostname, username};

use super::{Module, ResultExt as _, TableExt as _, register_fns};

pub struct System;

impl Module for System {
    fn register(lua: &Lua, namespace: &Table) -> Result<()> {
        register_fns!(lua, namespace, {
            "hostname" => |_, ()| hostname().lua_err("failed to get hostname"),
            "username" => |_, ()| username().lua_err("failed to get username"),
        });

        Ok(())
    }
}
