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

    /// Inserts a single header with a list value.
    /// 
    /// ```no_run
    /// # use cinis_http_core::headers::Header;
    /// # fn main() {
    /// let mut header = Header::new();
    /// 
    /// header.insert_header_values((
    ///     "Allow", 
    ///     vec!["GET", "POST", "UPDATE"]
    /// ));
    /// 
    /// // insert value is something like: allow: GET, POST, UPDATE.
    /// # }
    /// ```
    pub fn insert_header_values(&mut self, value: (&str, Vec<&str>)) {
        self.headers.insert(
            value.0.to_lowercase(), 
            value.1.join(",")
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
    /// ]);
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

    /// Gets the length of `Header`.
    pub fn len(&self) -> usize {
        self.headers.len()
    }

    /// Returns `true` if the `Header` is empty.
    /// Otherwise, returns `false`.
    pub fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }

    /// Gets a corresponding header with a given key,
    /// if any.
    pub fn get(&self, key: &str) -> Option<&str> {
       self.headers.get(key).map(|v| v.as_str())
    }

    /// Gets a reference to the internal [`HashMap`].
    ///
    /// This type provides an additional layer of indirection
    /// between the caller and the internal `HashMap` for
    /// simplicity. However, you may need functionality from
    /// `HashMap` that is not yet provided by the `Header` type.
    pub fn as_hashmap(&self) -> &HashMap<String, String> {
        &self.headers
    }
}

impl<'a> IntoIterator for &'a Header {
    type Item = (&'a String, &'a String);
    type IntoIter = std::collections::hash_map::Iter<'a, String, String>;
    
    fn into_iter(self) -> Self::IntoIter {
        self.headers.iter()
    }
}

#[cfg(feature = "header-utilities")]
impl Header {
    /// Checks the value of *Connection* header.
    /// 
    /// If *Connection* header value is `close`, `true`
    /// is returned. Otherwise `false` is returned.
    /// 
    /// Note that `false` is returned in all scenarios
    /// different from `Connection = "close"`.
    pub fn should_close_conn(&self) -> bool {
        let value = self.headers.get("connection");
        
        match value {
            Some(v) => {
                if v.to_lowercase() == "close" {
                    return true
                } 

                false
            },
            None => return false
        }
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

    #[test]
    #[cfg(feature = "header-utilities")]
    fn should_close_conn_detects_correctly() {
        let mut header = Header::new();
        
        assert!(!header.should_close_conn());
        header.insert_header(("Connection", "close"));
        assert!(header.should_close_conn())
    }

    #[test]
    fn insert_header_values() {
        let mut header = Header::new();
        
        header.insert_header_values((
            "Allow",
            vec!["GET", "POST", "UPDATE"]
        ));

        let value = header.get("allow").unwrap();
        let mut value = value.split(",");

        assert_eq!("GET", value.next().unwrap());
        assert_eq!("POST", value.next().unwrap());
        assert_eq!("UPDATE", value.next().unwrap());

    }
}