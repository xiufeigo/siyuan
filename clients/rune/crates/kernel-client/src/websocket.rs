use crate::{KernelClient, KernelError, Transaction, TransactionPushContext};
use serde::Deserialize;
use serde_json::Value;
use std::fmt;
use std::io::ErrorKind;
use std::sync::Condvar;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tungstenite::{Message, WebSocket, client::IntoClientRequest, handshake::client::Response};

#[derive(Debug, Clone)]
pub struct WebSocketConfig {
    pub app_id: String,
    pub session_id: String,
}

impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            app_id: "siyuan-rune".into(),
            session_id: "main".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReconnectConfig {
    pub initial_delay: Duration,
    pub max_delay: Duration,
    pub ping_interval: Duration,
}

impl Default for ReconnectConfig {
    fn default() -> Self {
        Self {
            initial_delay: Duration::from_millis(250),
            max_delay: Duration::from_secs(10),
            ping_interval: Duration::from_secs(15),
        }
    }
}

/// 内核推送事件；未知命令保留原始负载，避免客户端升级被服务器新增通知阻断。
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Connected,
    Disconnected {
        reason: String,
        retry_attempt: u32,
        retry_delay: Duration,
    },
    Transactions {
        transactions: Vec<Transaction>,
        context: TransactionPushContext,
    },
    NotebookMounted {
        notebook: crate::Notebook,
        existed: bool,
    },
    NotebookClosed {
        data: Value,
    },
    DocumentCreated {
        box_id: String,
        path: String,
        list_doc_tree: bool,
    },
    Authentication {
        logged_in: bool,
    },
    Notification {
        code: i64,
        msg: String,
        data: Value,
    },
    Unknown {
        cmd: String,
        data: Value,
    },
    Invalid {
        raw: String,
        error: String,
    },
}

/// 后台 WebSocket 事件流。断开后按指数退避重连，Drop 时停止任务-owned 线程。
pub struct WebSocketClient {
    events: mpsc::Receiver<Event>,
    stop: Arc<StopFlag>,
    thread: Option<JoinHandle<()>>,
}

impl fmt::Debug for WebSocketClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebSocketClient").finish_non_exhaustive()
    }
}

impl WebSocketClient {
    pub fn connect(
        client: &KernelClient,
        websocket: WebSocketConfig,
        reconnect: ReconnectConfig,
    ) -> Result<Self, KernelError> {
        let (event_tx, event_rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let stop = Arc::new(StopFlag::default());
        let thread_stop = Arc::clone(&stop);
        let url = client.websocket_url(&websocket)?;
        let ws_jwt = client
            .ws_jwt
            .clone()
            .filter(|token| !token.trim().is_empty());
        let cookie = client
            .session_cookie()
            .filter(|cookie| !cookie.trim().is_empty());
        if ws_jwt.is_none() && cookie.is_none() {
            return Err(KernelError::Protocol {
                message:
                    "WebSocket requires a login session cookie or ws_jwt; API tokens are HTTP-only"
                        .into(),
            });
        }
        let thread = thread::Builder::new()
            .name("siyuan-kernel-ws".into())
            .spawn(move || {
                run(
                    url,
                    ws_jwt,
                    cookie,
                    reconnect,
                    thread_stop,
                    event_tx.clone(),
                    ready_tx,
                );
            })
            .map_err(|error| KernelError::Protocol {
                message: error.to_string(),
            })?;
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                events: event_rx,
                stop,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                stop.stop();
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                stop.stop();
                let _ = thread.join();
                Err(KernelError::Protocol {
                    message: "WebSocket thread exited before connecting".into(),
                })
            }
        }
    }

    pub fn recv(&self) -> Result<Event, mpsc::RecvError> {
        self.events.recv()
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<Event, mpsc::RecvTimeoutError> {
        self.events.recv_timeout(timeout)
    }
}

