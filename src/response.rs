//! Contains necessary types, utilities and tools for HTTP Response handling.

use crate::headers::Header;
use std::collections::HashMap;

/// The response status code.
///
/// Contains variants representing HTTP status code. This `enum` is
/// not exhaustive and it may support new status code in the future.
#[derive(Debug, Clone)]
pub enum StatusCode {
    /// The HTTP status code `200`.
    ///
    /// Represents a successful request.
    Ok,

    /// The HTTP status code `201`.
    ///
    /// The request succeeded and resulted in a new resource
    /// being created.
    Created,

    /// The HTTP status code `202`.
    ///
    /// The request has been accepted for processing, but
    /// processing has not yet been completed.
    Accepted,

    /// The HTTP status code `203`.
    ///
    /// The request succeeded, but the enclosed representation
    /// has been modified by a transforming proxy.
    NonAuthoritativeInformation,

    /// The HTTP status code `204`.
    ///
    /// Represents a successful request, but there
    /// is not content send back in the response
    /// body.
    NoContent,

    /// The HTTP status code `205`.
    ///
    /// The request succeeded. The client is expected to reset
    /// the document view that caused the request.
    ResetContent,

    /// The HTTP status code `206`.
    ///
    /// The server is delivering only part of the requested
    /// resource in response to a range request.
    PartialContent,

    /// The HTTP status code `300`.
    ///
    /// The requested resource has multiple representations
    /// from which the client can choose.
    MultipleChoices,

    /// The HTTP status code `301`.
    ///
    /// The requested resource has been assigned a new
    /// permanent URI.
    MovedPermanently,

    /// The HTTP status code `302`.
    ///
    /// The requested resource temporarily resides under
    /// a different URI.
    Found,

    /// The HTTP status code `303`.
    ///
    /// The server redirects the client to another resource,
    /// which can be retrieved using a GET request.
    SeeOther,

    /// The HTTP status code `304`.
    ///
    /// requested resource has not changed since
    /// the version the client already has.
    NotModified,

    /// The HTTP status code `307`.
    ///
    /// The requested resource temporarily resides under
    /// a different URI. The client must preserve the
    /// original request method.
    TemporaryRedirect,

    /// The HTTP status code `308`.
    ///
    /// The requested resource has been assigned a new
    /// permanent URI. The client must preserve the
    /// original request method.
    PermanentRedirect,

    /// The HTTP status code `400`.
    ///
    /// Represents an error from client-side.
    BadRequest,

    /// The HTTP status code `401`.
    ///
    /// The request has not been applied because it lacks
    /// valid authentication credentials.
    Unauthorized,

    /// The HTTP status code `403`.
    ///
    /// The server understood the request but refuses
    /// to fulfill it.
    Forbidden,

    /// The HTTP status code `404`.
    ///
    /// The requested resource was not found.
    NotFound,

    /// The HTTP status code `405`.
    ///
    /// The server knows the method, but the target
    /// resource doesn't support this method.
    MethodNotAllowed,

    /// The HTTP status code `406`.
    ///
    /// The server cannot produce a response representation
    /// that is acceptable according to the client's
    /// request headers.
    NotAcceptable,

    /// The HTTP status code `408`.
    ///
    /// The request expired. The connection will be closed.
    RequestTimeout,

    /// The HTTP status code `409`.
    ///
    /// The request could not be completed because it
    /// conflicts with the current state of the resource.
    Conflict,

    /// The HTTP status code `410`.
    ///
    /// The requested resource is no longer available
    /// and this condition is likely to be permanent.
    Gone,

    /// The HTTP status code `411`
    ///
    /// The request contains a message body, but neither the
    /// `Transfer-Encoding` nor `Content-Length` header is present.
    LengthRequired,

    /// The HTTP status code `412`.
    ///
    /// One or more request preconditions evaluated to false.
    PreconditionFailed,

    /// The HTTP status code `413`.
    ///
    /// The message body is too large.
    ContentTooLarge,

    /// The HTTP status code `414`.
    ///
    /// The request uri is too large/long.
    UriTooLong,

    /// The HTTP status code `415`.
    ///
    /// The server refuses to process the
    /// request because its content format
    /// is unsupported.
    UnsupportedMediaType,

    /// The HTTP status code `416`.
    ///
    /// None of the requested ranges can be satisfied
    /// by the selected resource.
    RangeNotSatisfiable,

    /// The HTTP status code `417`.
    ///
    /// The server cannot meet the requirements of the
    /// Expect request header field.
    ExpectationFailed,

