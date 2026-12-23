//! Request-contract coverage for `max_queue_seconds` on the send methods.
//! Run from sdks/rust: `cargo test --test max_queue_seconds`.
use serde_json::json;
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig};
use std::io::{Read, Write};
use std::net::TcpListener;

/// A one-shot capture server that reads the whole request before answering.
fn capture_server() -> (SignalHouseClient, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_millis(500)))
            .unwrap();
        let mut wire: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        // The read timeout ends the request: the client is then waiting for the reply.
        while let Ok(size) = stream.read(&mut chunk) {
            if size == 0 {
                break;
            }
            wire.extend_from_slice(&chunk[..size]);
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
            .unwrap();
        String::from_utf8_lossy(&wire).into_owned()
    });
    let client = SignalHouseClient::new(SignalHouseConfig {
        api_key: "test".into(),
        base_url: url,
    })
    .unwrap();
    (client, handle)
}

#[tokio::test]
async fn max_queue_seconds_goes_on_the_wire_only_when_set() {
    let to = json!(["15550000002"]);
    let numbers = vec!["15550000002".to_string()];
    for limit in [Some(120u32), None] {
        let (client, request) = capture_server();
        client
            .messages
            .send_sms_with_max_queue_seconds(
                "15550000001",
                &to,
                "hi",
                None,
                false,
                false,
                limit,
                None,
            )
            .await
            .unwrap();
        let wire = request.join().unwrap();
        assert_eq!(wire.contains("\"maxQueueSeconds\":120"), limit.is_some());
        assert_eq!(wire.contains("maxQueueSeconds"), limit.is_some());

        let (client, request) = capture_server();
        client
            .messages
            .send_mms_with_max_queue_seconds(
                "15550000001",
                &numbers,
                "hi",
                None,
                None,
                false,
                true,
                false,
                limit,
                None,
                None,
            )
            .await
            .unwrap();
        let wire = request.join().unwrap();
        assert_eq!(
            wire.contains("name=\"maxQueueSeconds\"\r\n\r\n120"),
            limit.is_some()
        );
        assert_eq!(wire.contains("maxQueueSeconds"), limit.is_some());
    }
}