impl Drop for WebSocketClient {
    fn drop(&mut self) {
        self.stop.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
struct StopFlag {
    value: AtomicBool,
    mutex: Mutex<()>,
    condvar: Condvar,
}

impl StopFlag {
    fn stopped(&self) -> bool {
        self.value.load(Ordering::SeqCst)
    }

    fn stop(&self) {
        self.value.store(true, Ordering::SeqCst);
        let _guard = self.mutex.lock();
        self.condvar.notify_all();
    }

    fn wait(&self, duration: Duration) {
        let guard = self.mutex.lock().unwrap();
        let _ = self.condvar.wait_timeout(guard, duration);
    }
}

fn run(
    url: String,
    ws_jwt: Option<String>,
    cookie: Option<String>,
    config: ReconnectConfig,
    stop: Arc<StopFlag>,
    events: mpsc::Sender<Event>,
    ready: mpsc::SyncSender<Result<(), KernelError>>,
) {
    let mut delay = config.initial_delay.max(Duration::from_millis(1));
    let mut attempt: u32 = 0;
    loop {
        if stop.stopped() {
            let _ = ready.send(Err(KernelError::Protocol {
                message: "WebSocket stopped".into(),
            }));
            return;
        }
        let mut disconnect_reason = "connection ended".to_owned();
        match connect_once(&url, ws_jwt.as_deref(), cookie.as_deref()) {
            Ok(mut socket) => {
                disconnect_reason = "connection ended".to_owned();
                let _ = events.send(Event::Connected);
                let _ = ready.send(Ok(()));
                let mut last_ping = Instant::now();
                loop {
                    if stop.stopped() {
                        let _ = socket.close(None);
                        return;
                    }
                    match socket.read() {
                        Ok(Message::Text(text)) => {
                            let _ = events.send(parse_event(&text));
                        }
                        Ok(Message::Binary(bytes)) => {
                            let text = String::from_utf8_lossy(&bytes).into_owned();
                            let _ = events.send(parse_event(&text));
                        }
                        Ok(Message::Close(_)) => break,
                        Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {}
                        Ok(Message::Frame(_)) => {}
                        Err(error) if is_timeout(&error) => {}
                        Err(error) => {
                            disconnect_reason = error.to_string();
                            break;
                        }
                    }
                    if last_ping.elapsed() >= config.ping_interval {
                        if socket
                            .send(Message::Ping(Vec::new().into()))
                            .and_then(|_| socket.flush())
                            .is_err()
                        {
                            break;
                        }
                        last_ping = Instant::now();
                    }
                }
                delay = config.initial_delay.max(Duration::from_millis(1));
                attempt = 0;
            }
            Err(error) => {
                if attempt == 0 {
                    let _ = ready.send(Err(error.clone()));
                }
                if stop.stopped() {
                    return;
                }
            }
        }
        attempt = attempt.saturating_add(1);
        let _ = events.send(Event::Disconnected {
            reason: disconnect_reason,
            retry_attempt: attempt,
            retry_delay: delay,
        });
        stop.wait(delay);
        delay = (delay.saturating_mul(2)).min(config.max_delay);
    }
}

fn connect_once(
    url: &str,
    ws_jwt: Option<&str>,
    cookie: Option<&str>,
) -> Result<WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>, KernelError> {
    let mut request = url.into_client_request()?;
    if let Some(token) = ws_jwt.filter(|token| !token.trim().is_empty()) {
        let auth_token = token.parse().map_err(|error| KernelError::Protocol {
            message: format!("invalid X-Auth-Token header: {error}"),
        })?;
        request.headers_mut().insert("x-auth-token", auth_token);
    }
    if let Some(cookie) = cookie {
        let cookie = cookie.parse().map_err(|error| KernelError::Protocol {
            message: format!("invalid Cookie header: {error}"),
        })?;
        request.headers_mut().insert("cookie", cookie);
    }
    let (mut socket, _response): (
        WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>,
        Response,
    ) = tungstenite::connect(request)?;
    let req_id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default();
    socket
        .send(Message::text(
            serde_json::json!({"cmd": "ready", "reqId": req_id, "param": {}}).to_string(),
        ))
        .map_err(KernelError::websocket)?;
    socket.flush().map_err(KernelError::websocket)?;
    if let tungstenite::stream::MaybeTlsStream::Plain(stream) = socket.get_mut() {
        stream
            .set_read_timeout(Some(Duration::from_millis(200)))
            .map_err(KernelError::network)?;
    }
    Ok(socket)
}

fn is_timeout(error: &tungstenite::Error) -> bool {
    match error {
        tungstenite::Error::Io(error) => {
            matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
        }
        _ => false,
    }
}

fn parse_event(raw: &str) -> Event {
    let envelope: Envelope = match serde_json::from_str(raw) {
        Ok(envelope) => envelope,
        Err(error) => {
            return Event::Invalid {
                raw: raw.into(),
                error: error.to_string(),
            };
        }
    };
    let data = envelope.data.unwrap_or(Value::Null);
    match envelope.cmd.as_str() {
        "transactions" => match serde_json::from_value::<Vec<Transaction>>(data.clone()) {
            Ok(transactions) => {
                let context = match envelope.context {
                    None | Some(Value::Null) => TransactionPushContext::default(),
                    Some(value) => match serde_json::from_value(value) {
                        Ok(context) => context,
                        Err(error) => {
                            return Event::Invalid {
                                raw: raw.into(),
                                error: error.to_string(),
                            };
                        }
                    },
                };
                Event::Transactions {
                    transactions,
                    context,
                }
            }
            Err(error) => Event::Invalid {
                raw: raw.into(),
                error: error.to_string(),
            },
        },
        "mount" => {
            #[derive(Deserialize)]
            struct Mount {
                #[serde(rename = "box")]
                box_: crate::Notebook,
                #[serde(default)]
                existed: bool,
            }
            let mount: Mount = match serde_json::from_value(data) {
                Ok(value) => value,
                Err(error) => {
                    return Event::Invalid {
                        raw: raw.into(),
                        error: error.to_string(),
                    };
                }
            };
            Event::NotebookMounted {
                notebook: mount.box_,
                existed: mount.existed,
            }
        }
        "closeBox" | "removeBox" => Event::NotebookClosed { data },
        "create" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Create {
                #[serde(rename = "box")]
                box_: crate::Notebook,
                path: String,
                #[serde(default)]
                list_doc_tree: bool,
            }
            match serde_json::from_value::<Create>(data) {
                Ok(create) => Event::DocumentCreated {
                    box_id: create.box_.id,
                    path: create.path,
                    list_doc_tree: create.list_doc_tree,
                },
                Err(error) => Event::Invalid {
                    raw: raw.into(),
                    error: error.to_string(),
                },
            }
        }
        "loginAuth" => Event::Authentication { logged_in: true },
        "logoutAuth" => Event::Authentication { logged_in: false },
        "msg" => Event::Notification {
            code: envelope.code,
            msg: envelope.msg,
            data,
        },
        cmd => Event::Unknown {
            cmd: cmd.into(),
            data,
        },
    }
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    cmd: String,
    #[serde(default)]
    code: i64,
    #[serde(default)]
    msg: String,
    #[serde(default)]
    data: Option<Value>,
    #[serde(default)]
    context: Option<Value>,
}
