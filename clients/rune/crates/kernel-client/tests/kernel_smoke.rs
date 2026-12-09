// 真实内核闭环测试：设置 SIYUAN_KERNEL_BIN、SIYUAN_KERNEL_PORT 后执行
// cargo test -p siyuan-kernel-client --test kernel_smoke -- --ignored --nocapture
// 可选 SIYUAN_KERNEL_WD 指定内核静态资源目录。
use siyuan_kernel_client::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const AUTH_CODE: &str = "rune-kernel-client-smoke";

#[test]
#[ignore = "requires SIYUAN_KERNEL_BIN and SIYUAN_KERNEL_PORT for an isolated real kernel"]
fn real_kernel_closed_loop() {
    let (Some(binary), Some(port)) = (
        std::env::var_os("SIYUAN_KERNEL_BIN"),
        std::env::var_os("SIYUAN_KERNEL_PORT"),
    ) else {
        panic!("set SIYUAN_KERNEL_BIN and SIYUAN_KERNEL_PORT to run the real-kernel test");
    };
    let port: u16 = port
        .to_string_lossy()
        .parse()
        .expect("SIYUAN_KERNEL_PORT must be a port number");
    assert_ne!(port, 0, "use a concrete isolated port");
    let binary = PathBuf::from(binary);
    assert!(
        binary.is_file(),
        "kernel binary not found: {}",
        binary.display()
    );

    let temp = TempDir::new();
    let workspace = temp.path().join("workspace");
    let home = temp.path().join("home");
    fs::create_dir_all(workspace.join("conf")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(
        workspace.join("conf/conf.json"),
        br#"{"kernelVersion":"3.8.12.1"}"#,
    )
    .unwrap();
    let wd = kernel_working_dir();
    let stdout = fs::File::create(temp.path().join("kernel.stdout.log")).unwrap();
    let stderr = fs::File::create(temp.path().join("kernel.stderr.log")).unwrap();
    let process = Command::new(&binary)
        .arg("serve")
        .arg("--workspace")
        .arg(&workspace)
        .arg("--home-dir")
        .arg(&home)
        .arg("--wd")
        .arg(&wd)
        .arg("--port")
        .arg(port.to_string())
        .arg("--fixed-port=false")
        .arg("--accessAuthCode")
        .arg(AUTH_CODE)
        .arg("--lang")
        .arg("en")
        .current_dir(&wd)
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
        .unwrap_or_else(|error| panic!("failed to start {}: {error}", binary.display()));
    let mut kernel = KernelProcess {
        child: process,
        path: temp.path().to_owned(),
    };

    let base_url = format!("http://127.0.0.1:{port}");
    let boot_client = KernelClient::new(&base_url, "");
    let boot_deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(status) = kernel.child.try_wait().unwrap() {
            panic!(
                "kernel exited before boot with {status}; logs: {}",
                kernel.path.display()
            );
        }
        match boot_client.boot_progress() {
            Ok(progress) if progress.progress >= 100 => break,
            Ok(_) => {}
            Err(error) if error.is_retryable() => {}
            Err(error) => panic!("boot progress failed: {error}"),
        }
        if Instant::now() >= boot_deadline {
            panic!("kernel boot timed out; logs: {}", kernel.path.display());
        }
        thread::sleep(Duration::from_millis(100));
    }

    let mut client = KernelClient::new(&base_url, "");
    client
        .login_auth(&LoginAuthRequest {
            auth_code: AUTH_CODE.into(),
            captcha: None,
            remember_me: Some(false),
        })
        .expect("loginAuth");
    assert!(
        client.session_cookie().is_some(),
        "loginAuth must return a session cookie"
    );
    client
        .set_api_token("rune-kernel-client-token")
        .expect("setAPIToken");
    client.api_token = "rune-kernel-client-token".into();
    println!("loginAuth: ok (session cookie + API token)");

    let notebook = client
        .create_notebook(&CreateNotebookRequest {
            name: "Rune Kernel Client Smoke".into(),
        })
        .expect("createNotebook")
        .notebook;
    let notebooks = client.ls_notebooks().expect("lsNotebooks");
    assert!(
        notebooks
            .notebooks
            .iter()
            .any(|item| item.id == notebook.id)
    );
    println!("lsNotebooks: {} notebook(s)", notebooks.notebooks.len());

    let create = CreateDocWithMdRequest {
        notebook: notebook.id.clone(),
        path: "/rune-smoke.md".into(),
        markdown: "# Rune Smoke

Original paragraph."
            .into(),
    };
    let doc_id = retry(
        || client.create_doc_with_md(&create),
        RetryConfig {
            max_attempts: 20,
            initial_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(500),
        },
    )
    .expect("createDocWithMd after metadata indexing");
    let doc = client
        .get_doc(&GetDocRequest {
            id: doc_id.clone(),
            ..Default::default()
        })
        .expect("getDoc");
    assert_eq!(doc.root_id, doc_id);
    assert!(doc.content.contains("Original paragraph."));
    let paragraph_id = paragraph_id(&doc.content).expect("paragraph block ID");
    let kramdown = client
        .get_block_kramdown(&BlockKramdownRequest {
            id: paragraph_id.clone(),
            notebook: None,
            mode: None,
        })
        .expect("getBlockKramdown");
    assert!(kramdown.kramdown.contains("Original paragraph."));
    println!("createDocWithMd/getDoc/getBlockKramdown: doc={doc_id}, block={paragraph_id}");

    let ws = WebSocketClient::connect(
        &client,
        WebSocketConfig {
            app_id: "siyuan-rune-smoke".into(),
            session_id: "smoke-session".into(),
        },
        ReconnectConfig::default(),
    )
    .expect("WebSocket connect");
    wait_for_connected(&ws);
    assert_ready_connection_stays_open(&ws);
    println!("WebSocket ready handshake: authenticated connection stayed open");

    let original_dom = paragraph_dom(&paragraph_id, "Original paragraph.");
    let updated_dom = paragraph_dom(&paragraph_id, "Updated by Rune kernel client.");
    client
        .perform_transactions(&PerformTransactionsRequest {
            transactions: vec![Transaction {
                timestamp: 1,
                do_operations: vec![Operation {
                    action: "update".into(),
                    id: paragraph_id.clone(),
                    root_id: doc_id.clone(),
                    data: serde_json::Value::String(updated_dom.clone()),
                    ..Default::default()
                }],
                undo_operations: vec![Operation {
                    action: "update".into(),
                    id: paragraph_id.clone(),
                    root_id: doc_id.clone(),
                    data: serde_json::Value::String(original_dom),
                    ..Default::default()
                }],
            }],
            req_id: 1.0,
            app: Some("rune-kernel-client-smoke".into()),
            session: None,
        })
        .expect("transactions");
    let state = client
        .undo_state(&UndoStateRequest {
            root_id: doc_id.clone(),
        })
        .expect("undoState");
    assert!(
        state.can_undo,
        "explicit undoOperations must make the transaction undoable"
    );
    wait_for_transaction(&ws, &doc_id);
    println!("transactions/undoState/WS: undoable transaction push received");

    let undo = client
        .undo(&TransactionHistoryRequest {
            root_id: doc_id.clone(),
            app: None,
            session: None,
        })
        .expect("undo");
    assert!(matches!(undo, TransactionHistoryResult::Applied(value) if value.can_redo));
    let redo = client
        .redo(&TransactionHistoryRequest {
            root_id: doc_id.clone(),
            app: None,
            session: None,
        })
        .expect("redo");
    assert!(matches!(redo, TransactionHistoryResult::Applied(value) if value.can_undo));
    let final_undo = client
        .undo(&TransactionHistoryRequest {
            root_id: doc_id.clone(),
            app: None,
            session: None,
        })
        .expect("final undo");
    assert!(matches!(final_undo, TransactionHistoryResult::Applied(value) if value.can_redo));
    let restored = client
        .get_block_kramdown(&BlockKramdownRequest {
            id: paragraph_id,
            notebook: None,
            mode: None,
        })
        .expect("getBlockKramdown after undo");
    assert!(restored.kramdown.contains("Original paragraph."));
    println!("undo: restored original paragraph");

    client
        .close_notebook(&NotebookRequest {
            notebook: notebook.id,
        })
        .expect("closeNotebook");
    drop(ws);
    kernel.stop();
    println!("kernel_smoke: PASS");
}

