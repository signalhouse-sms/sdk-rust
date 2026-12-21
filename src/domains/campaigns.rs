use std::sync::Arc;

use reqwest::multipart::{Form, Part};
use reqwest::Method;
use serde_json::{json, Value};

use crate::client::HttpClient;
use crate::error::SignalHouseError;
use crate::request_options::RequestOptions;
use crate::response::SignalHouseResponse;

/// Filters for [`CampaignsDomain::list_campaigns`]. Unset fields are left out of the query string.
#[derive(Debug, Default)]
pub struct ListCampaignsParams<'a> {
    pub id: Option<&'a str>,
    pub brand_id: Option<&'a str>,
    pub subgroup_id: Option<&'a str>,
    pub group_id: Option<&'a str>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub status: Option<&'a str>,
    /// `TEN_DLC`, `TOLL_FREE` or `SHORT_CODE`.
    pub registration_type: Option<&'a str>,
    /// Search terms, each sent as its own `search` key; every term must match. At most 5 terms, each 3 to 100 characters.
    pub search: &'a [&'a str],
    /// `Some(true)` with `group_id`, `page` and `limit` returns `{ data, total, page, limit, totalPages }` instead of the
    /// array.
    pub include_total: Option<bool>,
    /// With `group_id`, or on a staff read of all campaigns: `createdAt`, `campaignId`, `brandId`, `groupId`,
    /// `subgroupId`, `usecase` or `status`. Unset keeps a group's list in `campaignId` order.
    pub sort_by: Option<&'a str>,
    /// Direction of `sort_by`: `asc`, or `desc` (the API default).
    pub sort_order: Option<&'a str>,
}

/// Campaigns domain -- 10DLC campaign registration and management.
pub struct CampaignsDomain {
    http: Arc<HttpClient>,
}

