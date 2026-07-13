use std::{env, path::PathBuf};

use anyhow::Result;
use faccess::PathExt as _;
use mlua::{Lua, Table};

use super::{Module, ResultExt as _, TableExt as _, register_fns};

fn cwd() -> Result<String> {
    Ok(env::current_dir()?.to_string_lossy().into_owned())
}

fn is_readonly(path: Option<String>) -> Result<bool> {
    let dir: PathBuf = match path {
        Some(p) => p.into(),
        None => env::current_dir()?,
    };

    Ok(!dir.writable())
}

pub struct Directory;

impl Module for Directory {
    fn register(lua: &Lua, namespace: &Table) -> Result<()> {
        register_fns!(lua, namespace, {
            "cwd" => |_, ()| cwd().lua_err("failed to get current directory"),
            "is_readonly" => |_, path: Option<String>| {
                is_readonly(path).lua_err("failed to check if current directory is read-only")
            },
        });

        Ok(())
    }
}
