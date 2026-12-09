mod support;

use siyuan_kernel_client::*;
use std::time::Duration;
use support::{WsStubServer, close_socket, send_text};

fn client_for(address: String) -> KernelClient {
    KernelClient::new(address.replace("ws://", "http://"), "secret").with_ws_jwt("jwt-token")
}

#[test]
fn websocket_decodes_transactions_notifications_and_unknown_events() {
    let server = WsStubServer::start(|mut socket, _, _| {
        send_text(
            &mut socket,
            r#"{"cmd":"transactions","data":[{"timestamp":1,"doOperations":[{"action":"update","id":"doc","data":"x"}],"undoOperations":[]}],"context":{"rootIDs":["doc"],"undoState":{"doc":{"canUndo":true,"canRedo":false}}}}"#,
        );
        send_text(
            &mut socket,
            r#"{"cmd":"mount","data":{"box":{"id":"box","name":"Notes"},"existed":true}}"#,
        );
        send_text(
            &mut socket,
            r#"{"cmd":"msg","code":0,"msg":"hello","data":{"closeTimeout":1000}}"#,
        );
        send_text(&mut socket, r#"{"cmd":"futureEvent","data":{"value":3}}"#);
        send_text(&mut socket, "not-json");
        send_text(
            &mut socket,
            r#"{"cmd":"transactions","data":[],"context":"invalid"}"#,
        );
        close_socket(&mut socket);
    });
    let ws = WebSocketClient::connect(
        &client_for(server.address.clone()),
        WebSocketConfig::default(),
        ReconnectConfig::default(),
    )
    .unwrap();
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Connected
    ));
    match ws.recv_timeout(Duration::from_secs(2)).unwrap() {
        Event::Transactions {
            transactions,
            context,
        } => {
            assert_eq!(transactions[0].do_operations[0].id, "doc");
            assert_eq!(context.root_ids, ["doc"]);
            assert!(context.undo_state["doc"].can_undo);
        }
        other => panic!("unexpected event: {other:?}"),
    }
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::NotebookMounted { existed: true, .. }
    ));
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Notification { .. }
    ));
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Unknown { .. }
    ));
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Invalid { .. }
    ));
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Invalid { .. }
    ));
}

#[test]
fn websocket_reconnects_after_remote_close() {
    let server = WsStubServer::start(|mut socket, connection, _| {
        if connection == 1 {
            close_socket(&mut socket);
        } else {
            send_text(
                &mut socket,
                r#"{"cmd":"create","data":{"box":{"id":"box","name":"Notes"},"path":"/doc.sy","listDocTree":true}}"#,
            );
            close_socket(&mut socket);
        }
    });
    let ws = WebSocketClient::connect(
        &client_for(server.address.clone()),
        WebSocketConfig::default(),
        ReconnectConfig {
            initial_delay: Duration::from_millis(10),
            max_delay: Duration::from_millis(20),
            ping_interval: Duration::from_secs(30),
        },
    )
    .unwrap();
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Connected
    ));
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let mut reconnected = false;
    while std::time::Instant::now() < deadline {
        match ws.recv_timeout(Duration::from_millis(100)).unwrap() {
            Event::Disconnected {
                retry_attempt: 1, ..
            } => {}
            Event::Connected if reconnected => panic!("unexpected extra connection"),
            Event::Connected => reconnected = true,
            Event::DocumentCreated {
                box_id,
                path,
                list_doc_tree,
            } => {
                assert!(reconnected);
                assert_eq!(box_id, "box");
                assert_eq!(path, "/doc.sy");
                assert!(list_doc_tree);
                return;
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }
    panic!("reconnect did not deliver create event");
}

#[test]
fn websocket_sends_ready_and_never_sends_the_http_api_token() {
    let server = WsStubServer::start(|mut socket, _, request| {
        assert!(request.target.contains("type=main&ready=false"));
        assert_eq!(
            request.headers.get("x-auth-token").map(String::as_str),
            Some("jwt-token")
        );
        assert!(!request.headers.contains_key("authorization"));
        assert!(!request.headers.contains_key("cookie"));
        let message = socket.read().unwrap();
        let payload: serde_json::Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        assert_eq!(payload["cmd"], "ready");
        assert_eq!(payload["param"], serde_json::json!({}));
        assert!(payload["reqId"].as_u64().unwrap() > 0);
        send_text(&mut socket, r#"{"cmd":"readyProbe","data":true}"#);
        close_socket(&mut socket);
    });
    let ws = WebSocketClient::connect(
        &client_for(server.address.clone()),
        WebSocketConfig::default(),
        ReconnectConfig::default(),
    )
    .unwrap();
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Connected
    ));
    assert!(matches!(
        ws.recv_timeout(Duration::from_secs(2)).unwrap(),
        Event::Unknown { cmd, .. } if cmd == "readyProbe"
    ));
}

#[test]
fn websocket_without_cookie_or_jwt_fails_explicitly() {
    let result = WebSocketClient::connect(
        &KernelClient::new("http://127.0.0.1:9", "http-api-token"),
        WebSocketConfig::default(),
        ReconnectConfig::default(),
    );
    match result {
        Err(KernelError::Protocol { message }) => {
            assert!(message.contains("HTTP-only"));
        }
        other => panic!("unexpected result: {other:?}"),
    }
}
#[test]
fn websocket_initial_connection_failure_is_reported() {
    let unused = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}", unused.local_addr().unwrap());
    drop(unused);
    let result = WebSocketClient::connect(
        &client_for(address),
        WebSocketConfig::default(),
        ReconnectConfig::default(),
    );
    assert!(matches!(result, Err(KernelError::WebSocket { .. })));
}
