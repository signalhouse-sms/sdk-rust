use std::sync::Arc;

use reqwest::Method;
use serde_json::{json, Value};

use crate::client::HttpClient;
use crate::error::SignalHouseError;
use crate::request_options::RequestOptions;
use crate::response::SignalHouseResponse;

/// Users domain -- user CRUD, service users, and notification preferences.
pub struct UsersDomain {
    http: Arc<HttpClient>,
}

impl UsersDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Get a list of users with optional filters.
    ///
    /// **GET** `/user?...`
    pub async fn get_users(
        &self,
        id: Option<&str>,
        group_id: Option<&str>,
        user_type: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.get_users_with_filters(id, group_id, user_type, &[], &[], &[], options)
            .await
    }

    /// Get a list of users with optional filters and the staff-only list filters.
    ///
    /// `group_ids`, `subgroup_ids` and `status` apply without `id` or `group_id` (else a 400); each value is sent as its own
    /// query key (`?groupIds=G1&groupIds=G2`). `group_ids` keeps users whose active group is one of these group
    /// IDs, `subgroup_ids` keeps users whose active group is the parent group of one of these subgroup IDs,
    /// `status` keeps users with one of these statuses (`active`, `inactive`). An empty slice sends no key.
    ///
    /// **GET** `/user?...`
    #[allow(clippy::too_many_arguments)]
    pub async fn get_users_with_filters(
        &self,
        id: Option<&str>,
        group_id: Option<&str>,
        user_type: Option<&str>,
        group_ids: &[&str],
        subgroup_ids: &[&str],
        status: &[&str],
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let mut params = vec![
            ("id", id.map(String::from)),
            ("groupId", group_id.map(String::from)),
            ("userType", user_type.map(String::from)),
        ];
        params.extend(group_ids.iter().map(|v| ("groupIds", Some(v.to_string()))));
        params.extend(
            subgroup_ids
                .iter()
                .map(|v| ("subgroupIds", Some(v.to_string()))),
        );
        params.extend(status.iter().map(|v| ("status", Some(v.to_string()))));
        let qs = HttpClient::get_query_string(&params);
        self.http
            .request_json(&format!("/user{}", qs), Method::GET, None, options)
            .await
    }

    /// Create a new user.
    ///
    /// **POST** `/user`
    pub async fn create_user(
        &self,
        data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json("/user", Method::POST, Some(data), options)
            .await
    }

    /// Create a new service user (API key).
    ///
    /// Customer API keys (role `"api"`) may set `allowedIps` (IPv4/IPv6 addresses or CIDR ranges,
    /// max 100) and `allowedCountries` (ISO 3166-1 alpha-2 codes such as `"US"`, max 250); both must
    /// match when both are set. `allowedDestinationCountries` (ISO 3166-1 alpha-2, max 250) limits the
    /// countries the key can send messages to.
    ///
    /// **POST** `/user/serviceuser`
    pub async fn create_service_user(
        &self,
        data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json("/user/serviceuser", Method::POST, Some(data), options)
            .await
    }

    /// Update an existing user.
    ///
    /// For a customer API key, `allowedIps` / `allowedCountries` / `allowedDestinationCountries` replace
    /// its restrictions (an empty array removes one); this needs an interactive admin or developer
    /// session, so an API key cannot change its own.
    ///
    /// Setting `status` to `"inactive"` on an API key revokes it permanently: a revoked key cannot be
    /// reactivated. A developer may only revoke a customer API key in the developer's active group or change its
    /// restrictions, from an interactive session (not a connector token); a developer cannot reactivate a key,
    /// change any other field, or update a human user.
    ///
    /// **PUT** `/user/:id`
    pub async fn update_user(
        &self,
        id: &str,
        data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        self.http
            .request_json(&format!("/user/{}", safe), Method::PUT, Some(data), options)
            .await
    }

    /// Delete a user (mark as inactive).
    ///
    /// **DELETE** `/user/:id`
    pub async fn delete_user(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        self.http
            .request_json(&format!("/user/{}", safe), Method::DELETE, None, options)
            .await
    }

    /// Get notification preferences for a user.
    ///
    /// **GET** `/user/:id/notification-preferences`
    pub async fn get_notification_preferences(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        self.http
            .request_json(
                &format!("/user/{}/notification-preferences", safe),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Update notification preferences for a user.
    ///
    /// **PUT** `/user/:id/notification-preferences`
    pub async fn update_notification_preferences(
        &self,
        id: &str,
        notification_preferences: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        HttpClient::require(&[("id", Some(id))])?;
        let safe = urlencoding::encode(id);
        let body = json!({ "notificationPreferences": notification_preferences });
        self.http
            .request_json(
                &format!("/user/{}/notification-preferences", safe),
                Method::PUT,
                Some(&body),
                options,
            )
            .await
    }

    // -- Admin methods (require "admin" feature) ----------------------------

    /// Get users by email or user type (admin view).
    ///
    /// **GET** `/user?...`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn get_users_admin(
        &self,
        email: Option<&str>,
        user_type: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.get_users_admin_with_filters(email, user_type, &[], &[], &[], options)
            .await
    }

    /// Get users by email or user type, with the admin list filters (admin view).
    ///
    /// `group_ids` keeps users whose active group is one of these group IDs, `subgroup_ids` keeps users whose
    /// active group is the parent group of one of these subgroup IDs, `status` keeps users with one of these
    /// statuses (`active`, `inactive`). Each value is sent as its own query key; an empty slice sends no key.
    /// The filters cannot be combined with `email`; the API rejects that with a 400.
    ///
    /// **GET** `/user?...`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn get_users_admin_with_filters(
        &self,
        email: Option<&str>,
        user_type: Option<&str>,
        group_ids: &[&str],
        subgroup_ids: &[&str],
        status: &[&str],
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let mut params = vec![
            ("email", email.map(String::from)),
            ("userType", user_type.map(String::from)),
        ];
        params.extend(group_ids.iter().map(|v| ("groupIds", Some(v.to_string()))));
        params.extend(
            subgroup_ids
                .iter()
                .map(|v| ("subgroupIds", Some(v.to_string()))),
        );
        params.extend(status.iter().map(|v| ("status", Some(v.to_string()))));
        let qs = HttpClient::get_query_string(&params);
        self.http
            .request_json(&format!("/user{}", qs), Method::GET, None, options)
            .await
    }

    /// Get the group and subgroup options for the admin users list filters, bounded and searchable.
    ///
    /// `search` is 3 to 100 characters matched against group and subgroup IDs and names; `limit` is the maximum
    /// options of each kind (1 to 100, default 25).
    ///
    /// **GET** `/user/filter-options`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn get_user_filter_options(
        &self,
        search: Option<&str>,
        limit: Option<u32>,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        let qs = HttpClient::get_query_string(&[
            ("search", search.map(String::from)),
            ("limit", limit.map(|l| l.to_string())),
        ]);
        self.http
            .request_json(
                &format!("/user/filter-options{}", qs),
                Method::GET,
                None,
                options,
            )
            .await
    }

    /// Create a new internal (SignalHouse staff) user.
    ///
    /// **POST** `/user/signalhouse`
    ///
    /// Requires the `admin` crate feature.
    #[cfg(feature = "admin")]
    pub async fn create_internal_user(
        &self,
        data: &Value,
        options: Option<&RequestOptions>,
    ) -> Result<SignalHouseResponse, SignalHouseError> {
        self.http
            .request_json("/user/signalhouse", Method::POST, Some(data), options)
            .await
    }
}
