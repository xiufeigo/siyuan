#![forbid(unsafe_code)]

//! 思源内核同步客户端，包含 HTTP API 与可重连的 WebSocket 事件流。

mod error;
mod http;
mod types;
mod websocket;

pub use error::{KernelError, RetryConfig, retry};
pub use http::KernelClient;
pub use types::*;
pub use websocket::{Event, ReconnectConfig, WebSocketClient, WebSocketConfig};
