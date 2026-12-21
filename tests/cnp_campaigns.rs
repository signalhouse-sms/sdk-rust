//! Checks the method, path and query the customer CNP campaign list sends, and that a missing group fails before
//! anything is sent. Run from sdks/rust: `cargo test --test cnp_campaigns`.
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig, SignalHouseError};
use std::io::{Read, Write};
use std::net::TcpListener;

/// Placeholder credential for the local test server.
const TEST_KEY: &str = "test";

/// A one-shot capture server that reads the whole request, body included, then answers 200 with `{}`.
fn capture_server() -> (SignalHouseClient, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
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
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
            .unwrap();
        String::from_utf8_lossy(&wire).into_owned()
    });
    let client = SignalHouseClient::new(SignalHouseConfig {
        api_key: TEST_KEY.into(),
        base_url: url,
    })
    .unwrap();
    (client, handle)
}

/// A client whose transport always fails, for checks that must fail before sending.
fn offline() -> SignalHouseClient {
    SignalHouseClient::new(SignalHouseConfig {
        api_key: TEST_KEY.into(),
        base_url: "http://127.0.0.1:1".into(),
    })
    .unwrap()
}

/// The request line's method and target, e.g. `GET /campaign/cnp/group/G0000001`.
fn request_line(wire: &str) -> String {
    let mut parts = wire.lines().next().unwrap().split(' ');
    format!("{} {}", parts.next().unwrap(), parts.next().unwrap())
}

#[tokio::test]
async fn get_group_cnp_campaigns_reads_the_encoded_group_with_paging() {
    let (client, request) = capture_server();
    client
        .campaigns
        .get_group_cnp_campaigns("G/1", Some(2), Some(50), None)
        .await
        .unwrap();
    assert_eq!(
        request_line(&request.join().unwrap()),
        "GET /campaign/cnp/group/G%2F1?page=2&limit=50"
    );
}

#[tokio::test]
async fn get_group_cnp_campaigns_requires_a_group() {
    let result = offline()
        .campaigns
        .get_group_cnp_campaigns("", None, None, None)
        .await;
    assert!(matches!(result, Err(SignalHouseError::Validation(name)) if name == "groupId"));
}
