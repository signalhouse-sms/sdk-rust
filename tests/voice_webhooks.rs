//! Request-contract coverage for the voice webhooks namespace.
//! Run from sdks/rust: `cargo test --test voice_webhooks`.
use serde_json::{json, Value};
use signalhouse_sms::domains::voice::ListVoiceWebhookDeliveriesParams;
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig, SignalHouseError};
use std::io::{Read, Write};
use std::net::TcpListener;

const ENDPOINTS: &str = "/voice/api/v1/webhooks/endpoints";
const DELIVERIES: &str = "/voice/api/v1/webhooks/deliveries";
const ID: &str = "11111111-1111-4111-8111-111111111111";

/// A one-shot capture server that reads the whole request before answering.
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
        api_key: "test".into(),
        base_url: url,
    })
    .unwrap();
    (client, handle)
}

/// Run one call against a fresh capture server and return the raw request.
macro_rules! capture {
    ($client:ident => $call:expr) => {{
        let ($client, request) = capture_server();
        $call.await.unwrap();
        request.join().unwrap()
    }};
}

/// The request line, e.g. `GET /voice/api/v1/webhooks/endpoints`.
fn request_line(wire: &str) -> String {
    let mut parts = wire.lines().next().unwrap().split(' ');
    format!("{} {}", parts.next().unwrap(), parts.next().unwrap())
}

/// The JSON body after the blank line.
fn body(wire: &str) -> Value {
    serde_json::from_str(wire.split("\r\n\r\n").nth(1).unwrap()).unwrap()
}

/// A client whose transport always fails, for checks that must fail before sending.
fn offline() -> SignalHouseClient {
    SignalHouseClient::new(SignalHouseConfig {
        api_key: "test".into(),
        base_url: "http://127.0.0.1:1".into(),
    })
    .unwrap()
}

/// The parameter a client-side validation error names, or None when the call was not
/// rejected before sending.
fn missing<T>(result: Result<T, SignalHouseError>) -> Option<String> {
    match result {
        Err(SignalHouseError::Validation(name)) => Some(name),
        _ => None,
    }
}

#[tokio::test]
async fn voice_webhook_endpoints_map_to_the_webhooks_routes() {
    let endpoint = json!({
        "name": "Call log",
        "url": "https://hooks.example.com/voice",
        "eventTypes": ["call.completed", "call.missed"],
    });
    let wire = capture!(client => client.voice.webhooks.create_endpoint(&endpoint, None));
    assert_eq!(request_line(&wire), format!("POST {ENDPOINTS}"));
    assert_eq!(body(&wire), endpoint);

    let wire = capture!(client => client.voice.webhooks.list_endpoints(None));
    assert_eq!(request_line(&wire), format!("GET {ENDPOINTS}"));

    let wire = capture!(client => client.voice.webhooks.get_endpoint(ID, None));
    assert_eq!(request_line(&wire), format!("GET {ENDPOINTS}/{ID}"));

    let wire = capture!(client => client.voice.webhooks.get_endpoint("a/b", None));
    assert_eq!(request_line(&wire), format!("GET {ENDPOINTS}/a%2Fb"));

    let update = json!({ "enabled": false });
    let wire = capture!(client => client.voice.webhooks.update_endpoint(ID, &update, None));
    assert_eq!(request_line(&wire), format!("PUT {ENDPOINTS}/{ID}"));
    assert_eq!(body(&wire), update);

    let wire = capture!(client => client.voice.webhooks.rotate_endpoint_secret(ID, None));
    assert_eq!(
        request_line(&wire),
        format!("POST {ENDPOINTS}/{ID}/rotate-secret")
    );
    assert_eq!(body(&wire), json!({}));

    let wire = capture!(client => client.voice.webhooks.delete_endpoint(ID, None));
    assert_eq!(request_line(&wire), format!("DELETE {ENDPOINTS}/{ID}"));
}

#[tokio::test]
async fn update_passes_a_null_failover_url_through() {
    let update = json!({ "failoverUrl": null });
    let wire = capture!(client => client.voice.webhooks.update_endpoint(ID, &update, None));
    assert_eq!(body(&wire), update);
}

#[tokio::test]
async fn voice_webhook_deliveries_send_their_filters_as_snake_case_query_parameters() {
    let none = ListVoiceWebhookDeliveriesParams::default();
    let wire = capture!(client => client.voice.webhooks.list_deliveries(none, None));
    assert_eq!(request_line(&wire), format!("GET {DELIVERIES}"));

    let filters = ListVoiceWebhookDeliveriesParams {
        endpoint_id: Some(ID),
        event_id: Some("evt-1"),
        page: Some(2),
        limit: Some(50),
    };
    let wire = capture!(client => client.voice.webhooks.list_deliveries(filters, None));
    assert_eq!(
        request_line(&wire),
        format!("GET {DELIVERIES}?endpoint_id={ID}&event_id=evt-1&page=2&limit=50")
    );
}

#[tokio::test]
async fn voice_webhook_endpoints_require_their_parameters() {
    let client = offline();
    let webhooks = &client.voice.webhooks;
    let null = Value::Null;
    let update = json!({ "enabled": false });

    let result = webhooks.create_endpoint(&null, None).await;
    assert_eq!(missing(result).as_deref(), Some("endpointData"));
    let result = webhooks.get_endpoint("", None).await;
    assert_eq!(missing(result).as_deref(), Some("id"));
    let result = webhooks.update_endpoint("", &update, None).await;
    assert_eq!(missing(result).as_deref(), Some("id"));
    let result = webhooks.update_endpoint(ID, &null, None).await;
    assert_eq!(missing(result).as_deref(), Some("endpointData"));
    let result = webhooks.delete_endpoint("", None).await;
    assert_eq!(missing(result).as_deref(), Some("id"));
    let result = webhooks.rotate_endpoint_secret("", None).await;
    assert_eq!(missing(result).as_deref(), Some("id"));
}
