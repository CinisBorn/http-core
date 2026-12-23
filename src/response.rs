//! Contains necessary types, utilities and tools for HTTP Response handling.

mod status;

use crate::Method;
use crate::headers::Header;
pub use crate::response::status::StatusCode;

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
}

impl Response {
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
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Gets a reference to the [`Response`] headers.
    pub fn headers(&self) -> &Header {
        &self.headers
    }

    /// Determines whether the response is allowed to
    /// contain a message body.
    ///
    /// A response cannot contain a message body when:
    ///
    /// - The corresponding request method is `HEAD`.
    /// - The response status is `204 No Content`.
    /// - The response status is `304 Not Modified`.
    ///
    /// This method only determines whether message content
    /// is permitted. It does not modify the response or handle
    /// message framing.
    ///
    /// # Returns
    ///
    /// - `true` if the response can contain a message body.
    /// - `false` otherwise.
    pub fn allows_body(&self, method: &Method) -> bool {
        if *method == Method::HEAD {
            return false;
        }

        if self.status == StatusCode::NoContent {
            return false;
        }

        if self.status == StatusCode::NotModified {
            return false;
        }

        true
    }

    /// Determines whether the response is allowed
    /// to contain a Content-Length header.
    ///
    /// A Content-Length header must not be included
    /// when the response status is `204 No Content`.
    ///
    /// For `HEAD` and `304 Not Modified` responses,
    /// the header is permitted, provided its value
    /// follows the requirements defined by HTTP
    /// semantics.
    ///
    /// This method only determines whether the header
    /// is permitted. It does not calculate or validate its value.
    ///
    /// # Returns
    ///
    /// - `true` if the Content-Length header is permitted.
    /// - `false` otherwise.
    pub fn allows_content_length(&self) -> bool {
        self.status != StatusCode::NoContent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_request_cannot_have_body() {
        let response = Response::new();

        assert!(!response.allows_body(&Method::HEAD));
    }

    #[test]
    fn no_content_response_cannot_have_body() {
        let mut response = Response::new();
        response.set_status(StatusCode::NoContent);

        assert!(!response.allows_body(&Method::GET));
    }

    #[test]
    fn not_modified_response_cannot_have_body() {
        let mut response = Response::new();
        response.set_status(StatusCode::NotModified);

        assert!(!response.allows_body(&Method::GET));
    }

    #[test]
    fn methods_can_have_body() {
        let response = Response::new();

        let methods = [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ];

        for method in methods {
            assert!(
                response.allows_body(&method),
                "{method:?} should allow a response body"
            );
        }
    }

    #[test]
    fn content_length_is_not_allowed_for_no_content() {
        let mut response = Response::new();
        response.set_status(StatusCode::NoContent);

        assert!(!response.allows_content_length());
    }

    #[test]
    fn content_length_is_allowed_for_other_statuses() {
        let statuses = [
            StatusCode::Ok,
            StatusCode::Created,
            StatusCode::Accepted,
            StatusCode::NotModified,
        ];

        for status in statuses {
            let mut response = Response::new();
            response.set_status(status);

            assert!(
                response.allows_content_length(),
                "{status:?} should allow Content-Length"
            );
        }
    }
}
