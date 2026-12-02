//! Request-contract coverage for the users list filters and filter options.
//! Run from sdks/rust: `cargo test` and `cargo test --features admin`.
use signalhouse_sms::{SignalHouseClient, SignalHouseConfig};
use std::io::{Read, Write};
use std::net::TcpListener;

/// Placeholder credential for the local test server.
const TEST_KEY: &str = "test";

/// A one-shot capture server: returns the client pointed at it and the raw request it receives.
fn capture_server() -> (SignalHouseClient, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut buffer = vec![0; 16384];
        let size = stream.read(&mut buffer).unwrap();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
            .unwrap();
        String::from_utf8(buffer[..size].to_vec()).unwrap()
    });
    let client = SignalHouseClient::new(SignalHouseConfig {
        api_key: TEST_KEY.into(),
        base_url: url,
    })
    .unwrap();
    (client, handle)
}

/// The request line's target, e.g. `/user?status=active`.
fn target(wire: &str) -> String {
    wire.lines()
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .to_string()
}

const FILTERS: &str = "groupIds=G1&groupIds=G2&subgroupIds=S1&status=active&status=inactive";

#[tokio::test]
async fn get_users_with_filters_sends_each_list_value_as_its_own_key() {
    let (client, request) = capture_server();
    client
        .users
        .get_users_with_filters(
            None,
            None,
            None,
            &["G1", "G2"],
            &["S1"],
            &["active", "inactive"],
            None,
        )
        .await
        .unwrap();
    assert_eq!(target(&request.join().unwrap()), format!("/user?{FILTERS}"));
}

#[tokio::test]
async fn get_users_without_filters_is_unchanged() {
    let (client, request) = capture_server();
    client
        .users
        .get_users(None, Some("G1"), None, None)
        .await
        .unwrap();
    assert_eq!(target(&request.join().unwrap()), "/user?groupId=G1");
}

#[cfg(feature = "admin")]
#[tokio::test]
async fn admin_get_users_with_filters_sends_each_list_value_as_its_own_key() {
    let (client, request) = capture_server();
    client
        .users
        .get_users_admin_with_filters(
            None,
            None,
            &["G1", "G2"],
            &["S1"],
            &["active", "inactive"],
            None,
        )
        .await
        .unwrap();
    assert_eq!(target(&request.join().unwrap()), format!("/user?{FILTERS}"));
}

#[cfg(feature = "admin")]
#[tokio::test]
async fn get_user_filter_options_sends_search_and_limit() {
    let (client, request) = capture_server();
    client
        .users
        .get_user_filter_options(Some("acme"), Some(50), None)
        .await
        .unwrap();
    assert_eq!(
        target(&request.join().unwrap()),
        "/user/filter-options?search=acme&limit=50"
    );

    let (client, request) = capture_server();
    client
        .users
        .get_user_filter_options(None, None, None)
        .await
        .unwrap();
    assert_eq!(target(&request.join().unwrap()), "/user/filter-options");
}
