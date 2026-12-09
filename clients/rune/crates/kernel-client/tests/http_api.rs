mod support;

use siyuan_kernel_client::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::{RecordedRequest, StubResponse, StubServer, requests_containing};

fn envelope(data: serde_json::Value) -> String {
    serde_json::json!({"code": 0, "msg": "", "data": data}).to_string()
}

#[test]
fn system_endpoints_send_token_and_capture_login_cookie() {
    let records = Arc::new(Mutex::new(Vec::<RecordedRequest>::new()));
    let captured = Arc::clone(&records);
    let server = StubServer::start(move |request| {
        captured.lock().unwrap().push(request.clone());
        match request.target.as_str() {
            "/api/system/version" => StubResponse::json(envelope(serde_json::json!("3.8.12.1"))),
            "/api/system/currentTime" => {
                StubResponse::json(envelope(serde_json::json!(1631850968131_i64)))
            }
            "/api/system/loginAuth" => {
                let mut response = StubResponse::json(envelope(serde_json::Value::Null));
                response.headers.push((
                    "Set-Cookie".into(),
                    "siyuan=session; Path=/; HttpOnly".into(),
                ));
                response
            }
            "/api/system/bootProgress" => StubResponse::json(envelope(serde_json::json!({
                "progress": 100, "details": "ready"
            }))),
            _ => panic!("unexpected path {}", request.target),
        }
    });
    let mut client = KernelClient::new(&server.address, "secret");
    assert_eq!(client.version().unwrap(), "3.8.12.1");
    assert_eq!(client.current_time().unwrap(), 1631850968131);
    client
        .login_auth(&LoginAuthRequest {
            auth_code: "password".into(),
            captcha: None,
            remember_me: Some(true),
        })
        .unwrap();
    assert_eq!(client.boot_progress().unwrap().progress, 100);

    let requests = records.lock().unwrap();
    assert_eq!(requests.len(), 4);
    for (index, request) in requests.iter().enumerate() {
        assert_eq!(
            request.method,
            if index == 0 || index == 3 {
                "GET"
            } else {
                "POST"
            }
        );
        assert_eq!(
            request.headers.get("authorization").map(String::as_str),
            Some("Token secret"),
            "request {} headers {:?}",
            index,
            request.headers
        );
    }
    assert_eq!(requests[3].headers.get("cookie").unwrap(), "siyuan=session");
    let body: serde_json::Value = serde_json::from_str(&requests[2].body).unwrap();
    assert_eq!(body["authCode"], "password");
    assert_eq!(body["rememberMe"], true);
}

