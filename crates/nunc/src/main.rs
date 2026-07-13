use std::os::unix::net::UnixStream;

use anyhow::{Result, anyhow};
use faccess::PathExt;
use nunc_core::{Channel, Query, QueryResult, ToClient, ToDaemon, get_socket_path};

fn main() -> Result<()> {
    let stream = UnixStream::connect(get_socket_path()?)?;
    let reader = stream.try_clone()?;
    let mut channel = Channel::new(reader, stream);

    channel.send(&ToDaemon::Ready)?;

    loop {
        let msg: ToClient = channel.recv()?;
        match msg {
            ToClient::Query(query) => {
                let result = handle_query(query)?;
                channel.send(&ToDaemon::QueryResult(result))?;
            },
            ToClient::Prompt(prompt) => {
                print!("{}", prompt);
                break;
            },
        }
    }
    Ok(())
}

fn handle_query(query: Query) -> Result<QueryResult> {
    match query {
        Query::GetUser => Ok(QueryResult::User(whoami::username()?)),
        Query::GetCwd => Ok(QueryResult::Cwd(std::env::current_dir()?)),
        Query::IsReadOnly(path) => Ok(QueryResult::IsReadOnly(!path.writable())),
        _ => Err(anyhow!("unhandled query variant")),
    }
}
