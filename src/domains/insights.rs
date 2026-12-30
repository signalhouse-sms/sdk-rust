use std::sync::Arc;

use reqwest::Method;

use crate::client::HttpClient;
use crate::error::SignalHouseError;
use crate::request_options::RequestOptions;
use crate::response::SignalHouseResponse;

/// Insights domain -- AI Insights reads on `/insights`: reports, what replies were about, and the
/// AI read of one message.
///
/// Rates in every response are percentages, unrounded. `responseRate` is replies per 100 sends, so
/// it goes above 100 when replies outnumber sends. Text with emphasis is
/// `{ text, highlights }`, each highlight a `{ start, end }` range counted in Unicode code points
/// (end exclusive), so slice it by `char`, not by byte. The routes return 404 until AI Insights is
/// enabled on the API.
pub struct InsightsDomain {
    http: Arc<HttpClient>,
}

/// Parameters for [`InsightsDomain::get_insight_report`].
#[derive(Debug, Default)]
pub struct GetInsightReportParams<'a> {
    /// The Group ID.
    pub group_id: Option<&'a str>,
    /// What the report covers: `"account"`, `"subgroup"`, `"brand"` or `"campaign"`. Required.
    pub level: Option<&'a str>,
    /// The subgroup, brand or campaign ID. Required below the account level; `None` for account.
    pub id: Option<&'a str>,
    /// The period in days: 1, 7 or 30. `None`: 7. With `start_date` and `end_date`, the length
    /// they must span, give or take an hour: send 1 or 30 for a range of that length.
    pub window_days: Option<u32>,
    /// Start of the period on your own dates (ISO-8601 date or timestamp), not in the future.
    /// Send it with `end_date`, or neither. A date names a whole UTC day; for your own day, send
    /// timestamps with your UTC offset and `date_bounds` `"exact"`.
    pub start_date: Option<&'a str>,
    /// End of the period, inclusive (ISO-8601 date or timestamp): no later than the end of today,
    /// and in `"exact"` mode not a midnight (end at 23:59:59.999). In `"exact"` mode its UTC
    /// offset sets the days of the daily trend.
    pub end_date: Option<&'a str>,
    /// `"day"` (each date widened to its whole UTC day) or `"exact"` (each timestamp as sent).
    /// `None`: `"day"`. Only with `start_date` and `end_date`.
    pub date_bounds: Option<&'a str>,
}

/// Parameters for [`InsightsDomain::get_reply_insights`].
///
/// `subgroup_id`, `brand_id`, `campaign_id`, `phone_number` and `channel` each accept a single
/// value or a comma-separated list. `carrier` takes one name per entry.
#[derive(Debug, Default)]
pub struct GetReplyInsightsParams<'a> {
    /// The Group ID.
    pub group_id: Option<&'a str>,
    /// Start of the range (ISO-8601 date or timestamp). Required by the API.
    pub start_date: Option<&'a str>,
    /// End of the range (ISO-8601 date or timestamp). Required by the API. The range is at most 31 days.
    pub end_date: Option<&'a str>,
    /// `"day"` (each date widened to its whole UTC day) or `"exact"` (each timestamp as sent). `None`: `"day"`.
    pub date_bounds: Option<&'a str>,
    /// Filter by subgroup.
    pub subgroup_id: Option<&'a str>,
    /// Filter by brand.
    pub brand_id: Option<&'a str>,
    /// Filter by campaign.
    pub campaign_id: Option<&'a str>,
    /// Filter by your sending number.
    pub phone_number: Option<&'a str>,
    /// Filter replies by carrier. Each name is sent as its own `carrier` key, because a comma is
    /// read as part of the carrier name. An empty slice sends no `carrier` key.
    pub carrier: &'a [&'a str],
    /// Filter by channel: tenDLC, virtualLongCode, alphanumeric, tollFree, shortCode or p2p.
    pub channel: Option<&'a str>,
    /// Filter by region, as on [`MessagesDomain::get_analytics`](crate::domains::messages::MessagesDomain::get_analytics).
    pub region: Option<&'a str>,
}

/// Parameters for [`InsightsDomain::get_voice_insights`].
#[derive(Debug, Default)]
pub struct GetVoiceInsightsParams<'a> {
    /// The Group ID.
    pub group_id: Option<&'a str>,
    /// Start of the period (ISO-8601 date or timestamp). Required by the API. A timestamp is used as
    /// sent; a date names its whole UTC day.
    pub start_date: Option<&'a str>,
    /// End of the period, inclusive (ISO-8601 date or timestamp). Required by the API.
    pub end_date: Option<&'a str>,
    /// Start of the period to compare with. Send it with `previous_end_date`, or neither. `None`:
    /// the same length of time just before `start_date`.
    pub previous_start_date: Option<&'a str>,
    /// End of the period to compare with, inclusive; before `start_date`.
    pub previous_end_date: Option<&'a str>,
    /// Only `"INBOUND"` or `"OUTBOUND"` calls. `None`: both.
    pub direction: Option<&'a str>,
    /// Filter by call source, a comma-separated list like `"AI_VOICE,WEBRTC"`.
    pub call_source: Option<&'a str>,
    /// Filter by subgroup.
    pub subgroup_id: Option<&'a str>,
    /// Filter by phone number: matches part of either side of the call.
    pub number: Option<&'a str>,
    /// Filter by carrier.
    pub carrier: Option<&'a str>,
}

