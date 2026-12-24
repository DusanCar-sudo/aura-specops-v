//! Offline chat→tool→answer turn against a local mock OpenAI-compatible
//! server: proves the loop executes a built-in tool and feeds the result back,
//! with no network, key or UI.

use std::sync::Arc;

use harness_core::agent::{self, LoopEvent, LoopInput};
use harness_core::api::{ChatOptions, Message};
use harness_core::tools::ToolRegistry;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

fn sse(chunks: &[&str]) -> String {
    let mut out = String::new();
    for c in chunks {
        out.push_str(&format!("data: {c}\n\n"));
    }
    out.push_str("data: [DONE]\n\n");
    format!(
        "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}",
        out.len()
    )
}

/// Serve one canned response per connection, in order; returns the base URL.
async fn mock_server(responses: Vec<String>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        for resp in responses {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 65536];
            let _ = sock.read(&mut buf).await;
            sock.write_all(resp.as_bytes()).await.unwrap();
            let _ = sock.shutdown().await;
        }
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn a_turn_calls_a_tool_and_answers_from_its_output() {
    let dir = std::env::temp_dir().join(format!("aura-mock-turn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("note.txt"), "mock-secret-42").unwrap();

    let call = r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"c1","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"note.txt\"}"}}]},"finish_reason":null}]}"#;
    let call_done = r#"{"choices":[{"delta":{},"finish_reason":"tool_calls"}]}"#;
    let text = r#"{"choices":[{"delta":{"content":"It says mock-secret-42."},"finish_reason":null}]}"#;
    let text_done = r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
    let base = mock_server(vec![sse(&[call, call_done]), sse(&[text, text_done])]).await;

    let mut registry = ToolRegistry::new(true);
    registry.set_cwd(&dir);
    let (_appr_tx, appr_rx) = agent::approval_channel();
    let input = LoopInput {
        http: reqwest::Client::new(),
        api_key: "test".into(),
        history: vec![Message::user("what does note.txt say?")],
        opts: ChatOptions { base_url: Some(base), ..Default::default() },
        registry,
        mcp: Arc::new(Mutex::new(Default::default())),
        approvals: appr_rx,
        subagent: None,
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(256);
    tokio::spawn(async move {
        let _ = agent::run(input, tx).await;
    });

    let (mut tool_out, mut answer, mut approvals) = (String::new(), String::new(), 0);
    while let Some(ev) = rx.recv().await {
        match ev {
            LoopEvent::ToolRequested { needs_approval, .. } => approvals += needs_approval as u32,
            LoopEvent::ToolFinished { output, .. } => tool_out = output,
            LoopEvent::Content(c) => answer.push_str(&c),
            LoopEvent::Finished { rounds } => {
                assert_eq!(rounds, 2);
                break;
            }
            LoopEvent::Failed(e) => panic!("loop failed: {e}"),
            _ => {}
        }
    }
    assert_eq!(approvals, 0);
    assert!(tool_out.contains("mock-secret-42"), "{tool_out}");
    assert_eq!(answer, "It says mock-secret-42.");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn agent_loop_auto_switches_4_account_pool_on_daily_429() {
    let dir = std::env::temp_dir().join(format!("aura-pool-failover-{}", uuid::Uuid::new_v4()));
    let aura_dir = dir.join("aura");
    let harness_dir = dir.join("harness");
    std::fs::create_dir_all(&aura_dir).unwrap();
    std::env::set_var("AURA_HOME", &aura_dir);
    std::env::set_var("ZEROFRAME_HOME", &harness_dir);

    let slots = vec![
        harness_core::keypool::KeySlot {
            label: "Account 1".into(),
            key: "kilo-acc-1".into(),
            enabled: true,
        },
        harness_core::keypool::KeySlot {
            label: "Account 2".into(),
            key: "kilo-acc-2".into(),
            enabled: true,
        },
        harness_core::keypool::KeySlot {
            label: "Account 3".into(),
            key: "kilo-acc-3".into(),
            enabled: true,
        },
        harness_core::keypool::KeySlot {
            label: "Account 4".into(),
            key: "kilo-acc-4".into(),
            enabled: true,
        },
    ];
    harness_core::keypool::save_slots_for_env("KILOCODE_API_KEY", &slots).unwrap();

    let err_429_body = r#"{"error":{"message":"Rate limit exceeded: free-models-per-day"}}"#;
    let resp1 = format!(
        "HTTP/1.1 429 Too Many Requests\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{err_429_body}",
        err_429_body.len()
    );
    let text = r#"{"choices":[{"delta":{"content":"Recovered on account 2!"},"finish_reason":null}]}"#;
    let done = r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
    let resp2 = sse(&[text, done]);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let captured_headers = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured_clone = Arc::clone(&captured_headers);
    tokio::spawn(async move {
        for resp in [resp1, resp2] {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 65536];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            captured_clone
                .lock()
                .await
                .push(String::from_utf8_lossy(&buf[..n]).to_string());
            sock.write_all(resp.as_bytes()).await.unwrap();
            let _ = sock.shutdown().await;
        }
    });

    let base = format!("http://{addr}");
    let mut registry = ToolRegistry::new(true);
    registry.set_cwd(&dir);
    let (_appr_tx, appr_rx) = agent::approval_channel();
    let initial_key =
        harness_core::provider::get_api_key_for_model("kilocode/kilo-auto/free").unwrap();
    assert_eq!(initial_key, "kilo-acc-1");

    let input = LoopInput {
        http: reqwest::Client::new(),
        api_key: initial_key,
        history: vec![Message::user("hello")],
        opts: ChatOptions {
            model_name: Some("kilocode/kilo-auto/free".into()),
            base_url: Some(base),
            ..Default::default()
        },
        registry,
        mcp: Arc::new(Mutex::new(Default::default())),
        approvals: appr_rx,
        subagent: None,
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(256);
    tokio::spawn(async move {
        let _ = agent::run(input, tx).await;
    });

    let mut rotations = Vec::new();
    let mut answer = String::new();
    while let Some(ev) = rx.recv().await {
        match ev {
            LoopEvent::KeyRotated(msg) => rotations.push(msg),
            LoopEvent::Content(c) => answer.push_str(&c),
            LoopEvent::Finished { .. } => break,
            LoopEvent::Failed(e) => panic!("expected failover to succeed, got failed: {e}"),
            _ => {}
        }
    }

    assert_eq!(answer, "Recovered on account 2!");
    assert_eq!(rotations.len(), 1, "expected 1 key rotation notice");
    assert!(rotations[0].contains("Account 1"));
    assert!(rotations[0].contains("Account 2"));

    let headers = captured_headers.lock().await;
    assert_eq!(headers.len(), 2);
    assert!(headers[0].contains("kilo-acc-1") || headers[0].to_lowercase().contains("bearer kilo-acc-1"));
    assert!(headers[1].contains("kilo-acc-2") || headers[1].to_lowercase().contains("bearer kilo-acc-2"));

    let summary = harness_core::keypool::pool_summary_for_env("KILOCODE_API_KEY");
    assert_eq!(summary.healthy_count, 3);
    assert_eq!(summary.active_label.as_deref(), Some("Account 2"));

    std::env::remove_var("AURA_HOME");
    std::env::remove_var("ZEROFRAME_HOME");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn steer_redirects_stream_then_queue_runs_in_order() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let server_task = tokio::spawn(async move {
        let mut held = None;
        for request in 0..8 {
            let i = request / 2;
            let (mut socket, _) = server.accept().await.unwrap();
            let mut buf = vec![0u8; 65536];
            let mut size = 0;
            let payload = loop {
                let n = socket.read(&mut buf[size..]).await.unwrap();
                assert_ne!(n, 0);
                size += n;
                let raw = String::from_utf8_lossy(&buf[..size]);
                if let Some((_, body)) = raw.split_once("\r\n\r\n") {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(body) {
                        break value;
                    }
                }
            };
            let messages = payload["messages"].as_array().unwrap();
            let last = messages.last().unwrap()["content"].as_str().unwrap();
            let expected = ["first", "first\n\nredirect", "second", "third"][i];
            if request % 2 == 0 {
                let (_, data) = last.split_once('\n').unwrap();
                let dialogue: Vec<serde_json::Value> = serde_json::from_str(data).unwrap();
                assert_eq!(dialogue.last().unwrap()["content"], expected);
                assert!(payload["tools"].is_null());
                assert!(messages[0]["content"].as_str().unwrap().contains("Check the latest user request"));
                let ready = sse(&[r#"{"choices":[{"delta":{"content":"READY"},"finish_reason":"stop"}]}"#]);
                socket.write_all(ready.as_bytes()).await.unwrap();
                continue;
            }
            assert_eq!(last, expected);
            assert!(!payload["tools"].as_array().unwrap().is_empty());
            if i == 0 {
                socket.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n").await.unwrap();
                held = Some(socket);
            } else {
                let reply = sse(&[r#"{"choices":[{"delta":{"content":"done"},"finish_reason":"stop"}]}"#]);
                socket.write_all(reply.as_bytes()).await.unwrap();
            }
        }
        drop(held);
    });
    let (_appr_tx, approvals) = agent::approval_channel();
    let input = LoopInput {
        http: reqwest::Client::new(),
        api_key: "test".into(),
        history: vec![Message::user("first")],
        opts: ChatOptions { base_url: Some(base), ..Default::default() },
        registry: ToolRegistry::new(true),
        mcp: Arc::new(Mutex::new(Default::default())),
        approvals,
        subagent: None,
    };
    let inbox = Arc::new(harness_core::inbox::Inbox::default());
    let (tx, mut rx) = tokio::sync::mpsc::channel(32);
    let run = tokio::spawn(agent::run_interactive(input, tx, inbox.clone()));
    let mut accepted = Vec::new();
    let mut answers = 0;
    tokio::time::timeout(std::time::Duration::from_secs(8), async {
        while let Some(event) = rx.recv().await {
            match event {
                LoopEvent::Content(part) if part == "partial" => {
                    for text in ["second", "redirect", "third"] {
                        assert!(inbox.submit(&mut text.to_string(), &mut vec![], false));
                    }
                    inbox.steer(inbox.preview()[1].0);
                }
                LoopEvent::TurnComplete(m) if m.role == "user" => accepted.push(m.content),
                LoopEvent::TurnComplete(_) => answers += 1,
                LoopEvent::Failed(e) => panic!("{e}"),
                LoopEvent::Finished { .. } => break,
                _ => {}
            }
        }
        server_task.await.unwrap();
        run.await.unwrap().unwrap();
    }).await.unwrap();
    assert_eq!(accepted, ["redirect", "second", "third"]);
    assert_eq!(answers, 3);
}

#[tokio::test]
async fn ambiguous_chat_stops_before_tools_even_with_full_access() {
    for response in [
        r#"{"choices":[{"delta":{"content":"ASK: Desktop chat or website?"},"finish_reason":"stop"}]}"#,
        r#"{"choices":[{"delta":{"content":"READY","tool_calls":[{"index":0,"id":"bad","type":"function","function":{"name":"list_files","arguments":"{}"}}]},"finish_reason":"tool_calls"}]}"#,
    ] {
        let base = mock_server(vec![sse(&[response])]).await;
        let (_tx, approvals) = agent::approval_channel();
        let input = LoopInput {
            http: reqwest::Client::new(),
            api_key: "test".into(),
            history: vec![Message::user("Make it zero frames, also steer and cue the button")],
            opts: ChatOptions { base_url: Some(base), ..Default::default() },
            registry: ToolRegistry::new(true),
            mcp: Arc::new(Mutex::new(Default::default())),
            approvals,
            subagent: None,
        };
        let (tx, mut rx) = tokio::sync::mpsc::channel(16);
        agent::run_interactive(input, tx, Arc::default()).await.unwrap();
        let Some(LoopEvent::TurnComplete(reply)) = rx.recv().await else {
            panic!("expected a question before any tool or streamed output");
        };
        assert_eq!(reply.role, "assistant");
        assert!(reply.content.ends_with('?'));
        if response.contains("ASK:") {
            assert_eq!(reply.content, "Desktop chat or website?");
        }
        assert!(matches!(rx.recv().await, Some(LoopEvent::Finished { rounds: 0 })));
        assert!(rx.recv().await.is_none());
    }
}
