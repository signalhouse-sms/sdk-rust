// Builds the response types through their public constructors, from outside the crate.
use serde_json::json;
use signalhouse_sms::{SignalHouseFileResponse, SignalHouseResponse};

#[test]
fn response_success_with_data() {
    let resp = SignalHouseResponse::success(200).with_data(json!({ "id": "B1" }));
    assert!(resp.success);
    assert_eq!(resp.status, 200);
    assert_eq!(resp.data, Some(json!({ "id": "B1" })));
    assert_eq!(resp.error, None);
    assert_eq!(resp.details, None);
}

#[test]
fn response_success_without_data() {
    let resp = SignalHouseResponse::success(204).with_data(None);
    assert!(resp.success);
    assert_eq!(resp.status, 204);
    assert_eq!(resp.data, None);
}

#[test]
fn response_failure_with_details() {
    let resp = SignalHouseResponse::failure(429, "Connector cap exceeded")
        .with_details(json!({ "code": "CONNECTOR_CAP_EXCEEDED", "retryAfterSeconds": 30 }));
    assert!(!resp.success);
    assert_eq!(resp.status, 429);
    assert_eq!(resp.data, None);
    assert_eq!(resp.error.as_deref(), Some("Connector cap exceeded"));
    assert_eq!(resp.details.unwrap()["retryAfterSeconds"], 30);
}

#[test]
fn response_new_sets_every_field() {
    let resp = SignalHouseResponse::new(false, 400)
        .with_data(Some(json!([])))
        .with_error(String::from("Bad request"))
        .with_details(None);
    assert!(!resp.success);
    assert_eq!(resp.status, 400);
    assert_eq!(resp.data, Some(json!([])));
    assert_eq!(resp.error.as_deref(), Some("Bad request"));
    assert_eq!(resp.details, None);
}

#[test]
fn file_response_success_keeps_bytes() {
    let resp = SignalHouseFileResponse::success(200).with_data(vec![0x25, 0x50, 0x44, 0x46]);
    assert!(resp.success);
    assert_eq!(resp.status, 200);
    assert_eq!(resp.data.as_deref(), Some(&b"%PDF"[..]));
    assert_eq!(resp.error, None);
    assert_eq!(resp.details, None);
}

#[test]
fn file_response_success_keeps_empty_file() {
    let resp = SignalHouseFileResponse::success(200).with_data(Vec::new());
    assert_eq!(resp.data, Some(Vec::new()));
}

#[test]
fn file_response_failure_with_details() {
    let resp = SignalHouseFileResponse::failure(404, "Not found")
        .with_details(json!({ "code": "NOT_FOUND" }));
    assert!(!resp.success);
    assert_eq!(resp.status, 404);
    assert_eq!(resp.data, None);
    assert_eq!(resp.error.as_deref(), Some("Not found"));
    assert_eq!(resp.details, Some(json!({ "code": "NOT_FOUND" })));
}

#[test]
fn file_response_new_has_no_optional_fields() {
    let resp = SignalHouseFileResponse::new(true, 200);
    assert!(resp.success);
    assert_eq!(resp.status, 200);
    assert_eq!(resp.data, None);
    assert_eq!(resp.error, None);
    assert_eq!(resp.details, None);
}
