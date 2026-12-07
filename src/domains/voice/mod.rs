use std::sync::Arc;

use crate::client::HttpClient;

pub mod analytics;
pub mod call_flows;
pub mod call_logs;
pub mod calls;
pub mod global_voice_settings;
pub mod number_routes;
pub mod programmable_voice_profiles;
pub mod push_credentials;
pub mod push_devices;
pub mod sip_profiles;
pub mod sip_trunks;
pub mod tokens;
pub mod webhooks;

pub use analytics::{AnalyticsDomain, VoiceAnalyticsParams};
pub use call_flows::{CallFlowsDomain, ListCallFlowsParams};
pub use call_logs::{CallLogsDomain, ListCallLogsParams};
pub use calls::{CallsDomain, ListCallsParams};
pub use global_voice_settings::GlobalVoiceSettingsDomain;
pub use number_routes::NumberRoutesDomain;
pub use programmable_voice_profiles::ProgrammableVoiceProfilesDomain;
pub use push_credentials::PushCredentialsDomain;
pub use push_devices::PushDevicesDomain;
pub use sip_profiles::SipProfilesDomain;
pub use sip_trunks::SipTrunksDomain;
pub use tokens::TokensDomain;
pub use webhooks::{ListVoiceWebhookDeliveriesParams, VoiceWebhooksDomain};

/// Voice domain — wraps the Voice service (mounted under `/voice`).
///
/// Sub-resources:
/// * `client.voice.sip_trunks`                 — SIP trunk (peer-to-peer connections to PBX/carrier).
/// * `client.voice.sip_profiles`               — SIP profile / endpoint (single registerable UA).
/// * `client.voice.programmable_voice_profiles` — Programmable Voice Profile (route a set of numbers through Signal House).
/// * `client.voice.number_routes`              — Per-number inbound route (overrides the profile and subgroup settings).
/// * `client.voice.call_flows`                 — Call flows: customer-built call trees a number or profile can run.
/// * `client.voice.calls`                      — Outbound call origination + call log queries.
/// * `client.voice.call_logs`                  — Account-scoped voice call history (cost, recording, attribution).
/// * `client.voice.analytics`                  — Aggregated call metrics (summary tiles + byDate/byNumber/byCarrier breakdowns).
/// * `client.voice.global_voice_settings`      — Account-wide voice defaults (accepted regions, max spend/min, E911).
/// * `client.voice.tokens`                     — Mint ephemeral SIP credentials for the browser voice SDK.
/// * `client.voice.push_credentials`           — Mobile push: the Apple/Firebase credentials that wake your app for calls.
/// * `client.voice.push_devices`               — Mobile push: register a device (called by the app with its voice token).
/// * `client.voice.webhooks`                   — Webhook endpoints for call, recording and conference events.
pub struct VoiceDomain {
    pub sip_trunks: SipTrunksDomain,
    pub sip_profiles: SipProfilesDomain,
    pub programmable_voice_profiles: ProgrammableVoiceProfilesDomain,
    pub number_routes: NumberRoutesDomain,
    pub call_flows: CallFlowsDomain,
    pub calls: CallsDomain,
    pub call_logs: CallLogsDomain,
    pub analytics: AnalyticsDomain,
    pub global_voice_settings: GlobalVoiceSettingsDomain,
    pub tokens: TokensDomain,
    pub push_credentials: PushCredentialsDomain,
    pub push_devices: PushDevicesDomain,
    pub webhooks: VoiceWebhooksDomain,
}

impl VoiceDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self {
            sip_trunks: SipTrunksDomain::new(Arc::clone(&http)),
            sip_profiles: SipProfilesDomain::new(Arc::clone(&http)),
            programmable_voice_profiles: ProgrammableVoiceProfilesDomain::new(Arc::clone(&http)),
            number_routes: NumberRoutesDomain::new(Arc::clone(&http)),
            call_flows: CallFlowsDomain::new(Arc::clone(&http)),
            calls: CallsDomain::new(Arc::clone(&http)),
            call_logs: CallLogsDomain::new(Arc::clone(&http)),
            analytics: AnalyticsDomain::new(Arc::clone(&http)),
            global_voice_settings: GlobalVoiceSettingsDomain::new(Arc::clone(&http)),
            tokens: TokensDomain::new(Arc::clone(&http)),
            push_credentials: PushCredentialsDomain::new(Arc::clone(&http)),
            push_devices: PushDevicesDomain::new(Arc::clone(&http)),
            webhooks: VoiceWebhooksDomain::new(http),
        }
    }
}