fn wait_for_connected(ws: &WebSocketClient) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match ws.recv_timeout(Duration::from_millis(100)).unwrap() {
            Event::Connected => return,
            Event::Unknown { .. } | Event::Notification { .. } | Event::Invalid { .. } => {}
            other => panic!("unexpected event before transaction: {other:?}"),
        }
        assert!(Instant::now() < deadline, "WebSocket did not connect");
    }
}

fn assert_ready_connection_stays_open(ws: &WebSocketClient) {
    let deadline = Instant::now() + Duration::from_millis(250);
    while Instant::now() < deadline {
        match ws.recv_timeout(Duration::from_millis(50)) {
            Ok(Event::Disconnected { reason, .. }) => {
                panic!("WebSocket disconnected after ready handshake: {reason}")
            }
            Ok(_) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(error) => panic!("WebSocket receive failed after ready handshake: {error}"),
        }
    }
}

fn wait_for_transaction(ws: &WebSocketClient, root_id: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match ws.recv_timeout(Duration::from_millis(100)).unwrap() {
            Event::Transactions { context, .. }
                if context.root_ids.iter().any(|id| id == root_id) =>
            {
                return;
            }
            Event::Unknown { .. } | Event::Notification { .. } | Event::Invalid { .. } => {}
            other => panic!("unexpected event while waiting for transaction: {other:?}"),
        }
        assert!(
            Instant::now() < deadline,
            "WebSocket transaction push timed out"
        );
    }
}

fn paragraph_id(dom: &str) -> Option<String> {
    let mut offset = 0;
    while let Some(start) = dom[offset..].find("data-node-id=\"") {
        let id_start = offset + start + "data-node-id=\"".len();
        let id_end = dom[id_start..].find('"')? + id_start;
        let id = &dom[id_start..id_end];
        let tag_end = dom[id_end..].find('>')? + id_end;
        if dom[id_end..tag_end].contains("NodeParagraph") {
            return Some(id.to_owned());
        }
        offset = tag_end;
    }
    None
}

fn paragraph_dom(id: &str, text: &str) -> String {
    format!(
        "<div data-node-id=\"{id}\" data-type=\"NodeParagraph\" class=\"p\"><div contenteditable=\"true\">{text}</div><div class=\"protyle-attr\"></div></div>"
    )
}

fn kernel_working_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("SIYUAN_KERNEL_WD") {
        return PathBuf::from(path);
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.ancestors().nth(4).expect("repository root");
    let app = root.join("app");
    assert!(
        app.join("appearance/langs").is_dir(),
        "set SIYUAN_KERNEL_WD to a SiYuan app directory"
    );
    app
}

struct KernelProcess {
    child: Child,
    path: PathBuf,
}

impl KernelProcess {
    fn stop(&mut self) {
        if self.child.try_wait().unwrap().is_none() {
            self.child.kill().unwrap();
        }
        self.child.wait().unwrap();
    }
}

impl Drop for KernelProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "siyuan-rune-kernel-client-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
