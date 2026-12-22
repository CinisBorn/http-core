//! Contains necessary types, utilities and tools for HTTP Response handling.

mod status;

use crate::headers::Header;
pub use crate::response::status::StatusCode;

use std::collections::HashMap;

#[derive(Debug)]
/// A HTTP response.
///
/// The response contains information about the state of resource, request
/// and so on...
///
/// A `Response` is initialized with: [`Response::default`]. The caller may
/// set a `body`, `header` and [`StatusCode`].
///
/// By default, the response status code is [`StatusCode::Ok`]
/// with no header and no message body.
pub struct Response {
    status: StatusCode,
    headers: Header,
    body: Option<Vec<u8>>,
}

impl Default for Response {
    fn default() -> Self {
        Self::new()
    }
}

impl Response {
    pub fn new() -> Self {
        Self {
            status: StatusCode::Ok,
            headers: Header::new(),
            body: None,
        }
    }
    /// Sets the HTTP Response headers.
    ///
    /// ```no_run
    /// # use std::collections::HashMap;
    /// # use cinis_http_core::response::Response;
    /// let mut res = Response::default();
    /// res.set_headers(HashMap::new());
    /// ```
    /// You can define a pre-defined set of headers:
    /// ```no_run
    /// # use std::collections::HashMap;
    /// # use cinis_http_core::response::Response;
    /// let mut res = Response::default();
    /// let mut headers = HashMap::new();
    ///
    /// headers.insert(
    ///     "Content-Type".to_string(),
    ///     "application/json".to_string()
    /// );
    ///
    /// res.set_headers(headers);
    /// ```
    pub fn set_headers(&mut self, value: HashMap<String, String>) {
        self.headers = Header::from(value);
    }
    /// Sets the [`Response`] body.
    /// ```no_run
    /// # use cinis_http_core::response::Response;
    /// let mut response = Response::default();
    /// response.set_body(b"Hello World!")
    /// ```
    pub fn set_body(&mut self, body: impl Into<Vec<u8>>) {
        self.body = Some(body.into());
    }

    /// Sets the [`Response`] status code.
    /// ```no_run
    /// # use cinis_http_core::response::StatusCode;
    /// # use cinis_http_core::response::Response;
    /// let mut response = Response::default();
    /// response.set_status(StatusCode::Ok);
    /// ```
    pub fn set_status(&mut self, value: StatusCode) {
        self.status = value;
    }
    /// Gets a mutable reference to the response headers.
    pub fn headers_mut(&mut self) -> &mut Header {
        &mut self.headers
    }
    /// Gets a referece to the [`Response`] body.
    pub fn body(&self) -> Option<&[u8]> {
        self.body.as_deref()
    }

    /// Clear the message body
    pub fn clear_body(&mut self) {
        self.body = None;
    }
    
    /// Gets a reference to the [`Response`] status code.
    pub fn status(&self) -> &StatusCode {
        &self.status
    }
    /// Gets a reference to the [`Response`] headers.
    pub fn headers(&self) -> &Header {
        &self.headers
    }
}
