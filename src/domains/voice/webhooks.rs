use std::sync::Arc;

use reqwest::Method;
use serde_json::{json, Value};

use crate::client::HttpClient;
use crate::error::SignalHouseError;
use crate::request_options::RequestOptions;
use crate::response::SignalHouseResponse;

/// Optional filters for [`VoiceWebhooksDomain::list_deliveries`].
///
/// All fields are optional. None-valued (and empty) fields are omitted from
/// the query string. They are sent as the snake_case query keys the Voice
/// service `/voice/api/v1/webhooks/deliveries` API expects: `endpoint_id`,
/// `event_id`, `page` and `limit`.
#[derive(Debug, Default)]
pub struct ListVoiceWebhookDeliveriesParams<'a> {
    /// Only deliveries to this endpoint.
    pub endpoint_id: Option<&'a str>,
    /// Only attempts for this event (the `meta.event_id` of a delivery).
    pub event_id: Option<&'a str>,
    /// Page number, from 1.
    pub page: Option<u32>,
    /// Page size, 1-100 (default 20).
    pub limit: Option<u32>,
}

/// Voice webhooks — the endpoints the Voice service sends call, recording and
/// conference events to.
///
/// Events cover every call on the account, however the number is routed
/// (softphone, forwarding, call flows, programmable call control). Each
/// delivery is signed exactly like the messaging API's webhooks:
/// `X-SignalHouse-Signature` is the hex HMAC-SHA256 of
/// `"<X-SignalHouse-Timestamp>.<raw body>"`, keyed with the endpoint's signing
/// secret.
///
/// Routes are mounted under `/voice/api/v1/webhooks` on the Voice service.
/// Accessed via `client.voice.webhooks`.
pub struct VoiceWebhooksDomain {
    http: Arc<HttpClient>,
}

impl VoiceWebhooksDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Register an endpoint. The response includes its signing secret, shown
    /// only here and on [`VoiceWebhooksDomain::rotate_endpoint_secret`].
    ///
    /// `endpoint_data` keys (camelCase): `name` (a label, 1-255 characters),
    /// `url` (where to send events: a public http(s) URL), `failoverUrl`
    /// (optional; tried when `url` doesn't accept an event, and a delivery
    /// there counts as delivered), `eventTypes` (the events to send, e.g.
    /// `["call.completed", "call.missed", "recording.ready"]`) and
    /// `timeoutSeconds` (optional; seconds to wait for a response, 1-60,
    /// default 30; at most 10 are used per attempt). Call events:
    /// `call.ringing`, `call.answered`, `call.completed`, `call.failed`,
    /// `call.busy`, `call.no_answer`, `call.canceled`, `call.missed`. Also
    /// `gather.ended`, `recording.ready`, `recording.completed`,
    /// `transcription.completed`, `conference.created`,
    /// `conference.participant.joined`, `conference.participant.left`,
    /// `conference.ended`. A `null` `endpoint_data` fails before sending.
    /// Returns
    /// `{ success, data: { id, name, url, failoverUrl, eventTypes, enabled,
    /// timeoutSeconds, signingSecret, createdAt, updatedAt } }` (201).
    ///
    /// **POST** `/voice/api/v1/webhooks/endpoints`
    pub async fn create_endpoint(
        &self,
        endpoint_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        if endpoint_data.is_null() {
            return Err(SignalHouseError::Validation("endpointData".to_string()));
        }
        self.http
            .request_json(
                "/voice/api/v1/webhooks/endpoints",
                Method::POST,
                Some(endpoint_data),
                options,
            )
            .await
    }

    /// List the account's endpoints (without signing secrets). Returns
    /// `{ success, data: [{ id, name, url, failoverUrl, eventTypes, enabled,
    /// timeoutSeconds, deliveryCount, createdAt, updatedAt }] }`.
    ///
    /// **GET** `/voice/api/v1/webhooks/endpoints`
    pub async fn list_endpoints(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json(
                "/voice/api/v1/webhooks/endpoints",
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Get one endpoint and its 20 most recent delivery attempts (without its
    /// signing secret). Returns `{ success, data: { ...endpoint, deliveries:
    /// [{ id, eventId, attempt, responseStatus, deliveredAt }] } }`.
    ///
    /// **GET** `/voice/api/v1/webhooks/endpoints/:id`
    pub async fn get_endpoint(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        self.http
            .request_json(
                &format!("/voice/api/v1/webhooks/endpoints/{}", safe),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Change an endpoint. Only the fields given change.
    ///
    /// `endpoint_data` keys (camelCase, all optional): `name` (a new label),
    /// `url` (a new URL), `failoverUrl` (a new failover URL, or `null` to
    /// remove it), `eventTypes` (the events to send; replaces the list),
    /// `enabled` (`false` stops deliveries without deleting the endpoint) and
    /// `timeoutSeconds` (seconds to wait for a response, 1-60). A `null`
    /// `endpoint_data` fails before sending. Returns
    /// `{ success, data: { ...endpoint } }`.
    ///
    /// **PUT** `/voice/api/v1/webhooks/endpoints/:id`
    pub async fn update_endpoint(
        &self,
        id: &str,
        endpoint_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        if endpoint_data.is_null() {
            return Err(SignalHouseError::Validation("endpointData".to_string()));
        }
        let safe = urlencoding::encode(id);
        self.http
            .request_json(
                &format!("/voice/api/v1/webhooks/endpoints/{}", safe),
                Method::PUT,
                Some(endpoint_data),
                options,
            )
            .await
    }

    /// Delete an endpoint and its delivery history. Returns
    /// `{ success, data: { deleted: true } }`.
    ///
    /// **DELETE** `/voice/api/v1/webhooks/endpoints/:id`
    pub async fn delete_endpoint(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        self.http
            .request_json(
                &format!("/voice/api/v1/webhooks/endpoints/{}", safe),
                Method::DELETE,
                None,
                options,
            )
            .await
    }

    /// Replace an endpoint's signing secret. The old secret stops working
    /// immediately. Returns `{ success, data: { id, name, signingSecret } }`.
    ///
    /// Sends an empty JSON object: the client always declares JSON, and the
    /// Voice service rejects a JSON request with no body.
    ///
    /// **POST** `/voice/api/v1/webhooks/endpoints/:id/rotate-secret`
    pub async fn rotate_endpoint_secret(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        let body = json!({});
        self.http
            .request_json(
                &format!("/voice/api/v1/webhooks/endpoints/{}/rotate-secret", safe),
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }

    /// List delivery attempts, newest first: the request sent and the response
    /// received. Returns `{ success, data: [{ id, webhookEndpointId, eventId,
    /// attempt, requestHeaders, requestBody, responseStatus, responseBody,
    /// deliveredAt, webhookEndpoint }], page, limit, total }`.
    ///
    /// **GET** `/voice/api/v1/webhooks/deliveries`
    pub async fn list_deliveries(
        &self,
        params: ListVoiceWebhookDeliveriesParams<'_>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let endpoint_id = params.endpoint_id.filter(|v| !v.is_empty());
        let event_id = params.event_id.filter(|v| !v.is_empty());
        let qs = HttpClient::get_query_string(&[
            ("endpoint_id", endpoint_id.map(String::from)),
            ("event_id", event_id.map(String::from)),
            ("page", params.page.map(|p| p.to_string())),
            ("limit", params.limit.map(|l| l.to_string())),
        ]);
        self.http
            .request_json(
                &format!("/voice/api/v1/webhooks/deliveries{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }
}
