//! Request-contract coverage for the expected subgroup on the agent pause and resume calls.
//! Run from sdks/rust: `cargo test --test agent_pauses`.
use serde_json::{json, Value};
use signalhouse_sms::domains::agents::PauseAgentConversationData;
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig};
use std::io::{Read, Write};
use std::net::TcpListener;

const ENDPOINT: &str = "14195550100";
const CONTACT: &str = "19185550111";
const PAUSE: &str = "PUT /agent/pauses/sms/14195550100/19185550111";
const RESUME: &str = "DELETE /agent/pauses/sms/14195550100/19185550111";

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

/// The request line without the HTTP version, e.g. `PUT /agent/pauses/...`.
fn request_line(wire: &str) -> &str {
    wire.lines().next().unwrap().rsplit_once(' ').unwrap().0
}

/// Pause with the given data; returns the request line and the JSON body.
async fn pause(
    data: PauseAgentConversationData,
    expected_subgroup_id: Option<&str>,
) -> (String, Value) {
    let (client, request) = capture_server();
    client
        .agents
        .pause_agent_conversation_with_expected_subgroup(
            "sms",
            ENDPOINT,
            CONTACT,
            &data,
            expected_subgroup_id,
            None,
        )
        .await
        .unwrap();
    let wire = request.join().unwrap();
    let (_, body) = wire.split_once("\r\n\r\n").unwrap();
    let body = serde_json::from_str(body).unwrap();
    (request_line(&wire).to_string(), body)
}

/// Resume with the given expected subgroup; returns the request line.
async fn resume_expecting(expected_subgroup_id: Option<&str>) -> String {
    let (client, request) = capture_server();
    client
        .agents
        .resume_agent_conversation_with_expected_subgroup(
            "sms",
            ENDPOINT,
            CONTACT,
            expected_subgroup_id,
            None,
        )
        .await
        .unwrap();
    request_line(&request.join().unwrap()).to_string()
}

#[tokio::test]
async fn pause_sends_the_expected_subgroup_in_the_body_only_when_set() {
    // A literal naming every pre-existing field must keep compiling.
    let data = PauseAgentConversationData {
        reason: Some("human_reply".into()),
    };
    let (line, body) = pause(data.clone(), Some("S0000001")).await;
    assert_eq!(line, PAUSE);
    assert_eq!(
        body,
        json!({ "reason": "human_reply", "expectedSubgroupId": "S0000001" })
    );
    // Sent as is, so the API refuses it.
    let (_, body) = pause(PauseAgentConversationData::default(), Some("")).await;
    assert_eq!(body, json!({ "expectedSubgroupId": "" }));

    let (client, request) = capture_server();
    client
        .agents
        .pause_agent_conversation("sms", ENDPOINT, CONTACT, &data, None)
        .await
        .unwrap();
    let wire = request.join().unwrap();
    assert_eq!(request_line(&wire), PAUSE);
    let (_, body) = wire.split_once("\r\n\r\n").unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(body).unwrap(),
        json!({ "reason": "human_reply" })
    );
}

#[tokio::test]
async fn resume_sends_the_expected_subgroup_in_the_query_only_when_set() {
    assert_eq!(
        resume_expecting(Some("S0000001")).await,
        format!("{RESUME}?expectedSubgroupId=S0000001")
    );
    // Sent as is, so the API refuses it.
    assert_eq!(
        resume_expecting(Some("")).await,
        format!("{RESUME}?expectedSubgroupId=")
    );

    let (client, request) = capture_server();
    client
        .agents
        .resume_agent_conversation("sms", ENDPOINT, CONTACT, None)
        .await
        .unwrap();
    assert_eq!(request_line(&request.join().unwrap()), RESUME);
}
