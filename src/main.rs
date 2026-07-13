mod config;

use std::{
    io::{self, Write as _},
    path::PathBuf,
};

use anyhow::Result;
use mlua::Lua;
use pound::Parse;

use crate::config::load_or_create_config;

#[expect(
    clippy::doc_paragraphs_missing_punctuation,
    reason = "cli descriptions don't need punctuation"
)]
/// Highly configurable, Lua-powered shell prompt
#[derive(Parse)]
struct Args {
    /// Path to config file (.lua or precompiled .luac)
    #[pound(short, long)]
    config: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let lua = Lua::new();

    let chunk = load_or_create_config(&lua, &args)?;
    let prompt: String = chunk.eval()?;

    let mut stdout = io::stdout().lock();
    stdout.write_all(prompt.as_bytes())?;
    stdout.flush()?;

    Ok(())
}
