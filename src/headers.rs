//! Provides the type `Header` and associated tools for HTTP header handling.

use std::collections::HashMap;

/// The HTTP headers.
/// 
/// The `Header` type provides an abstraction over HTTP 
/// headers used by both [`Response`] and [`Request`],
/// providing tools for headers management.
#[derive(Debug)]
pub struct Header {
    headers: HashMap<String, String>
}

impl Header {
    /// Creates a new empty `Header` instance.
    pub fn new() -> Self {
        Self {
            headers: HashMap::new()
        }
    }
    
    /// Creates a new instance of `Header` from the given `HashMap`.
    pub fn from(value: HashMap<String, String>) -> Self {
        Self { headers: value }
    }

    /// Inserts a single *key* and *value* into `Header`.
    /// The header key is formatted in lowercase.
    /// 
    /// Note that if you insert an existing key, its value is replaced.
    pub fn insert_header(&mut self, values: (&str, &str)) {
        self.headers.insert(
            values.0.to_lowercase(), 
            values.1.to_lowercase()
        );
    }

    /// Inserts multiples headers into `Header`. The header key 
    /// is formatted in lowercase.
    /// 
    /// Note that if you insert an existing key, its value is replaced.
    /// ```no_run
    /// # use cinis_http_core::headers::Header;
    /// 
    /// # fn main() {
    /// let mut header = Header::new();
    /// header.insert_headers(vec![
    ///     ("Content-Length", "10"),
    ///     ("Host", "127.0.0.1"),
    ///     ("Connection", "close")
    /// ])
    /// # }
    /// ```
    pub fn insert_headers(&mut self, values: Vec<(&str, &str)>) {
        let values = values.iter().map(|value| {(
            value.0.to_lowercase(), 
            value.1.to_lowercase()
        )});
        
        self.headers.extend(values);
    }

    /// Checks if the given key exists
    pub fn check_key(&self, key: &str) -> bool {
        self.headers.contains_key(key)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn insert_headers_successfully() {
        let mut header = Header::new();

        header.insert_header(("connection","close"));

        assert!(header.check_key("connection"));

        header.insert_headers(vec![
            ("Content-Length", "10"),
            ("Host", "127.0.0.1")
        ]);

        assert!(header.check_key("content-length"));
        assert!(header.check_key("host"));
    }
}