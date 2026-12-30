//! Request-contract coverage for the insights namespace.
//! Run from sdks/rust: `cargo test --test insights`.
use signalhouse_sms::domains::insights::{
    GetInsightReportParams, GetReplyInsightsParams, GetVoiceInsightsParams,
};
use signalhouse_sms::{
    RequestOptions, SignalHouseClient, SignalHouseConfig, SignalHouseError, SignalHouseResponse,
};
use std::io::{Read, Write};
use std::net::TcpListener;

/// A one-shot capture server that reads the request head before answering.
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
            if wire.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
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

/// The request line, e.g. `GET /insights?level=account`.
fn request_line(wire: &str) -> String {
    let mut parts = wire.lines().next().unwrap().split(' ');
    format!("{} {}", parts.next().unwrap(), parts.next().unwrap())
}

/// A client whose transport always fails, for checks that must fail before sending.
fn offline() -> SignalHouseClient {
    SignalHouseClient::new(SignalHouseConfig {
        api_key: "test".into(),
        base_url: "http://127.0.0.1:1".into(),
    })
    .unwrap()
}

/// True when the call was rejected client-side for the named parameter, before any transport.
fn rejected(result: Result<SignalHouseResponse, SignalHouseError>, field: &str) -> bool {
    matches!(result, Err(SignalHouseError::Validation(name)) if name == field)
}

#[tokio::test]
async fn get_insight_report_sends_level_id_and_window() {
    let options = RequestOptions {
        token: Some("session".into()),
        ..Default::default()
    };
    let wire = capture!(client => client.insights.get_insight_report(
        GetInsightReportParams {
            group_id: Some("G0000001"),
            level: Some("campaign"),
            id: Some("CABC123"),
            window_days: Some(30),
            ..Default::default()
        },
        Some(&options)
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights?groupId=G0000001&level=campaign&id=CABC123&windowDays=30"
    );
    assert!(wire
        .to_lowercase()
        .contains("\r\nauthorization: bearer session\r\n"));

    let wire = capture!(client => client.insights.get_insight_report(
        GetInsightReportParams {
            group_id: Some("G0000001"),
            level: Some("account"),
            ..Default::default()
        },
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights?groupId=G0000001&level=account"
    );

    let wire = capture!(client => client.insights.get_insight_report(
        GetInsightReportParams {
            group_id: Some("G0000001"),
            level: Some("account"),
            window_days: Some(7),
            start_date: Some("2026-12-01"),
            end_date: Some("2026-12-07"),
            date_bounds: Some("day"),
            ..Default::default()
        },
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights?groupId=G0000001&level=account&windowDays=7&startDate=2026-12-01&endDate=2026-12-07&dateBounds=day"
    );

    assert!(rejected(
        offline()
            .insights
            .get_insight_report(
                GetInsightReportParams {
                    group_id: Some("G0000001"),
                    ..Default::default()
                },
                None
            )
            .await,
        "level"
    ));
}

#[tokio::test]
async fn get_reply_insights_joins_filter_lists_and_repeats_carrier() {
    let wire = capture!(client => client.insights.get_reply_insights(
        GetReplyInsightsParams {
            group_id: Some("G0000001"),
            start_date: Some("2026-12-01"),
            end_date: Some("2026-12-07"),
            date_bounds: Some("exact"),
            subgroup_id: Some("S0000001"),
            brand_id: Some("BABC123"),
            campaign_id: Some("CABC123,CDEF456"),
            phone_number: Some("+15555550100"),
            carrier: &["AT&T Wireless", "Carrier, Inc."],
            channel: Some("tenDLC,tollFree"),
            region: Some("US"),
        },
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights/replies?groupId=G0000001&startDate=2026-12-01&endDate=2026-12-07&dateBounds=exact\
         &subgroupId=S0000001&brandId=BABC123&campaignId=CABC123%2CCDEF456&phoneNumber=%2B15555550100\
         &channel=tenDLC%2CtollFree&region=US&carrier=AT%26T%20Wireless&carrier=Carrier%2C%20Inc."
    );

    let wire = capture!(client => client.insights.get_reply_insights(
        GetReplyInsightsParams {
            group_id: Some("G0000001"),
            ..Default::default()
        },
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights/replies?groupId=G0000001"
    );
}

#[tokio::test]
async fn get_message_insight_sends_id_and_needs_it() {
    let wire = capture!(client => client.insights.get_message_insight(
        "6750f1c2a1b2c3d4e5f60718",
        Some("G0000001"),
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights/message?groupId=G0000001&id=6750f1c2a1b2c3d4e5f60718"
    );
    assert!(rejected(
        offline()
            .insights
            .get_message_insight("", Some("G0000001"), None)
            .await,
        "id"
    ));
}

#[tokio::test]
async fn get_voice_insights_sends_its_periods_and_filters() {
    let wire = capture!(client => client.insights.get_voice_insights(
        GetVoiceInsightsParams {
            group_id: Some("G0000001"),
            start_date: Some("2026-12-08"),
            end_date: Some("2026-12-14"),
            previous_start_date: Some("2026-12-01"),
            previous_end_date: Some("2026-12-07"),
            direction: Some("OUTBOUND"),
            call_source: Some("AI_VOICE"),
            subgroup_id: Some("S0000001"),
            number: Some("+15555550100"),
            carrier: Some("AT&T Wireless"),
        },
        None
    ));
    assert_eq!(
        request_line(&wire),
        "GET /insights/voice?groupId=G0000001&startDate=2026-12-08&endDate=2026-12-14&previousStartDate=2026-12-01\
         &previousEndDate=2026-12-07&direction=OUTBOUND&callSource=AI_VOICE&subgroupId=S0000001\
         &number=%2B15555550100&carrier=AT%26T%20Wireless"
    );
}
