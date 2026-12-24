//! Request types, utilities and tools.

use crate::{Method, headers::Header};

/// Supported HTTP versions.
#[derive(Debug, PartialEq, Clone)]
pub enum HttpVersion {
    /// HTTP/0.9
    V0_9,

    /// HTTP/1.0
    V1_0,

    /// HTTP/1.1
    V1_1,

    /// HTTP/2
    V2,

    /// HTTP/3
    V3,

    /// Unsupported HTTP version.
    ///
    /// This variant carries the unsupported HTTP version.
    Unsupported(String),
}

impl HttpVersion {
    /// Converts an HTTP version string into its
    /// corresponding [`HttpVersion`] variant.
    ///
    /// Recognizes the following HTTP versions:
    /// - `HTTP/0.9`
    /// - `HTTP/1.0`
    /// - `HTTP/1.1`
    /// - `HTTP/2`
    /// - `HTTP/3`
    ///
    /// Any unrecognized version is preserved in
    /// [`HttpVersion::Unsupported`].
    ///
    /// # Arguments
    ///
    /// `version` - The HTTP version string to
    /// convert.
    ///
    /// # Returns
    ///
    /// The corresponding [`HttpVersion`] variant, or
    /// [`HttpVersion::Unsupported`] if the version
    /// is not recognized.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cinis_http_core::request::HttpVersion;
    ///
    /// let version = HttpVersion::from_http_version("HTTP/1.1");
    /// assert_eq!(version, HttpVersion::V1_1);
    ///
    /// let version = HttpVersion::from_http_version("HTTP/2");
    /// assert_eq!(version, HttpVersion::V2);
    ///
    /// let version = HttpVersion::from_http_version("HTTP/4");
    /// assert_eq!(version, HttpVersion::Unsupported("HTTP/4".to_string()));
    /// ```
    pub fn from_http_version(version: &str) -> Self {
        match version {
            "HTTP/0.9" => Self::V0_9,
            "HTTP/1.0" => Self::V1_0,
            "HTTP/1.1" => Self::V1_1,
            "HTTP/2" => Self::V2,
            "HTTP/3" => Self::V3,
            v => Self::Unsupported(v.to_string()),
        }
    }

    /// Converts a TLS Application-Layer Protocol
    /// Negotiation (ALPN) identifier into its
    /// corresponding [`HttpVersion`] variant.
    ///
    /// Recognizes the following ALPN identifiers:
    ///
    /// - `http/1.1` for HTTP/1.1.
    /// - `h2` for HTTP/2 over TLS.
    /// - `h3` for HTTP/3.
    ///
    /// Any unrecognized identifier is preserved in
    /// [`HttpVersion::Unsupported`].
    ///
    /// # Arguments
    ///
    /// `identifier` - The ALPN protocol identifier
    /// to convert.
    ///
    /// # Returns
    ///
    /// The corresponding [`HttpVersion`] variant, or
    /// [`HttpVersion::Unsupported`] if the identifier
    /// is not recognized.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cinis_http_core::request::HttpVersion;
    /// let version = HttpVersion::from_alpn("h2");
    /// assert_eq!(version, HttpVersion::V2);
    ///
    /// let version = HttpVersion::from_alpn("h3");
    /// assert_eq!(version, HttpVersion::V3);
    ///
    /// let version = HttpVersion::from_alpn("unknown");
    /// assert_eq!(
    ///     version,
    ///     HttpVersion::Unsupported("unknown".to_string())
    /// );
    /// ```
    pub fn from_alpn(identifier: &str) -> Self {
        match identifier {
            "http/1.1" => Self::V1_1,
            "h2" => Self::V2,
            "h3" => Self::V3,
            v => Self::Unsupported(v.to_string()),
        }
    }
}

impl std::fmt::Display for HttpVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::V0_9 => write!(f, "HTTP/0.9"),
            Self::V1_0 => write!(f, "HTTP/1.0"),
            Self::V1_1 => write!(f, "HTTP/1.1"),
            Self::V2 => write!(f, "HTTP/2"),
            Self::V3 => write!(f, "HTTP/3"),
            Self::Unsupported(version) => write!(f, "{version}"),
        }
    }
}

#[derive(Debug)]
/// The request line.
///
/// It contains information about the HTTP version,
/// method and target of [`Request`].
///
/// See more at
/// [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#name-message)
pub struct RequestLine {
    version: HttpVersion,
    method: Method,
    target: String,
}

impl RequestLine {
    /// Builds a new instance of `RequestLine`.
    pub fn build(version: HttpVersion, method: Method, target: &str) -> Self {
        Self {
            version,
            method,
            target: target.to_string(),
        }
    }

    /// Returns the HTTP method of [`Request`].
    ///
    /// See more at [`Method`].
    pub fn method(&self) -> Method {
        self.method
    }

    /// Returns a reference to the target resource
    /// of [`Request`].
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Returns a reference to the HTTP
    /// version of [`Request`]
    pub fn version(&self) -> &HttpVersion {
        &self.version
    }
}

/// The client request.
///
/// Contains information about request line, headers and
/// message body.
///
/// See more about request line at [`RequestLine`].
#[derive(Debug)]
pub struct Request {
    start_line: RequestLine,
    headers: Option<Header>,
    body: Option<Vec<u8>>,
}

impl Request {
    /// Builds a new `Request` instance.
    pub fn build(start_line: RequestLine, headers: Option<Header>, body: Option<Vec<u8>>) -> Self {
        Self {
            start_line,
            headers,
            body,
        }
    }

    /// Returns a reference to the [`RequestLine`].
    pub fn request_line(&self) -> &RequestLine {
        &self.start_line
    }

    /// Returns a reference to the request [`Headers`].
    pub fn headers(&self) -> Option<&Header> {
        self.headers.as_ref()
    }

    /// Returns a reference to the request message body.
    pub fn body(&self) -> Option<&[u8]> {
        self.body.as_deref()
    }
}
