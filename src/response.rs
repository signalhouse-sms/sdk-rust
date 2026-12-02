use serde_json::Value;

/// Standardised response wrapper returned by JSON SDK methods.
///
/// Mirrors the shape used by the JavaScript SDK so that consumers can rely on
/// a consistent envelope regardless of language.
///
/// To build one yourself, for example in a test fake, use
/// [`SignalHouseResponse::success`], [`SignalHouseResponse::failure`] or
/// [`SignalHouseResponse::new`] with the `with_*` builders. Reading the fields
/// and matching on them work as before.
///
/// Deprecated usage: building this type with a struct literal
/// (`SignalHouseResponse { success: true, ... }`) is deprecated and stops
/// compiling in the next major release, when the type becomes
/// `#[non_exhaustive]` so that fields can be added without breaking callers.
/// Use the constructors instead.
#[derive(Debug)]
pub struct SignalHouseResponse {
    /// `true` when the API returned a 2xx status code.
    pub success: bool,
    /// Parsed JSON body on success.
    pub data: Option<Value>,
    /// Error message on failure.
    pub error: Option<String>,
    /// The API error body's `details` value (an object or array) on a non-2xx
    /// response, `None` when the body has none. Read fields such as `code` and
    /// `retryAfterSeconds` from it, for example on a connector cap response.
    pub details: Option<Value>,
    /// HTTP status code returned by the server.
    pub status: u16,
}

impl SignalHouseResponse {
    /// Creates a response with the given outcome and HTTP status, and no data,
    /// error or details. Set those with the `with_*` builders.
    #[must_use]
    pub fn new(success: bool, status: u16) -> Self {
        Self {
            success,
            data: None,
            error: None,
            details: None,
            status,
        }
    }

    /// Creates a successful response (`success == true`) with the given HTTP
    /// status and no data. Add a body with [`SignalHouseResponse::with_data`].
    #[must_use]
    pub fn success(status: u16) -> Self {
        Self::new(true, status)
    }

    /// Creates a failed response (`success == false`) with the given HTTP
    /// status and error message. Add the error body's `details` with
    /// [`SignalHouseResponse::with_details`].
    #[must_use]
    pub fn failure(status: u16, error: impl Into<String>) -> Self {
        Self::new(false, status).with_error(error)
    }

    /// Sets `data`. Takes a `Value` or an `Option<Value>`.
    #[must_use]
    pub fn with_data(mut self, data: impl Into<Option<Value>>) -> Self {
        self.data = data.into();
        self
    }

    /// Sets `error` to the given message.
    #[must_use]
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Sets `details`. Takes a `Value` or an `Option<Value>`.
    #[must_use]
    pub fn with_details(mut self, details: impl Into<Option<Value>>) -> Self {
        self.details = details.into();
        self
    }
}

/// File download response. Successful bodies are never decoded as text or JSON.
///
/// To build one yourself, for example in a test fake, use
/// [`SignalHouseFileResponse::success`], [`SignalHouseFileResponse::failure`]
/// or [`SignalHouseFileResponse::new`] with the `with_*` builders. Reading the
/// fields and matching on them work as before.
///
/// Deprecated usage: building this type with a struct literal
/// (`SignalHouseFileResponse { success: true, ... }`) is deprecated and stops
/// compiling in the next major release, when the type becomes
/// `#[non_exhaustive]` so that fields can be added without breaking callers.
/// Use the constructors instead.
#[derive(Debug)]
pub struct SignalHouseFileResponse {
    /// Whether the API returned a 2xx status.
    pub success: bool,
    /// Exact file bytes on success, including an empty file.
    pub data: Option<Vec<u8>>,
    /// The normal API error message on failure.
    pub error: Option<String>,
    /// The API error body's `details` value on failure, `None` when the body has none.
    pub details: Option<Value>,
    /// HTTP status code returned by the server.
    pub status: u16,
}

impl SignalHouseFileResponse {
    /// Creates a file response with the given outcome and HTTP status, and no
    /// data, error or details. Set those with the `with_*` builders.
    #[must_use]
    pub fn new(success: bool, status: u16) -> Self {
        Self {
            success,
            data: None,
            error: None,
            details: None,
            status,
        }
    }

    /// Creates a successful file response (`success == true`) with the given
    /// HTTP status and no data. Add the bytes with
    /// [`SignalHouseFileResponse::with_data`].
    #[must_use]
    pub fn success(status: u16) -> Self {
        Self::new(true, status)
    }

    /// Creates a failed file response (`success == false`) with the given HTTP
    /// status and error message. Add the error body's `details` with
    /// [`SignalHouseFileResponse::with_details`].
    #[must_use]
    pub fn failure(status: u16, error: impl Into<String>) -> Self {
        Self::new(false, status).with_error(error)
    }

    /// Sets `data`. Takes a `Vec<u8>` or an `Option<Vec<u8>>`.
    #[must_use]
    pub fn with_data(mut self, data: impl Into<Option<Vec<u8>>>) -> Self {
        self.data = data.into();
        self
    }

    /// Sets `error` to the given message.
    #[must_use]
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Sets `details`. Takes a `Value` or an `Option<Value>`.
    #[must_use]
    pub fn with_details(mut self, details: impl Into<Option<Value>>) -> Self {
        self.details = details.into();
        self
    }
}
