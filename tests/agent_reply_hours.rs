//! Request-contract coverage for an SMS agent's reply hours.
//! Run from sdks/rust: `cargo test --test agent_reply_hours`.
use serde_json::{from_value, json, to_value};
use signalhouse_sms::domains::agents::{AgentReplyHours, UpsertAgentChannelSettingData};

#[test]
fn reply_hours_are_omitted_set_or_cleared() {
    let body = |reply_hours| {
        to_value(UpsertAgentChannelSettingData {
            reply_hours,
            ..Default::default()
        })
        .unwrap()
    };
    assert_eq!(body(None), json!({}));
    assert_eq!(body(Some(None)), json!({ "replyHours": null }));
    assert_eq!(
        body(Some(Some(AgentReplyHours {
            start: "09:00".into(),
            end: "17:00".into(),
            days: vec!["monday".into()],
        }))),
        json!({ "replyHours": { "start": "09:00", "end": "17:00", "days": ["monday"] } })
    );
}

#[test]
fn reply_hours_survive_a_json_round_trip() {
    for body in [
        json!({}),
        json!({ "replyHours": null }),
        json!({ "replyHours": { "start": "09:00", "end": "17:00", "days": ["monday"] } }),
    ] {
        let data: UpsertAgentChannelSettingData = from_value(body.clone()).unwrap();
        assert_eq!(to_value(data).unwrap(), body);
    }
}