impl InsightsDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Get the AI Insights report for one campaign, brand, subgroup or the whole account, over 1, 7
    /// or 30 days: the last ones, or your own dates with `start_date` and `end_date`. `status` is
    /// `ready` with figures, `collecting` while the scope has too little traffic or history, and
    /// `disabled` when AI Insights are off for the group. Without `start_date` and `end_date`,
    /// figures come from the hourly report (UTC days); `generatedAt` says when they were computed.
    /// With them, figures are read for your own dates and kept for 1 minute; if they are not read
    /// within 3 seconds, the server is too busy to read them, or the read fails, the hourly report
    /// comes back instead, with its own window and UTC trend days. With no hourly report yet, a
    /// `collecting` report comes back on your dates.
    ///
    /// **Roles:** api, admin, developer, billing, user.
    ///
    /// **GET** `/insights`
    pub async fn get_insight_report(
        &self,
        params: GetInsightReportParams<'_>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("level", params.level)])?;
        let qs = HttpClient::get_query_string(&[
            ("groupId", params.group_id.map(String::from)),
            ("level", params.level.map(String::from)),
            ("id", params.id.map(String::from)),
            ("windowDays", params.window_days.map(|d| d.to_string())),
            ("startDate", params.start_date.map(String::from)),
            ("endDate", params.end_date.map(String::from)),
            ("dateBounds", params.date_bounds.map(String::from)),
        ]);
        self.http
            .request_json(&format!("/insights{}", qs), Method::GET, None, options)
            .await
    }

    /// Get what the replies in a date range were about, with the same filters as
    /// `messages.get_analytics`: counts, reply sentiment, themes by intent and up to 3 notable
    /// items, read live on every request. `status` is `ready` from 200 scored replies,
    /// `collecting` below that, and `disabled` when AI Insights are off for the group.
    ///
    /// **Roles:** api, admin, developer, billing, user.
    ///
    /// **GET** `/insights/replies`
    pub async fn get_reply_insights(
        &self,
        params: GetReplyInsightsParams<'_>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let mut query = vec![
            ("groupId", params.group_id.map(String::from)),
            ("startDate", params.start_date.map(String::from)),
            ("endDate", params.end_date.map(String::from)),
            ("dateBounds", params.date_bounds.map(String::from)),
            ("subgroupId", params.subgroup_id.map(String::from)),
            ("brandId", params.brand_id.map(String::from)),
            ("campaignId", params.campaign_id.map(String::from)),
            ("phoneNumber", params.phone_number.map(String::from)),
            ("channel", params.channel.map(String::from)),
            ("region", params.region.map(String::from)),
        ];
        query.extend(
            params
                .carrier
                .iter()
                .map(|name| ("carrier", Some(name.to_string()))),
        );
        let qs = HttpClient::get_query_string(&query);
        self.http
            .request_json(
                &format!("/insights/replies{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Get the AI read of one message, made live on every request. A reply gets its intent and,
    /// when matched, the message it answered; a sent message gets its template's figures for the
    /// last 7 days and the traits that work for or against it. `status` is `ready` or `disabled`.
    /// `id` is the message's `_id`.
    ///
    /// **Roles:** api, admin, developer, billing, user.
    ///
    /// **GET** `/insights/message`
    pub async fn get_message_insight(
        &self,
        id: &str,
        group_id: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let qs = HttpClient::get_query_string(&[
            ("groupId", group_id.map(String::from)),
            ("id", Some(id.to_string())),
        ]);
        self.http
            .request_json(
                &format!("/insights/message{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Get what needs attention on a group's calls in a period, against the period before it:
    /// alerts, worst first, and a short AI summary of them. `status` is `ready`, `collecting` while
    /// the period has fewer than `minCalls` calls, and `disabled` when voice insights are off for the
    /// group.
    ///
    /// **Roles:** api, admin, developer, billing, user.
    ///
    /// **GET** `/insights/voice`
    pub async fn get_voice_insights(
        &self,
        params: GetVoiceInsightsParams<'_>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let qs = HttpClient::get_query_string(&[
            ("groupId", params.group_id.map(String::from)),
            ("startDate", params.start_date.map(String::from)),
            ("endDate", params.end_date.map(String::from)),
            (
                "previousStartDate",
                params.previous_start_date.map(String::from),
            ),
            (
                "previousEndDate",
                params.previous_end_date.map(String::from),
            ),
            ("direction", params.direction.map(String::from)),
            ("callSource", params.call_source.map(String::from)),
            ("subgroupId", params.subgroup_id.map(String::from)),
            ("number", params.number.map(String::from)),
            ("carrier", params.carrier.map(String::from)),
        ]);
        self.http
            .request_json(
                &format!("/insights/voice{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }
}
