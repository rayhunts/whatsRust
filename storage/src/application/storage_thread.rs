//! SQLite calls block, so they all happen on one background thread.
//!
//! The UI holds a `StorageClient`. Each call sends a request through a bounded
//! channel and waits for the answer without blocking the UI thread. The thread
//! stops by itself when the last client is dropped.

use std::path::PathBuf;

use async_channel::{Receiver, Sender};
use rusqlite::Connection;

use super::fake_data;
use crate::domain::chat::ChatSummary;
use crate::domain::page::{Page, PageRequest};
use crate::error::StorageError;
use crate::infrastructure::{chat_queries, connection, message_queries};

/// When this many requests are waiting, further callers wait for a free place.
const MAX_WAITING_REQUESTS: usize = 32;

type Reply<T> = Sender<Result<T, StorageError>>;

enum Request {
    ListChats {
        account_id: String,
        reply: Reply<Vec<ChatSummary>>,
    },
    LoadPage {
        chat_id: i64,
        page: PageRequest,
        limit: usize,
        reply: Reply<Page>,
    },
}

pub struct StorageOptions {
    pub database: PathBuf,
    /// Fill an empty database with fake chats.
    pub with_fake_data: bool,
}

#[derive(Clone)]
pub struct StorageClient {
    requests: Sender<Request>,
}

impl StorageClient {
    /// Starts the storage thread and returns once the database is ready.
    pub async fn start(options: StorageOptions) -> Result<Self, StorageError> {
        let (requests, waiting) = async_channel::bounded(MAX_WAITING_REQUESTS);
        let (ready, started) = async_channel::bounded(1);
        std::thread::Builder::new()
            .name("storage".into())
            .spawn(move || run(options, &ready, &waiting))
            .map_err(StorageError::ThreadStart)?;
        started.recv().await.map_err(|_| StorageError::Stopped)??;
        Ok(Self { requests })
    }

    pub async fn list_chats(&self, account_id: &str) -> Result<Vec<ChatSummary>, StorageError> {
        let account_id = account_id.to_owned();
        self.ask(|reply| Request::ListChats { account_id, reply })
            .await
    }

    pub async fn load_page(
        &self,
        chat_id: i64,
        page: PageRequest,
        limit: usize,
    ) -> Result<Page, StorageError> {
        self.ask(|reply| Request::LoadPage {
            chat_id,
            page,
            limit,
            reply,
        })
        .await
    }

    async fn ask<T>(&self, build: impl FnOnce(Reply<T>) -> Request) -> Result<T, StorageError> {
        let (reply, answer) = async_channel::bounded(1);
        self.requests
            .send(build(reply))
            .await
            .map_err(|_| StorageError::Stopped)?;
        answer.recv().await.map_err(|_| StorageError::Stopped)?
    }
}

fn run(options: StorageOptions, ready: &Reply<()>, waiting: &Receiver<Request>) {
    let connection = match prepare(&options) {
        Ok(connection) => connection,
        Err(error) => {
            send(ready, Err(error));
            return;
        }
    };
    send(ready, Ok(()));
    while let Ok(request) = waiting.recv_blocking() {
        answer(&connection, request);
    }
}

fn prepare(options: &StorageOptions) -> Result<Connection, StorageError> {
    let mut connection = connection::open(&options.database)?;
    if options.with_fake_data {
        fake_data::fill_if_empty(&mut connection)?;
    }
    Ok(connection)
}

fn answer(connection: &Connection, request: Request) {
    match request {
        Request::ListChats { account_id, reply } => {
            send(&reply, chat_queries::list_chats(connection, &account_id));
        }
        Request::LoadPage {
            chat_id,
            page,
            limit,
            reply,
        } => {
            // The user may have opened another chat while this one waited.
            if !reply.is_closed() {
                send(
                    &reply,
                    message_queries::load_page(connection, chat_id, page, limit),
                );
            }
        }
    }
}

/// Each reply channel carries one answer, so it always has room. Sending only
/// fails when the caller stopped waiting, and then nobody needs the answer.
fn send<T>(reply: &Reply<T>, answer: Result<T, StorageError>) {
    let _ = reply.try_send(answer);
}
