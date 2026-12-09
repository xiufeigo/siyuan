use crate::{KernelError, types::*};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::fmt;
use std::sync::Mutex;
use std::time::Duration;
use ureq::Agent;

/// 同步 HTTP 客户端；登录后保存会话 Cookie，供 WebSocket 握手复用。
pub struct KernelClient {
    pub base_url: String,
    /// HTTP API token 只用于 Authorization: Token，不能用作 WebSocket JWT。
    pub api_token: String,
    /// 内核插件或发布服务签发的 JWT；桌面 loginAuth 会话请使用 Cookie。
    pub ws_jwt: Option<String>,
    agent: Agent,
    session_cookie: Mutex<Option<String>>,
}

impl fmt::Debug for KernelClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KernelClient")
            .field("base_url", &self.base_url)
            .field("api_token", &"<redacted>")
            .field("ws_jwt", &self.ws_jwt.as_ref().map(|_| "<redacted>"))
            .field(
                "session_cookie",
                &self
                    .session_cookie
                    .lock()
                    .map(|v| v.is_some())
                    .unwrap_or(false),
            )
            .finish()
    }
}

impl KernelClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            api_token: token.into(),
            ws_jwt: None,
            agent: Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(30)))
                .http_status_as_error(false)
                .build()
                .into(),
            session_cookie: Mutex::new(None),
        }
    }

    /// 设置仅用于 WebSocket X-Auth-Token 的 JWT，不改变 HTTP API token。
    pub fn with_ws_jwt(mut self, token: impl Into<String>) -> Self {
        self.ws_jwt = Some(token.into());
        self
    }

    pub fn session_cookie(&self) -> Option<String> {
        self.session_cookie
            .lock()
            .ok()
            .and_then(|value| value.clone())
    }

    pub fn version(&self) -> Result<String, KernelError> {
        self.get("system/version")
    }

    pub fn current_time(&self) -> Result<i64, KernelError> {
        self.post("system/currentTime", &json!({}))
    }

    pub fn login_auth(&mut self, request: &LoginAuthRequest) -> Result<(), KernelError> {
        let (_, headers): ((), Vec<(String, String)>) =
            self.post_with_headers("system/loginAuth", request)?;
        if let Some(cookie) = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("set-cookie"))
            .and_then(|(_, value)| session_cookie(value))
        {
            *self
                .session_cookie
                .lock()
                .map_err(|_| KernelError::Protocol {
                    message: "session cookie lock poisoned".into(),
                })? = Some(cookie);
        }
        Ok(())
    }

    pub fn boot_progress(&self) -> Result<BootProgressData, KernelError> {
        self.get("system/bootProgress")
    }

    pub fn create_notebook(
        &self,
        request: &CreateNotebookRequest,
    ) -> Result<CreateNotebookData, KernelError> {
        self.post("notebook/createNotebook", request)
    }

    pub fn ls_notebooks(&self) -> Result<ListNotebooksData, KernelError> {
        self.post("notebook/lsNotebooks", &json!({}))
    }

    pub fn open_notebook(&self, request: &NotebookRequest) -> Result<(), KernelError> {
        self.post("notebook/openNotebook", request)
    }

    pub fn close_notebook(&self, request: &NotebookRequest) -> Result<(), KernelError> {
        self.post("notebook/closeNotebook", request)
    }

    pub fn list_docs_by_path(
        &self,
        request: &ListDocsByPathRequest,
    ) -> Result<ListDocsByPathData, KernelError> {
        self.post("filetree/listDocsByPath", request)
    }

    pub fn create_doc_with_md(
        &self,
        request: &CreateDocWithMdRequest,
    ) -> Result<String, KernelError> {
        self.post("filetree/createDocWithMd", request)
    }

    pub fn get_doc(&self, request: &GetDocRequest) -> Result<GetDocData, KernelError> {
        self.post("filetree/getDoc", request)
    }

    pub fn get_block_kramdown(
        &self,
        request: &BlockKramdownRequest,
    ) -> Result<BlockKramdownData, KernelError> {
        self.post("block/getBlockKramdown", request)
    }

    pub fn perform_transactions(
        &self,
        request: &PerformTransactionsRequest,
    ) -> Result<Vec<Transaction>, KernelError> {
        if request
            .transactions
            .iter()
            .any(|transaction| transaction.undo_operations.is_empty())
        {
            return Err(KernelError::Protocol {
                message: "transaction undoOperations must not be empty".into(),
            });
        }
        self.post("transactions", request)
    }

    pub fn undo(
        &self,
        request: &TransactionHistoryRequest,
    ) -> Result<TransactionHistoryResult, KernelError> {
        self.post("transactions/undo", request)
    }

    pub fn redo(
        &self,
        request: &TransactionHistoryRequest,
    ) -> Result<TransactionHistoryResult, KernelError> {
        self.post("transactions/redo", request)
    }

    pub fn undo_state(&self, request: &UndoStateRequest) -> Result<UndoState, KernelError> {
        self.post("transactions/undoState", request)
    }

    pub fn full_text_search_block(
        &self,
        request: &FullTextSearchBlockRequest,
    ) -> Result<FullTextSearchBlockData, KernelError> {
        self.post("search/fullTextSearchBlock", request)
    }

    pub fn set_api_token(&self, token: &str) -> Result<(), KernelError> {
        self.post("system/setAPIToken", &serde_json::json!({ "token": token }))
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, KernelError> {
        self.request::<T>(path, None::<&serde_json::Value>)
            .map(|(data, _)| data)
    }

    fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<T, KernelError> {
        self.request(path, Some(body)).map(|(data, _)| data)
    }

    fn post_with_headers<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<(T, Vec<(String, String)>), KernelError> {
        self.request(path, Some(body))
    }

    fn request<T: DeserializeOwned>(
        &self,
        path: &str,
        body: Option<&impl serde::Serialize>,
    ) -> Result<(T, Vec<(String, String)>), KernelError> {
        let url = format!("{}/api/{}", self.base_url, path);
        let response = if let Some(body) = body {
            let mut request = self
                .agent
                .post(&url)
                .header("Content-Type", "application/json");
            if !self.api_token.is_empty() {
                request = request.header("Authorization", &format!("Token {}", self.api_token));
            }
            if let Some(cookie) = self.session_cookie() {
                request = request.header("Cookie", &cookie);
            }
            request.send_json(body)
        } else {
            let mut request = self.agent.get(&url);
            if !self.api_token.is_empty() {
                request = request.header("Authorization", &format!("Token {}", self.api_token));
            }
            if let Some(cookie) = self.session_cookie() {
                request = request.header("Cookie", &cookie);
            }
            request.call()
        }
        .map_err(KernelError::network)?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            let body = response
                .into_body()
                .into_with_config()
                .limit(1024 * 1024)
                .read_to_string()
                .unwrap_or_default();
            return Err(KernelError::Http {
                status,
                retryable: status == 408 || status == 429 || status >= 500,
                body,
            });
        }
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_owned(),
                    value.to_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        let body = response
            .into_body()
            .into_with_config()
            .limit(32 * 1024 * 1024)
            .read_to_string()
            .map_err(KernelError::network)?;
        let envelope: ApiEnvelope<Value> =
            serde_json::from_str(&body).map_err(KernelError::json)?;
        if envelope.code != 0 {
            let retryable = matches!(envelope.code, 408 | 429)
                || envelope.code >= 500
                || envelope
                    .data
                    .as_ref()
                    .and_then(|value| value.get("reason"))
                    .and_then(Value::as_str)
                    == Some("indexUnavailable");
            return Err(KernelError::Api {
                code: envelope.code,
                msg: envelope.msg,
                data: envelope.data.unwrap_or(Value::Null),
                retryable,
            });
        }
        let data = serde_json::from_value(envelope.data.unwrap_or(Value::Null))?;
        Ok((data, headers))
    }

    pub(crate) fn websocket_url(
        &self,
        config: &crate::WebSocketConfig,
    ) -> Result<String, KernelError> {
        let ws_base = if let Some(rest) = self.base_url.strip_prefix("https://") {
            format!("wss://{rest}")
        } else if let Some(rest) = self.base_url.strip_prefix("http://") {
            format!("ws://{rest}")
        } else {
            return Err(KernelError::Protocol {
                message: "base URL must start with http:// or https://".into(),
            });
        };
        Ok(format!(
            "{ws_base}/ws?app={}&id={}&type=main&ready=false",
            url_encode(&config.app_id),
            url_encode(&config.session_id)
        ))
    }
}

#[derive(serde::Deserialize)]
struct ApiEnvelope<T> {
    code: i64,
    #[serde(default)]
    msg: String,
    #[serde(default)]
    data: Option<T>,
}

fn session_cookie(header: &str) -> Option<String> {
    header
        .split(';')
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn url_encode(value: &str) -> String {
    let mut result = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

impl Clone for KernelClient {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            api_token: self.api_token.clone(),
            ws_jwt: self.ws_jwt.clone(),
            agent: self.agent.clone(),
            session_cookie: Mutex::new(self.session_cookie()),
        }
    }
}