impl CampaignsDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Get a list of campaigns with optional filters.
    ///
    /// **GET** `/campaign?...`
    ///
    /// `registration_type` optionally filters by `"TEN_DLC"`, `"TOLL_FREE"`, or `"SHORT_CODE"`.
    ///
    /// Every record carries a `sentiment` object -- trailing 7-day and 30-day inbound reply sentiment,
    /// refreshed periodically from analytics rather than computed per request: `{ sevenDay, thirtyDay,
    /// updatedAt }`, each window being `{ score, label, scoredCount, positive, neutral, negative }`. The
    /// object is always present and fully populated, so it can be read without a presence check.
    /// `score` is a volume-weighted average in -100..100 and is null when nothing was scored in the
    /// window, which is not the same as a score of 0 -- null means nobody replied, 0 means replies
    /// averaged neutral. `updatedAt` is null until the first rollup writes the record, and it tracks when
    /// the figures last CHANGED, not when the job last ran.
    ///
    /// Every record also carries a `health` object -- trailing 7-day and 30-day delivery/opt-out health from
    /// the same periodic refresh: `{ sevenDay, thirtyDay, updatedAt }`, each window being `{ score,
    /// deliveryRate, optOutRate, deliveryScore, optOutScore, messagesSent, messagesDelivered, messagesFailed,
    /// optOuts }`. `score` is 1.0..10.0 (the mean of the two bucket scores) and is null when nothing was sent
    /// in the window; the volumes say how much traffic sits behind it. A campaign's figure is scored from the
    /// campaign's own summed counters, never averaged from its numbers. For a live figure use GET /number/health
    /// or GET /campaign/health.
    ///
    /// Every record also carries a `carrierSuspensions` array -- one entry per carrier suspension of the
    /// campaign: `{ mnoId, mnoName, source, suspensionCategory, reason, tcrEventType, suspendedAt, liftedAt }`.
    /// An entry is active while `liftedAt` is null. `mnoId` is the TCR carrier network id (same ids as `mnoIds`);
    /// `source` is CARRIER, UPSTREAM or BRAND (the carrier suspended the whole brand). A suspension applies to one
    /// carrier, so `status` stays ACTIVE. Subscribe to the CAMPAIGN_SUSPENDED / CAMPAIGN_UNSUSPENDED webhook events
    /// to be told when an entry opens or is lifted.
    ///
    /// On a CNP campaign (its `cnp` field is set), `brandId` is the TCR brand ID and there is no Signal House
    /// brand record for it, so the brand's details are in `cnp.brand`: `{ brandId, displayName, companyName,
    /// entityType, website, email, phone }`.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_campaigns(
        &self,
        id: Option<&str>,
        brand_id: Option<&str>,
        subgroup_id: Option<&str>,
        group_id: Option<&str>,
        page: Option<u32>,
        limit: Option<u32>,
        status: Option<&str>,
        registration_type: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.get_campaigns_with_search(
            id,
            brand_id,
            subgroup_id,
            group_id,
            page,
            limit,
            status,
            registration_type,
            &[],
            options,
        )
        .await
    }

    /// Get a list of campaigns with optional filters and search terms.
    ///
    /// **GET** `/campaign?...`
    ///
    /// `search`: search terms, each sent as its own `search` key (`?search=apex&search=displayName%3Adental`); every
    /// term must match. At most 5 terms, each 3 to 100 characters. An empty slice sends no `search` key.
    /// Free text matches `campaignId` (also `brandId` on a staff read of all campaigns); `field:term` searches one
    /// field: `campaignId` or `brandId`.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_campaigns_with_search(
        &self,
        id: Option<&str>,
        brand_id: Option<&str>,
        subgroup_id: Option<&str>,
        group_id: Option<&str>,
        page: Option<u32>,
        limit: Option<u32>,
        status: Option<&str>,
        registration_type: Option<&str>,
        search: &[&str],
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.list_campaigns(
            ListCampaignsParams {
                id,
                brand_id,
                subgroup_id,
                group_id,
                page,
                limit,
                status,
                registration_type,
                search,
                ..Default::default()
            },
            options,
        )
        .await
    }

    /// [`CampaignsDomain::get_campaigns_with_search`] with `includeTotal=true`: with `group_id`, `page` and `limit`,
    /// the response is `{ data, total, page, limit, totalPages }` instead of the array.
    ///
    /// **GET** `/campaign?...&includeTotal=true`
    #[allow(clippy::too_many_arguments)]
    pub async fn get_campaigns_with_total(
        &self,
        id: Option<&str>,
        brand_id: Option<&str>,
        subgroup_id: Option<&str>,
        group_id: Option<&str>,
        page: Option<u32>,
        limit: Option<u32>,
        status: Option<&str>,
        registration_type: Option<&str>,
        search: &[&str],
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.list_campaigns(
            ListCampaignsParams {
                id,
                brand_id,
                subgroup_id,
                group_id,
                page,
                limit,
                status,
                registration_type,
                search,
                include_total: Some(true),
                ..Default::default()
            },
            options,
        )
        .await
    }

    /// Get a list of campaigns with every filter, the sort and the total.
    ///
    /// **GET** `/campaign?...`
    pub async fn list_campaigns(
        &self,
        params: ListCampaignsParams<'_>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let mut query = vec![
            ("id", params.id.map(String::from)),
            ("brandId", params.brand_id.map(String::from)),
            ("subgroupId", params.subgroup_id.map(String::from)),
            ("groupId", params.group_id.map(String::from)),
            ("page", params.page.map(|value| value.to_string())),
            ("limit", params.limit.map(|value| value.to_string())),
            ("status", params.status.map(String::from)),
            (
                "registrationType",
                params.registration_type.map(String::from),
            ),
            (
                "includeTotal",
                params.include_total.map(|value| value.to_string()),
            ),
            ("sortBy", params.sort_by.map(String::from)),
            ("sortOrder", params.sort_order.map(String::from)),
        ];
        query.extend(
            params
                .search
                .iter()
                .map(|term| ("search", Some(term.to_string()))),
        );
        let qs = HttpClient::get_query_string(&query);
        self.http
            .request_json(&format!("/campaign{}", qs), Method::GET, None, options)
            .await
    }

    /// Get aggregated campaign health (7-day and 30-day windows) for a campaign.
    ///
    /// **GET** `/campaign/health?campaignId=...`
    pub async fn get_campaign_health(
        &self,
        campaign_id: &str,
        include_numbers: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;

        let qs = HttpClient::get_query_string(&[
            ("campaignId", Some(campaign_id.to_string())),
            ("includeNumbers", include_numbers.map(|b| b.to_string())),
        ]);

        self.http
            .request_json(
                &format!("/campaign/health{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Get the carrier throughput ceilings a campaign is currently sending under: the AT&T
    /// per-minute limit (per campaign, held 10% under the published ceiling) and the T-Mobile
    /// daily cap (per brand), each with its current tier and the next rung on the ladder, plus
    /// today's T-Mobile usage. Resolved from the same brand status / brand score rules the send
    /// path enforces with.
    ///
    /// Response: `{ campaignId, brandId, usecase, brand: { status, brandScore, entityType }, att:
    /// { tier, scope, unit, sms: { limit }, mms: { limit }, marginPercent, nextTier }, tmobile: {
    /// tier, scope, unit, dailyLimit, thresholds, nextTier, usedToday: { date, segments, resetsAt }
    /// | null } }`. A null tier/limit means the carrier ladder does not apply (unverified brand,
    /// GOVERNMENT entity, PUBLIC_SAFETY_RESTRICTED usecase); a null nextTier means the top rung or
    /// a usecase-capped (LOW_VOLUME) campaign. `tmobile` also carries `sharedWith: [{ brandId, brandName }]` -
    /// T-Mobile's counter is keyed per brand EIN, not per brand, so `sharedWith` lists other verified
    /// brands in the same group that share this EIN and also carry a T-Mobile limit, since `usedToday`
    /// is their combined total.
    ///
    /// **GET** `/campaign/throughput-limits?campaignId=...`
    pub async fn get_campaign_throughput_limits(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;

        let qs = HttpClient::get_query_string(&[("campaignId", Some(campaign_id.to_string()))]);

        self.http
            .request_json(
                &format!("/campaign/throughput-limits{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Get today's T-Mobile usage against the daily limit for every active campaign in a group that has one: the same limits and counter as `get_campaign_throughput_limits`, for the whole
    /// group in one call. Returns `[{ campaignId, brandId, brandName, usecase, tmobile: { tier, dailyLimit, usedToday: { date, segments, resetsAt }, sharedWith: [{ brandId, brandName }] } }]`.
    /// Campaigns without a T-Mobile limit (unverified brand, GOVERNMENT entity, PUBLIC_SAFETY_RESTRICTED usecase) are left out. The counter is per brand EIN and UTC day, so every campaign of a brand shows the same usage; a LOW_VOLUME campaign's limit is 2,000 whatever the brand's score. `sharedWith` lists this brand's other group brands on the same EIN that also carry a T-Mobile limit, since `usedToday` is their combined total.
    ///
    /// **GET** `/campaign/throughput-usage?groupId=...`
    pub async fn get_group_throughput_usage(
        &self,
        group_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("groupId", Some(group_id))])?;

        let qs = HttpClient::get_query_string(&[("groupId", Some(group_id.to_string()))]);

        self.http
            .request_json(
                &format!("/campaign/throughput-usage{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// List an account's CNP campaigns, newest share first. A CNP campaign is one a CSP registered in its own TCR
    /// account and shared with Signal House; it shows up here only after Signal House staff approve or decline it for
    /// this account. Roles: api, admin, developer, billing, user. `limit` defaults to 25, at most 100.
    ///
    /// Returns `{ data, total, page, limit, totalPages }`. Each row is `{ campaignId, cspId, cspName, sharedAt,
    /// tcrStatus, sharingStatus, reviewStatus, reviewedAt, decline, withdrawnAt, withdrawnReason, brand, usecase,
    /// description, campaign }`; `decline` is `{ explanation, rejectionCategories, declinedAt }` or null, and
    /// `campaign` is `{ status, electedAt, submissionQueuedAt, lastError, recheckRequestedAt }` or null when this
    /// account has no campaign for it.
    ///
    /// **GET** `/campaign/cnp/group/:groupId`
    pub async fn get_group_cnp_campaigns(
        &self,
        group_id: &str,
        page: Option<u32>,
        limit: Option<u32>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("groupId", Some(group_id))])?;
        let safe = urlencoding::encode(group_id);
        let qs = HttpClient::get_query_string(&[
            ("page", page.map(|p| p.to_string())),
            ("limit", limit.map(|l| l.to_string())),
        ]);
        self.http
            .request_json(
                &format!("/campaign/cnp/group/{}{}", safe, qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Create a new campaign.
    ///
    /// **POST** `/campaign`
    ///
    /// Optional `campaign_data["sampleMediaIds"]` (10DLC only): up to 5 `mediaId` strings from
    /// `upload_sample_media`, attached to the TCR campaign as sample MMS media for carrier review.
    ///
    /// `campaign_data` may carry an optional `complianceScanId` (at most 64 characters): the website compliance
    /// scan run before submitting. It is stored for Signal House registration analytics and never sent to a
    /// registrar or carrier.
    pub async fn create_campaign(
        &self,
        campaign_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json("/campaign", Method::POST, Some(campaign_data), options)
            .await
    }

    /// Create a new Toll-Free (TFN) campaign and submit it for Signal House review.
    ///
    /// **POST** `/campaign/toll-free`
    ///
    /// `registrationType` is forced to `TOLL_FREE` server-side; TFN-specific fields live under
    /// `campaign_data["tollFree"]` (useCase, messageVolume, programSummary, exampleMessage,
    /// customerCareEmail, optInImageURLs, optional optIns / multiNumberReason / useCases / channels / landingId). `phoneNumbers` must
    /// list 1 up to the brand's `tollFree.maxNumbersPerCampaign` Toll-Free numbers (at most 5), on the brand's toll-free
    /// carrier, or the campaign is refused. They are locked to the campaign once assigned.
    /// privacyPolicyLink is required when the brand's tollFree.requiresPrivacyPolicy is true and neither the brand
    /// nor the referenced Toll-Free landing page (tollFree.landingId) supplies one; termsAndConditionsLink likewise for
    /// tollFree.requiresTermsAndConditions. Precedence: campaign, brand, landing page.
    ///
    /// `campaign_data` may carry an optional `complianceScanId` (at most 64 characters): the website compliance
    /// scan run before submitting. It is stored for Signal House registration analytics and never sent to a
    /// registrar or carrier.
    pub async fn create_toll_free_campaign(
        &self,
        campaign_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json(
                "/campaign/toll-free",
                Method::POST,
                Some(campaign_data),
                options,
            )
            .await
    }

    /// Create a new Short Code campaign and submit it for Signal House review.
    ///
    /// **POST** `/campaign/short-code` (multipart)
    ///
    /// Requires an approved (VERIFIED) Short Code brand. Upload the opt-in proof screenshot first with
    /// `upload_opt_in_image` and pass the returned URL as `campaign_data["shortCode"]["screenshotUrl"]`
    /// (required; external URLs are rejected). `optInUrl` (required) is the public HTTPS link to the live
    /// opt-in experience. Request or register the campaign's Short Code separately through the Numbers domain
    /// after creation.
    ///
    /// - `campaign_data`: brandId, privacyPolicyLink, termsAndConditionsLink, optinMessage,
    ///   optoutMessage, helpMessage, sample1-3, tag, and a `shortCode` sub-object
    ///   (useCases, optInMethods, optInMethodDescriptions, messageFrequency, pricingTier,
    ///   adultContent, doubleOptInMessage, programSummary, optInConfirmationMessage, screenshotUrl,
    ///   optInUrl).
    ///
    /// `campaign_data` may carry an optional `complianceScanId` (at most 64 characters): the website compliance
    /// scan run before submitting. It is stored for Signal House registration analytics and never sent to a
    /// registrar or carrier.
    pub async fn create_short_code_campaign(
        &self,
        campaign_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let form = Form::new().text("campaignData", campaign_data.to_string());
        self.http
            .request_multipart("/campaign/short-code", Method::POST, form, options)
            .await
    }

    /// Update a Short Code campaign's editable fields. Only permitted while the
    /// campaign is in Signal House Review or Signal House Rejected status; the number source
    /// cannot be changed once submitted.
    ///
    /// **PUT** `/campaign/short-code/:campaignId`
    pub async fn update_short_code_campaign(
        &self,
        campaign_id: &str,
        update_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/short-code/{}", safe),
                Method::PUT,
                Some(update_data),
                options,
            )
            .await
    }

    /// Cancel a Short Code campaign. Issued customer leases return `PENDING_DELETE` until Signal
    /// House confirms Registry offboarding; safe-to-dispose and staff cancellations return `EXPIRED`.
    ///
    /// **POST** `/campaign/short-code/:campaignId/cancel`
    pub async fn cancel_short_code_campaign(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/cancel", safe),
                Method::POST,
                None,
                options,
            )
            .await
    }

    /// Download a private Short Code external lease receipt. Opt-in screenshots are public at the
    /// `shortCode.screenshotUrl` returned on the campaign.
    ///
    /// **GET** `/campaign/short-code/artifact/:artifactId`
    pub async fn read_campaign_artifact(
        &self,
        artifact_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("artifactId", Some(artifact_id))])?;
        let safe = urlencoding::encode(artifact_id);
        self.http
            .request_json(
                &format!("/campaign/short-code/artifact/{}", safe),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Upload an opt-in proof image (multipart), returning a hosted URL for a Toll-Free
    /// campaign's `optInImageURLs`.
    ///
    /// **POST** `/campaign/opt-in-image`
    ///
    /// - `file`: the image bytes.
    /// - `filename`: the filename to send with the `file` form field.
    pub async fn upload_opt_in_image(
        &self,
        file: Vec<u8>,
        filename: String,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let part = Part::bytes(file).file_name(filename);
        let form = Form::new().part("file", part);
        self.http
            .request_multipart("/campaign/opt-in-image", Method::POST, form, options)
            .await
    }

    /// Upload a sample media file (JPEG, PNG, GIF, MP4 or MP3, up to 5MB) for a 10DLC campaign.
    /// Reference the returned `mediaId` in `sampleMediaIds` on campaign create or update; it is
    /// attached to the TCR campaign for carrier review.
    ///
    /// **POST** `/campaign/sample-media` (multipart)
    ///
    /// - `file`: the media bytes.
    /// - `filename`: the filename to send with the `file` form field.
    /// - `group_id`: the group the file belongs to. Required with a staff (signalhouse_*) key, which
    ///   has no active group; otherwise optional and must be your own group.
    ///
    /// Response: `{ mediaId, fileName, mimeType, size }`.
    pub async fn upload_sample_media(
        &self,
        file: Vec<u8>,
        filename: String,
        group_id: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let part = Part::bytes(file).file_name(filename);
        let mut form = Form::new();
        if let Some(group_id) = group_id {
            form = form.text("groupId", group_id.to_string());
        }
        let form = form.part("file", part);
        self.http
            .request_multipart("/campaign/sample-media", Method::POST, form, options)
            .await
    }

    /// Download a campaign sample media file your group owns.
    ///
    /// **GET** `/campaign/sample-media/:mediaId`
    ///
    /// - `media_id`: the `mediaId` returned by `upload_sample_media`.
    pub async fn read_sample_media(
        &self,
        media_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("mediaId", Some(media_id))])?;
        let safe = urlencoding::encode(media_id);
        self.http
            .request_json(
                &format!("/campaign/sample-media/{}", safe),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Auto-capture an opt-in proof image from a brand's generated landing page, returning a
    /// hosted URL for a Toll-Free campaign's `optInImageURLs`.
    ///
    /// **POST** `/campaign/opt-in-image/from-landing`
    ///
    /// - `landing_id`: The specific page to capture. Required for Toll-Free brands, which have one page per campaign — omitted, the request is refused rather than guessing. A 10DLC brand has a single page, so it may be omitted there.
    pub async fn capture_opt_in_image_from_landing(
        &self,
        brand_id: &str,
        landing_id: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("brandId", Some(brand_id))])?;
        let body = match landing_id {
            Some(id) => json!({ "brandId": brand_id, "landingId": id }),
            None => json!({ "brandId": brand_id }),
        };
        self.http
            .request_json(
                "/campaign/opt-in-image/from-landing",
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }

    /// Update an existing campaign.
    ///
    /// For a CNP campaign (its `cnp` field is set), only `tag` can change; any other field returns 400
    /// "This is a CNP campaign registered in your own TCR account. Change it in TCR and we'll pick up the
    /// changes automatically. Only the tag can be changed here."
    ///
    /// **PUT** `/campaign/:campaignId`
    ///
    /// For a Toll-Free campaign, pass the editable Toll-Free fields under a `tollFree` sub-object in
    /// `campaign_data` (useCase, messageVolume, programSummary, exampleMessage, customerCareEmail,
    /// optInImageURLs, optIns, multiNumberReason, useCases, channels, landingId); `phoneNumbers` cannot be changed — Toll-Free
    /// numbers are locked to their campaign. For a 10DLC campaign, an optional `sampleMediaIds` list
    /// (up to 5 `mediaId` strings from `upload_sample_media`) sets the sample MMS media for carrier review.
    pub async fn update_campaign(
        &self,
        campaign_id: &str,
        campaign_data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/{}", safe),
                Method::PUT,
                Some(campaign_data),
                options,
            )
            .await
    }

    /// Delete a campaign (mark as EXPIRED).
    ///
    /// For a CNP campaign, customers get 400 "This is a CNP campaign registered in your own TCR account. To
    /// stop it, deactivate it in TCR and we'll expire it here automatically." Signal House staff can delete it.
    ///
    /// **DELETE** `/campaign/:campaignId`
    pub async fn delete_campaign(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/{}", safe),
                Method::DELETE,
                None,
                options,
            )
            .await
    }

    /// Appeal a DCA-rejected campaign.
    ///
    /// For a CNP campaign, only Signal House staff can appeal; customers get 400 "This is a CNP campaign.
    /// Update it in your TCR account and our team will resubmit it for you." Staff can also resubmit a CNP
    /// campaign in TCR_UPSTREAM_FAILED, DCA_DRAFT, DCA_DRAFT_FAILED or DCA_REGISTER_FAILED.
    ///
    /// **POST** `/campaign/appealDcaRejection/:campaignId`
    pub async fn appeal_dca_rejection(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/appealDcaRejection/{}", safe),
                Method::POST,
                None,
                options,
            )
            .await
    }

    /// Nudge a connectivity partner to prioritize review of a campaign in PENDING_DCA_APPROVAL status.
    ///
    /// A CNP campaign can't be nudged: every role gets 400 "This is a CNP campaign registered in your own
    /// TCR account, so it can't be nudged from here."
    ///
    /// **POST** `/campaign/nudge/:campaignId`
    pub async fn nudge_dca_for_campaign(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/nudge/{}", safe),
                Method::POST,
                None,
                options,
            )
            .await
    }

    /// Approve a campaign that is pending approval.
    ///
    /// **POST** `/campaign/approve/:campaignId`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn approve_campaign(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/approve/{}", safe),
                Method::POST,
                None,
                options,
            )
            .await
    }

    /// Reject a campaign that is pending approval.
    ///
    /// **POST** `/campaign/reject/:campaignId`
    ///
    /// Optional body: `{ "rejectionReason": "..." }` (10-256 characters).
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn reject_campaign(
        &self,
        campaign_id: &str,
        rejection_reason: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        let body = rejection_reason.map(|r| serde_json::json!({ "rejectionReason": r }));
        self.http
            .request_json(
                &format!("/campaign/reject/{}", safe),
                Method::POST,
                body.as_ref(),
                options,
            )
            .await
    }

    /// Transition a Short Code campaign's review status. A customer-visible reason is
    /// required for both rejection states (`"REJECTED"` = Signal House Rejected, `"DCA_REJECTED"` =
    /// Rejected). Selecting `PENDING_DCA_APPROVAL` runs the guarded carrier-review transition;
    /// fulfillment remains a dedicated staff operation.
    ///
    /// **PUT** `/campaign/short-code/:campaignId/status`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn update_short_code_campaign_status(
        &self,
        campaign_id: &str,
        status: &str,
        rejection_reason: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id)), ("status", Some(status))])?;
        let safe = urlencoding::encode(campaign_id);
        let body = json!({
            "status": status,
            "rejectionReason": rejection_reason,
        });
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/status", safe),
                Method::PUT,
                Some(&body),
                options,
            )
            .await
    }

    /// Record the issued code for a campaign-bound Signal House Short Code request. A `YYYY-MM-DD`
    /// lease end date expires at 23:59:59 UTC.
    ///
    /// **POST** `/campaign/short-code/:campaignId/fulfill`
    #[cfg(feature = "admin")]
    pub async fn fulfill_short_code_campaign(
        &self,
        campaign_id: &str,
        actual_code: &str,
        lease_end_date: &str,
        internal_notes: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[
            ("campaignId", Some(campaign_id)),
            ("actualCode", Some(actual_code)),
            ("leaseEndDate", Some(lease_end_date)),
        ])?;
        let safe = urlencoding::encode(campaign_id);
        let body = json!({ "actualCode": actual_code, "leaseEndDate": lease_end_date, "internalNotes": internal_notes });
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/fulfill", safe),
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }

    /// Submit an internally approved Short Code campaign to carrier review.
    ///
    /// **POST** `/campaign/short-code/:campaignId/submit-to-carrier`
    #[cfg(feature = "admin")]
    pub async fn submit_short_code_campaign_to_carrier(
        &self,
        campaign_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/submit-to-carrier", safe),
                Method::POST,
                None,
                options,
            )
            .await
    }

    /// Confirm Registry offboarding and complete a pending Short Code cancellation.
    #[cfg(feature = "admin")]
    pub async fn complete_short_code_cancellation(
        &self,
        campaign_id: &str,
        request_id: &str,
        note: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[
            ("campaignId", Some(campaign_id)),
            ("requestId", Some(request_id)),
        ])?;
        let safe = urlencoding::encode(campaign_id);
        let body = json!({ "requestId": request_id, "note": note });
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/cancellation/complete", safe),
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }

    /// Dismiss a pending Short Code cancellation and restore its prior lifecycle state.
    #[cfg(feature = "admin")]
    pub async fn dismiss_short_code_cancellation(
        &self,
        campaign_id: &str,
        request_id: &str,
        note: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[
            ("campaignId", Some(campaign_id)),
            ("requestId", Some(request_id)),
        ])?;
        let safe = urlencoding::encode(campaign_id);
        let body = json!({ "requestId": request_id, "note": note });
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/cancellation/dismiss", safe),
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }

    /// Read expired Short Code leases awaiting manual Registry offboarding.
    #[cfg(feature = "admin")]
    pub async fn get_expired_short_code_leases(
        &self,
        page: Option<u32>,
        limit: Option<u32>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let query = format!("?page={}&limit={}", page.unwrap_or(1), limit.unwrap_or(25));
        self.http
            .request_json(
                &format!("/campaign/short-code/expired-leases{}", query),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Confirm Registry offboarding and mark an expired Short Code released.
    #[cfg(feature = "admin")]
    pub async fn release_expired_short_code_lease(
        &self,
        campaign_id: &str,
        note: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("campaignId", Some(campaign_id))])?;
        let safe = urlencoding::encode(campaign_id);
        let body = json!({ "note": note });
        self.http
            .request_json(
                &format!("/campaign/short-code/{}/expired-lease/release", safe),
                Method::POST,
                Some(&body),
                options,
            )
            .await
    }
}
