use std::{
    io::{BufRead as _, BufReader, Read, Write},
    path::PathBuf,
};

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use xdg::BaseDirectories;

#[derive(Deserialize, Serialize)]
pub enum ToDaemon {
    Ready,
    QueryResult(QueryResult),
}

#[derive(Deserialize, Serialize)]
pub enum ToClient {
    Query(Query),
    Prompt(String),
}

#[derive(Deserialize, Serialize)]
pub enum Query {
    GetUser,
    GetEnv(String),
    GetCwd,
    IsReadOnly(PathBuf),
}

#[derive(Deserialize, Serialize)]
pub enum QueryResult {
    User(String),
    Env(Option<String>),
    Cwd(PathBuf),
    IsReadOnly(bool),
}

pub struct Channel<R: Read, W: Write> {
    reader: BufReader<R>,
    writer: W,
}

impl<R: Read, W: Write> Channel<R, W> {
    #[inline]
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            reader: BufReader::new(reader),
            writer,
        }
    }

    #[inline]
    pub fn send<T: Serialize>(&mut self, msg: &T) -> Result<()> {
        let buf = postcard::to_allocvec_cobs(msg)?;
        self.writer.write_all(&buf)?;
        self.writer.flush()?;

        Ok(())
    }

    #[inline]
    pub fn recv<T: DeserializeOwned>(&mut self) -> Result<T> {
        let mut buf = Vec::new();
        self.reader.read_until(0x00, &mut buf)?;

        postcard::from_bytes_cobs(&mut buf).context("failed to deserialize message")
    }
}

#[inline]
pub fn get_socket_path() -> Result<PathBuf> {
    let xdg = BaseDirectories::new();
    let runtime_dir = xdg.get_runtime_directory()?;

    Ok(runtime_dir.join("nunc.sock"))
}
