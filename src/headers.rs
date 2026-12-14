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
}