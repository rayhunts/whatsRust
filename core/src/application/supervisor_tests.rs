use std::sync::Mutex;
use std::time::Duration;

use super::*;
use crate::application::link::LogOutResult;
use crate::domain::connection::QrCode;
use crate::infrastructure::events::Change;

/// Stands in for WhatsApp. Hands each new connection's reporter to the test.
struct FakeLinker {
    connections: mpsc::UnboundedSender<Arc<Reporter>>,
    log_out: LogOutResult,
    closed: Arc<Mutex<u32>>,
}

struct FakeLink {
    log_out: LogOutResult,
    closed: Arc<Mutex<u32>>,
}

impl Linker for FakeLinker {
    type Link = FakeLink;

    async fn connect(&self, reporter: Arc<Reporter>) -> Result<FakeLink, String> {
        self.connections.send(reporter).unwrap();
        Ok(FakeLink {
            log_out: self.log_out,
            closed: self.closed.clone(),
        })
    }
}

impl Link for FakeLink {
    async fn stopped(&mut self) {
        std::future::pending().await
    }

    async fn log_out(self) -> LogOutResult {
        self.log_out
    }

    async fn close(self) -> bool {
        *self.closed.lock().unwrap() += 1;
        true
    }
}

struct Fixture {
    connections: mpsc::UnboundedReceiver<Arc<Reporter>>,
    commands: mpsc::Sender<Command>,
    states: watch::Receiver<ConnectionState>,
    closed: Arc<Mutex<u32>>,
    running: tokio::task::JoinHandle<()>,
    database: PathBuf,
    _dir: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::with_log_out(LogOutResult {
            confirmed: true,
            released: true,
        })
    }

    fn with_log_out(log_out: LogOutResult) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let database = dir.path().join("session.db");
        std::fs::write(&database, "keys").unwrap();
        let (connection_sender, connections) = mpsc::unbounded_channel();
        let (commands, command_receiver) = mpsc::channel(8);
        let (state_sender, states) = watch::channel(ConnectionState::Connecting);
        let closed = Arc::new(Mutex::new(0));
        let supervisor = Supervisor {
            linker: FakeLinker {
                connections: connection_sender,
                log_out,
                closed: closed.clone(),
            },
            database: database.clone(),
            states: state_sender,
            commands: command_receiver,
        };
        Self {
            connections,
            commands,
            states,
            closed,
            running: tokio::spawn(supervisor.run()),
            database,
            _dir: dir,
        }
    }

    async fn connection(&mut self) -> Arc<Reporter> {
        within_a_second(self.connections.recv()).await.unwrap()
    }

    async fn wait_for(&mut self, matches: impl FnMut(&ConnectionState) -> bool) -> ConnectionState {
        within_a_second(self.states.wait_for(matches))
            .await
            .unwrap()
            .clone()
    }

    fn session_exists(&self) -> bool {
        self.database.exists()
    }
}

async fn within_a_second<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(1), future)
        .await
        .expect("took too long")
}

fn scan(code: &str) -> ConnectionState {
    ConnectionState::ScanQr(QrCode::new(code.into()))
}

#[tokio::test]
async fn t02_a_new_code_replaces_the_old_one() {
    let mut test = Fixture::new();
    let connection = test.connection().await;
    connection.report(Change::State(scan("first")));
    test.wait_for(|state| *state == scan("first")).await;
    connection.report(Change::State(scan("second")));
    test.wait_for(|state| *state == scan("second")).await;
}

#[tokio::test]
async fn t02_after_every_code_expired_the_user_can_get_a_new_one() {
    let mut test = Fixture::new();
    let first = test.connection().await;
    first.report(Change::Ended(Ending::QrExpired));
    test.wait_for(|state| *state == ConnectionState::QrExpired)
        .await;

    test.commands.send(Command::Retry).await.unwrap();
    let second = test.connection().await;
    // A late event from the old connection must not show an old code.
    first.report(Change::State(scan("old")));
    second.report(Change::State(scan("new")));
    test.wait_for(|state| *state == scan("new")).await;
}

#[tokio::test]
async fn t04_unlinking_on_the_phone_deletes_the_session_and_offers_linking() {
    let mut test = Fixture::new();
    let connection = test.connection().await;
    connection.report(Change::State(ConnectionState::Connected));
    connection.report(Change::Ended(Ending::Unlinked));
    test.wait_for(|state| matches!(state, ConnectionState::LoggedOut { .. }))
        .await;
    assert!(!test.session_exists());

    test.commands.send(Command::Retry).await.unwrap();
    test.connection().await;
}

#[tokio::test]
async fn being_blocked_keeps_the_session() {
    let mut test = Fixture::new();
    let connection = test.connection().await;
    connection.report(Change::Ended(Ending::Blocked("reason".into())));
    test.wait_for(|state| matches!(state, ConnectionState::Blocked { .. }))
        .await;
    assert!(test.session_exists());
}

#[tokio::test]
async fn reconnecting_keeps_the_session_and_the_connection() {
    let mut test = Fixture::new();
    let connection = test.connection().await;
    connection.report(Change::State(ConnectionState::Connected));
    connection.report(Change::State(ConnectionState::Reconnecting));
    test.wait_for(|state| *state == ConnectionState::Reconnecting)
        .await;
    connection.report(Change::State(ConnectionState::Connected));
    test.wait_for(|state| *state == ConnectionState::Connected)
        .await;
    assert!(test.session_exists());
    assert_eq!(*test.closed.lock().unwrap(), 0);
}

#[tokio::test]
async fn logging_out_deletes_the_session() {
    let mut test = Fixture::new();
    test.connection().await;
    test.commands.send(Command::LogOut).await.unwrap();
    let state = test
        .wait_for(|state| matches!(state, ConnectionState::LoggedOut { .. }))
        .await;
    assert_eq!(
        state,
        ConnectionState::LoggedOut {
            notice: LOGGED_OUT.into()
        }
    );
    assert!(!test.session_exists());
}

#[tokio::test]
async fn logging_out_offline_tells_the_user_to_use_the_phone() {
    let mut test = Fixture::with_log_out(LogOutResult {
        confirmed: false,
        released: true,
    });
    test.connection().await;
    test.commands.send(Command::LogOut).await.unwrap();
    let state = test
        .wait_for(|state| matches!(state, ConnectionState::LoggedOut { .. }))
        .await;
    assert_eq!(
        state,
        ConnectionState::LoggedOut {
            notice: LOGGED_OUT_OFFLINE.into()
        }
    );
    assert!(!test.session_exists());
}

#[tokio::test]
async fn a_session_still_in_use_is_not_deleted() {
    let mut test = Fixture::with_log_out(LogOutResult {
        confirmed: true,
        released: false,
    });
    test.connection().await;
    test.commands.send(Command::LogOut).await.unwrap();
    test.wait_for(|state| matches!(state, ConnectionState::Blocked { .. }))
        .await;
    assert!(test.session_exists());
}

#[tokio::test]
async fn t03_quitting_closes_the_connection_and_keeps_the_session() {
    let mut test = Fixture::new();
    test.connection().await;
    test.commands.send(Command::Quit).await.unwrap();
    within_a_second(&mut test.running).await.unwrap();
    assert_eq!(*test.closed.lock().unwrap(), 1);
    assert!(test.session_exists());
}