#[test]
fn notebook_and_document_endpoints_use_documented_shapes() {
    let records = Arc::new(Mutex::new(Vec::<RecordedRequest>::new()));
    let captured = Arc::clone(&records);
    let server = StubServer::start(move |request| {
        captured.lock().unwrap().push(request.clone());
        match request.target.as_str() {
            "/api/notebook/lsNotebooks" => StubResponse::json(envelope(serde_json::json!({
                "notebooks": [{"id": "box", "name": "Notes", "icon": "1f4d4", "sort": 0, "closed": false}]
            }))),
            "/api/notebook/openNotebook" | "/api/notebook/closeNotebook" => {
                StubResponse::json(envelope(serde_json::Value::Null))
            }
            "/api/filetree/listDocsByPath" => StubResponse::json(envelope(serde_json::json!({
                "box": "box", "path": "/", "effectiveSortMode": 0,
                "files": [{"id": "doc", "name": "Doc", "path": "/doc.sy"}]
            }))),
            "/api/filetree/createDocWithMd" => {
                StubResponse::json(envelope(serde_json::json!("doc")))
            }
            "/api/filetree/getDoc" => StubResponse::json(envelope(serde_json::json!({
                "id": "doc", "rootID": "doc", "box": "box", "content": "<div>hello</div>", "eof": true
            }))),
            _ => panic!("unexpected path {}", request.target),
        }
    });
    let client = KernelClient::new(&server.address, "");
    let notebooks = client.ls_notebooks().unwrap();
    assert_eq!(notebooks.notebooks[0].id, "box");
    client
        .open_notebook(&NotebookRequest {
            notebook: "box".into(),
        })
        .unwrap();
    client
        .close_notebook(&NotebookRequest {
            notebook: "box".into(),
        })
        .unwrap();
    let docs = client
        .list_docs_by_path(&ListDocsByPathRequest {
            notebook: "box".into(),
            path: "/".into(),
            sort: None,
            max_list_count: None,
            show_hidden: Some(true),
        })
        .unwrap();
    assert_eq!(docs.files[0].id, "doc");
    let id = client
        .create_doc_with_md(&CreateDocWithMdRequest {
            notebook: "box".into(),
            path: "/Doc".into(),
            markdown: "hello".into(),
        })
        .unwrap();
    assert_eq!(id, "doc");
    let doc = client
        .get_doc(&GetDocRequest {
            id: id.clone(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(doc.root_id, "doc");
    assert!(doc.content.contains("hello"));

    let list = requests_containing(&records, "/api/filetree/listDocsByPath");
    let body: serde_json::Value = serde_json::from_str(&list[0].body).unwrap();
    assert_eq!(body["notebook"], "box");
    assert_eq!(body["showHidden"], true);
    let create = requests_containing(&records, "/api/filetree/createDocWithMd");
    let body: serde_json::Value = serde_json::from_str(&create[0].body).unwrap();
    assert_eq!(body["path"], "/Doc");
    assert_eq!(body["markdown"], "hello");
}

#[test]
fn block_transaction_undo_and_search_round_trip() {
    let records = Arc::new(Mutex::new(Vec::<RecordedRequest>::new()));
    let captured = Arc::clone(&records);
    let server = StubServer::start(move |request| {
        captured.lock().unwrap().push(request.clone());
        match request.target.as_str() {
            "/api/block/getBlockKramdown" => StubResponse::json(envelope(serde_json::json!({
                "id": "doc", "kramdown": "* hello"
            }))),
            "/api/transactions" => StubResponse::json(envelope(serde_json::json!([{
                "timestamp": 1,
                "doOperations": [{"action": "update", "id": "doc", "data": "<div>changed</div>"}],
                "undoOperations": [{"action": "update", "id": "doc", "data": "<div>original</div>"}]
            }]))),
            "/api/transactions/undoState" => StubResponse::json(envelope(serde_json::json!({
                "canUndo": true, "canRedo": false, "peekMutatedRootIDs": ["doc"]
            }))),
            "/api/transactions/undo" => StubResponse::json(envelope(serde_json::json!({
                "canUndo": false, "canRedo": true
            }))),
            "/api/transactions/redo" => StubResponse::json(envelope(serde_json::json!({
                "failed": true, "msg": "redo failed"
            }))),
            "/api/search/fullTextSearchBlock" => StubResponse::json(envelope(serde_json::json!({
                "blocks": [{"id": "doc", "rootID": "doc", "content": "changed"}],
                "matchedBlockCount": 1, "matchedRootCount": 1, "pageCount": 1, "docMode": false
            }))),
            _ => panic!("unexpected path {}", request.target),
        }
    });
    let client = KernelClient::new(&server.address, "");
    let block = client
        .get_block_kramdown(&BlockKramdownRequest {
            id: "doc".into(),
            notebook: None,
            mode: None,
        })
        .unwrap();
    assert_eq!(block.kramdown, "* hello");
    let result = client
        .perform_transactions(&PerformTransactionsRequest {
            transactions: vec![Transaction {
                timestamp: 1,
                do_operations: vec![Operation {
                    action: "update".into(),
                    id: "doc".into(),
                    data: serde_json::json!("<div>changed</div>"),
                    ..Default::default()
                }],
                undo_operations: vec![Operation {
                    action: "update".into(),
                    id: "doc".into(),
                    data: serde_json::json!("<div>original</div>"),
                    ..Default::default()
                }],
            }],
            req_id: 1.0,
            app: None,
            session: None,
        })
        .unwrap();
    assert_eq!(result[0].do_operations[0].id, "doc");
    assert!(
        client
            .undo_state(&UndoStateRequest {
                root_id: "doc".into()
            })
            .unwrap()
            .can_undo
    );
    assert!(matches!(
        client
            .undo(&TransactionHistoryRequest {
                root_id: "doc".into(),
                app: None,
                session: None,
            })
            .unwrap(),
        TransactionHistoryResult::Empty { can_redo: true, .. }
    ));
    assert!(matches!(
        client
            .redo(&TransactionHistoryRequest {
                root_id: "doc".into(),
                app: None,
                session: None,
            })
            .unwrap(),
        TransactionHistoryResult::Failed { .. }
    ));
    let search = client
        .full_text_search_block(&FullTextSearchBlockRequest {
            query: "changed".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(search.blocks[0].id, "doc");

    let tx = requests_containing(&records, "/api/transactions");
    let body: serde_json::Value = serde_json::from_str(&tx[0].body).unwrap();
    assert_eq!(
        body["transactions"][0]["doOperations"][0]["action"],
        "update"
    );
    assert_eq!(
        body["transactions"][0]["undoOperations"][0]["action"],
        "update"
    );
    assert_eq!(body["reqId"], 1.0);
    let search = requests_containing(&records, "/api/search/fullTextSearchBlock");
    let body: serde_json::Value = serde_json::from_str(&search[0].body).unwrap();
    assert_eq!(body["query"], "changed");
}

#[test]
fn transactions_without_undo_are_rejected_before_http() {
    let records = Arc::new(Mutex::new(Vec::<RecordedRequest>::new()));
    let captured = Arc::clone(&records);
    let server = StubServer::start(move |request| {
        captured.lock().unwrap().push(request);
        StubResponse::json(envelope(serde_json::json!([])))
    });
    let client = KernelClient::new(&server.address, "");
    let transaction = Transaction {
        timestamp: 1,
        do_operations: vec![Operation {
            action: "update".into(),
            id: "doc".into(),
            data: serde_json::json!("changed"),
            ..Default::default()
        }],
        undo_operations: Vec::new(),
    };
    assert!(matches!(
        transaction.clone().require_undo(),
        Err(KernelError::Protocol { .. })
    ));
    assert!(matches!(
        client.perform_transactions(&PerformTransactionsRequest {
            transactions: vec![transaction],
            req_id: 1.0,
            app: None,
            session: None,
        }),
        Err(KernelError::Protocol { .. })
    ));
    assert!(records.lock().unwrap().is_empty());
}

#[test]
fn errors_distinguish_business_http_json_and_network_failures() {
    let server = StubServer::start(|request| match request.target.as_str() {
        "/api/system/version" => {
            StubResponse::json(r#"{"code":-1,"msg":"denied","data":{"reason":"auth"}}"#)
        }
        "/api/system/currentTime" => StubResponse::status(503, "temporarily unavailable"),
        "/api/system/bootProgress" => StubResponse::json("not json"),
        _ => unreachable!(),
    });
    let client = KernelClient::new(&server.address, "");
    match client.version().unwrap_err() {
        KernelError::Api {
            code,
            msg,
            data,
            retryable,
        } => {
            assert_eq!((code, msg.as_str()), (-1, "denied"));
            assert_eq!(data["reason"], "auth");
            assert!(!retryable);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    match client.current_time().unwrap_err() {
        KernelError::Http {
            status,
            body,
            retryable,
        } => {
            assert_eq!(status, 503);
            assert!(body.contains("temporarily"));
            assert!(retryable);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(matches!(
        client.boot_progress(),
        Err(KernelError::Json {
            retryable: false,
            ..
        })
    ));

    let unused = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", unused.local_addr().unwrap());
    drop(unused);
    match KernelClient::new(address, "").version().unwrap_err() {
        KernelError::Network {
            retryable: true, ..
        } => {}
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn index_unavailable_is_retryable_and_retry_stops_after_success() {
    let server = StubServer::start(|_| {
        StubResponse::json(
            r#"{"code":-1,"msg":"document metadata is not ready","data":{"reason":"indexUnavailable"}}"#,
        )
    });
    let client = KernelClient::new(&server.address, "");
    match client.version().unwrap_err() {
        KernelError::Api {
            retryable: true, ..
        } => {}
        other => panic!("unexpected error: {other:?}"),
    }
    let attempts = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&attempts);
    let result = retry(
        || {
            *counted.lock().unwrap() += 1;
            if *counted.lock().unwrap() == 1 {
                Err(KernelError::Api {
                    code: -1,
                    msg: "not ready".into(),
                    data: serde_json::json!({"reason": "indexUnavailable"}),
                    retryable: true,
                })
            } else {
                Ok("ready")
            }
        },
        RetryConfig {
            max_attempts: 3,
            initial_delay: Duration::from_millis(1),
            max_delay: Duration::from_millis(1),
        },
    );
    assert_eq!(result.unwrap(), "ready");
    assert_eq!(*attempts.lock().unwrap(), 2);
}

#[test]
fn real_kernel_null_collections_deserialize_as_empty() {
    let doc: GetDocData = serde_json::from_value(serde_json::json!({
        "id": "doc", "keywords": null, "headingNumbers": {}
    }))
    .unwrap();
    assert!(doc.keywords.is_empty());
    let operation: Operation = serde_json::from_value(serde_json::json!({
        "action": "update", "id": "block", "blockIDs": null, "srcIDs": null, "context": null
    }))
    .unwrap();
    assert!(operation.block_ids.is_empty());
    assert!(operation.context.is_empty());
    let notebooks: ListNotebooksData = serde_json::from_value(serde_json::json!({
        "notebooks": null
    }))
    .unwrap();
    assert!(notebooks.notebooks.is_empty());
    let files: ListDocsByPathData = serde_json::from_value(serde_json::json!({
        "box": "box", "path": "/", "files": null
    }))
    .unwrap();
    assert!(files.files.is_empty());
    let search: SearchBlock = serde_json::from_value(serde_json::json!({
        "id": "block", "refs": null, "children": null
    }))
    .unwrap();
    assert!(search.refs.is_empty());
    assert!(search.children.is_empty());
}

#[test]
fn search_omits_empty_types_to_keep_kernel_default_filters() {
    let request = FullTextSearchBlockRequest {
        query: "Updated".into(),
        method: Some(0),
        page: Some(1),
        page_size: Some(10),
        ..Default::default()
    };
    let value = serde_json::to_value(request).unwrap();
    assert!(value.get("types").is_none());
    assert_eq!(value["query"], "Updated");
    assert_eq!(value["pageSize"], 10);
}
