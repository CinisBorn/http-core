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
    /// 
    /// Note that if you insert an existing key, its value is replaced.
    pub fn insert_header(&mut self, values: (String, String)) {
        self.headers.insert(values.0, values.1);
    }

    /// Inserts multiples headers into `Header`.
    /// 
    /// Note that if you insert an existing key, its value is replaced.
    /// ```no_run
    /// # use cinis_http_core::headers::Header;
    /// 
    /// # fn main() {
    /// let mut header = Header::new();
    /// header.insert_headers(vec![
    ///     ("Content-Length".to_string(),  "10".to_string()),
    ///     ("Host".to_string(), "127.0.0.1".to_string()),
    ///     ("Connection".to_string(), "close".to_string())
    /// ])
    /// # }
    /// ```
    pub fn insert_headers(&mut self, values: Vec<(String, String)>) {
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

        header.insert_header((
            String::from("Connection"),
            String::from("close")
        ));

        assert!(header.check_key("Connection"));

        header.insert_headers(vec![
            (String::from("Content-Length"), String::from("10")),
            (String::from("Host"), String::from("127.0.0.1"))
        ]);

        assert!(header.check_key("Content-Length"));
        assert!(header.check_key("Host"));
    }
}