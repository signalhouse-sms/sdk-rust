//! Error responses expose the API body's `details` field without changing `error`.
//! Run from sdks/rust: `cargo test --test error_details`.
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig, SignalHouseResponse};
use std::io::{Read, Write};
use std::net::TcpListener;

/// Send one request to a server that answers with the given status and JSON body.
async fn respond(status: u16, body: &str) -> SignalHouseResponse {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let reply = format!(
        "HTTP/1.1 {status} Error\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut wire: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let size = match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(size) => size,
            };
            wire.extend_from_slice(&chunk[..size]);
            if let Some(end) = wire.windows(4).position(|w| w == b"\r\n\r\n") {
                let head = String::from_utf8_lossy(&wire[..end]).to_lowercase();
                let length = head
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .map(|v| v.trim().parse::<usize>().unwrap())
                    .unwrap_or(0);
                if wire.len() >= end + 4 + length {
                    break;
                }
            }
        }
        stream.write_all(reply.as_bytes()).unwrap();
    });
    let client = SignalHouseClient::new(SignalHouseConfig {
        api_key: "test".into(),
        base_url: url,
    })
    .unwrap();
    let resp = client
        .verify
        .check_sim_swap("+12025550123", None, None, None)
        .await
        .unwrap();
    handle.join().unwrap();
    resp
}

#[tokio::test]
async fn cap_exceeded_429_surfaces_details() {
    let body = r#"{"error":"Connector cap exceeded","details":{"code":"CONNECTOR_CAP_EXCEEDED","cap":"hourly","limit":100,"retryAfterSeconds":1800}}"#;
    let resp = respond(429, body).await;
    assert!(!resp.success);
    assert_eq!(resp.status, 429);
    assert_eq!(resp.error.as_deref(), Some(body));
    let details = resp.details.unwrap();
    assert_eq!(details["code"], "CONNECTOR_CAP_EXCEEDED");
    assert_eq!(details["retryAfterSeconds"], 1800);
}

#[tokio::test]
async fn cap_unavailable_503_surfaces_details() {
    let body = r#"{"error":"Cap check unavailable","details":{"code":"CONNECTOR_CAP_UNAVAILABLE","retryAfterSeconds":30}}"#;
    let resp = respond(503, body).await;
    assert_eq!(resp.status, 503);
    assert_eq!(resp.error.as_deref(), Some(body));
    let details = resp.details.unwrap();
    assert_eq!(details["code"], "CONNECTOR_CAP_UNAVAILABLE");
    assert_eq!(details["retryAfterSeconds"], 30);
}

#[tokio::test]
async fn error_body_without_details_leaves_details_none() {
    let body = r#"{"error":"Bad thing"}"#;
    let resp = respond(400, body).await;
    assert_eq!(resp.error.as_deref(), Some(body));
    assert!(resp.details.is_none());
}
