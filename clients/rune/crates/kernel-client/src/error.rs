use std::error::Error;
use std::fmt;

/// 客户端错误区分传输、HTTP 状态和内核业务失败，并显式给出可重试性。
#[derive(Debug, Clone, PartialEq)]
pub enum KernelError {
    Network {
        message: String,
        retryable: bool,
    },
    Http {
        status: u16,
        body: String,
        retryable: bool,
    },
    Api {
        code: i64,
        msg: String,
        data: serde_json::Value,
        retryable: bool,
    },
    Json {
        message: String,
        retryable: bool,
    },
    WebSocket {
        message: String,
        retryable: bool,
    },
    Protocol {
        message: String,
    },
}

impl KernelError {
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Network { retryable, .. }
            | Self::Http { retryable, .. }
            | Self::Api { retryable, .. }
            | Self::Json { retryable, .. }
            | Self::WebSocket { retryable, .. } => *retryable,
            Self::Protocol { .. } => false,
        }
    }

    pub(crate) fn network(error: impl fmt::Display) -> Self {
        Self::Network {
            message: error.to_string(),
            retryable: true,
        }
    }

    pub(crate) fn json(error: impl fmt::Display) -> Self {
        Self::Json {
            message: error.to_string(),
            retryable: false,
        }
    }

    pub(crate) fn websocket(error: impl fmt::Display) -> Self {
        Self::WebSocket {
            message: error.to_string(),
            retryable: true,
        }
    }
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network { message, .. } => write!(f, "kernel network error: {message}"),
            Self::Http { status, body, .. } => write!(f, "kernel HTTP {status}: {body}"),
            Self::Api { code, msg, .. } => write!(f, "kernel API error {code}: {msg}"),
            Self::Json { message, .. } => write!(f, "kernel JSON error: {message}"),
            Self::WebSocket { message, .. } => write!(f, "kernel WebSocket error: {message}"),
            Self::Protocol { message } => write!(f, "kernel protocol error: {message}"),
        }
    }
}

impl Error for KernelError {}

impl From<serde_json::Error> for KernelError {
    fn from(value: serde_json::Error) -> Self {
        Self::json(value)
    }
}

impl From<ureq::Error> for KernelError {
    fn from(value: ureq::Error) -> Self {
        match value {
            ureq::Error::Io(_)
            | ureq::Error::Timeout(_)
            | ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed => Self::network(value.to_string()),
            _ => Self::Protocol {
                message: value.to_string(),
            },
        }
    }
}

impl From<tungstenite::Error> for KernelError {
    fn from(value: tungstenite::Error) -> Self {
        Self::websocket(value)
    }
}

/// 重试配置；max_attempts 包含首次调用。
#[derive(Debug, Clone)]
pub struct RetryConfig {
    pub max_attempts: u32,
    pub initial_delay: std::time::Duration,
    pub max_delay: std::time::Duration,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            initial_delay: std::time::Duration::from_millis(100),
            max_delay: std::time::Duration::from_secs(2),
        }
    }
}

/// 仅重试显式标记为可重试的错误，其余错误立即返回。
pub fn retry<T>(
    mut operation: impl FnMut() -> Result<T, KernelError>,
    config: RetryConfig,
) -> Result<T, KernelError> {
    let mut delay = config
        .initial_delay
        .max(std::time::Duration::from_millis(1));
    let mut attempt = 1;
    loop {
        match operation() {
            Ok(value) => return Ok(value),
            Err(error) if error.is_retryable() && attempt < config.max_attempts => {
                std::thread::sleep(delay);
                attempt += 1;
                delay = (delay.saturating_mul(2)).min(config.max_delay);
            }
            Err(error) => return Err(error),
        }
    }
}
