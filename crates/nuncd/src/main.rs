mod config;
mod ipc;
mod modules;
mod utils;

use std::{fs, os::unix::net::UnixListener, path::PathBuf, sync::Arc};

use anyhow::Result;
use mlua::Lua;
use nunc_core::get_socket_path;
use pound::Parse;

use crate::{config::load_or_create_config, ipc::Ipc, modules::register_all};

/// Highly configurable, Lua-powered shell prompt
#[derive(Parse)]
struct Args {
    /// Path to config file (.lua or precompiled .luac)
    #[pound(short, long)]
    config: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let socket_path = get_socket_path()?;
    if socket_path.exists() {
        fs::remove_file(&socket_path)?;
    }
    let listener = UnixListener::bind(socket_path)?;

    let lua = Lua::new();

    for stream in listener.incoming() {
        let stream = stream?;
        let ipc = Arc::new(Ipc::new(stream)?);
        ipc.wait_for_ready()?;

        register_all(&lua, ipc.clone())?;

        let chunk = load_or_create_config(&lua, &args)?;
        let prompt: String = chunk.eval()?;

        ipc.send_prompt(prompt)?;
    }

    Ok(())
}
