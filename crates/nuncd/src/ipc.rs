use std::{os::unix::net::UnixStream, path::PathBuf, sync::Mutex};

use anyhow::{Result, anyhow};
use nunc_core::{Channel, Query, QueryResult, ToClient, ToDaemon};

pub struct Ipc {
    channel: Mutex<Channel<UnixStream, UnixStream>>,
}

impl Ipc {
    pub fn new(stream: UnixStream) -> Result<Self> {
        let reader = stream.try_clone()?;
        let channel = Channel::new(reader, stream);

        Ok(Self {
            channel: Mutex::new(channel),
        })
    }

    pub fn wait_for_ready(&self) -> Result<()> {
        let mut ch = self.channel.lock().map_err(|_| anyhow!("Mutex poisoned"))?;
        let msg: ToDaemon = ch.recv()?;

        match msg {
            ToDaemon::Ready => Ok(()),
            _ => Err(anyhow!("handshake failed: expected Ready")),
        }
    }

    pub fn send_prompt(&self, prompt: String) -> Result<()> {
        let mut ch = self.channel.lock().map_err(|_| anyhow!("Mutex poisoned"))?;

        ch.send(&ToClient::Prompt(prompt))
    }

    fn send_query(&self, query: Query) -> Result<()> {
        let mut ch = self.channel.lock().map_err(|_| anyhow!("Mutex poisoned"))?;

        ch.send(&ToClient::Query(query))
    }

    fn recv_query_result(&self) -> Result<QueryResult> {
        let mut ch = self.channel.lock().map_err(|_| anyhow!("Mutex poisoned"))?;
        let msg: ToDaemon = ch.recv()?;

        match msg {
            ToDaemon::QueryResult(qr) => Ok(qr),
            _ => Err(anyhow!("IPC protocol error: expected QueryResult")),
        }
    }

    pub fn get_user(&self) -> Result<String> {
        self.send_query(Query::GetUser)?;
        match self.recv_query_result()? {
            QueryResult::User(u) => Ok(u),
            _ => Err(anyhow!("IPC protocol error: expected User")),
        }
    }

    pub fn get_cwd(&self) -> Result<PathBuf> {
        self.send_query(Query::GetCwd)?;
        match self.recv_query_result()? {
            QueryResult::Cwd(p) => Ok(p),
            _ => Err(anyhow!("IPC protocol error: expected Cwd")),
        }
    }

    pub fn is_readonly(&self, path: PathBuf) -> Result<bool> {
        self.send_query(Query::IsReadOnly(path))?;
        match self.recv_query_result()? {
            QueryResult::IsReadOnly(ro) => Ok(ro),
            _ => Err(anyhow!("IPC protocol error: expected IsReadOnly")),
        }
    }
}