    /// The HTTP status code `421`.
    ///
    /// The request was directed to a server that cannot
    /// produce a response for the requested URI.
    MisdirectedRequest,

    /// The HTTP status code `422`.
    ///
    /// The server understands the request content type
    /// and syntax, but cannot process its instructions.
    UnprocessableContent,

    /// The HTTP status code `426`.
    ///
    /// The server refuses to perform the request using
    /// the current protocol and requires a protocol upgrade.
    UpgradeRequired,

    /// The HTTP status code `429`.
    ///
    /// The client has sent too many requests within
    /// a given period of time.
    TooManyRequests,

    /// The HTTP status code `431`.
    ///
    /// There are two scenarions where this error can be returned:
    ///
    /// - The request header size is too large.
    /// - The header is numerous.
    RequestHeaderFieldsTooLarge,

    /// The HTTP status code `451`.
    ///
    /// The server refuses to provide the requested
    /// resource for legal reasons.
    UnavailableForLegalReasons,

    /// The HTTP status code `500`.
    ///
    /// A server-side error occuried.
    InternalServerError,

    /// The HTTP status code `501`..
    ///
    /// The message body encoding is not supported.
    NotImplemented,

    /// The HTTP status code `502`.
    ///
    /// The server, while acting as a gateway or proxy,
    /// received an invalid response from an upstream server.
    BadGateway,

    /// The HTTP status code `503`.
    ///
    /// The server is busy.
    ServiceUnavailable,

    /// The HTTP status code `504`.
    ///
    /// The server, while acting as a gateway or proxy,
    /// did not receive a timely response from an upstream server.
    GatewayTimeout,

    /// HTTP status code `505`.
    ///
    /// The HTTP version is not supported by server.
    HttpVersionNotSupported,
}

impl StatusCode {
    /// gets the numeric code from phrasal code.
    pub fn code(&self) -> String {
        match self {
            Self::Ok => 200.to_string(),
            Self::Created => 201.to_string(),
            Self::Accepted => 202.to_string(),
            Self::NonAuthoritativeInformation => 203.to_string(),
            Self::NoContent => 204.to_string(),
            Self::ResetContent => 205.to_string(),
            Self::PartialContent => 206.to_string(),

            Self::MultipleChoices => 300.to_string(),
            Self::MovedPermanently => 301.to_string(),
            Self::Found => 302.to_string(),
            Self::SeeOther => 303.to_string(),
            Self::NotModified => 304.to_string(),
            Self::TemporaryRedirect => 307.to_string(),
            Self::PermanentRedirect => 308.to_string(),

            Self::BadRequest => 400.to_string(),
            Self::Unauthorized => 401.to_string(),
            Self::Forbidden => 403.to_string(),
            Self::NotFound => 404.to_string(),
            Self::MethodNotAllowed => 405.to_string(),
            Self::NotAcceptable => 406.to_string(),
            Self::RequestTimeout => 408.to_string(),
            Self::Conflict => 409.to_string(),
            Self::Gone => 410.to_string(),
            Self::LengthRequired => 411.to_string(),
            Self::PreconditionFailed => 412.to_string(),
            Self::ContentTooLarge => 413.to_string(),
            Self::UriTooLong => 414.to_string(),
            Self::UnsupportedMediaType => 415.to_string(),
            Self::RangeNotSatisfiable => 416.to_string(),
            Self::ExpectationFailed => 417.to_string(),
            Self::MisdirectedRequest => 421.to_string(),
            Self::UnprocessableContent => 422.to_string(),
            Self::UpgradeRequired => 426.to_string(),
            Self::TooManyRequests => 429.to_string(),
            Self::RequestHeaderFieldsTooLarge => 431.to_string(),
            Self::UnavailableForLegalReasons => 451.to_string(),

            Self::InternalServerError => 500.to_string(),
            Self::NotImplemented => 501.to_string(),
            Self::BadGateway => 502.to_string(),
            Self::ServiceUnavailable => 503.to_string(),
            Self::GatewayTimeout => 504.to_string(),
            Self::HttpVersionNotSupported => 505.to_string(),
        }
    }
}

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
        Self {
            status: StatusCode::Ok,
            headers: Header::new(),
            body: None,
        }
    }
}

impl Response {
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
    /// response.set_body(Some(b"Hello World!"))
    /// ```
    pub fn set_body(&mut self, value: Option<&[u8]>) {
        self.body = value.map(|l| l.to_vec());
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
    pub fn body(&self) -> Option<&Vec<u8>> {
        self.body.as_ref()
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
