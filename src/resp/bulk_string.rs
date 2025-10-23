use std::ops::Deref;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BulkString(pub(crate) Vec<u8>);

impl BulkString {
    pub fn new(value: impl Into<Vec<u8>>) -> Self {
        BulkString(value.into())
    }
}

impl Deref for BulkString {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<[u8]> for BulkString {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl From<&str> for BulkString {
    fn from(value: &str) -> Self {
        BulkString(value.as_bytes().to_vec())
    }
}

impl From<String> for BulkString {
    fn from(value: String) -> Self {
        BulkString(value.as_bytes().to_vec())
    }
}

impl From<&[u8]> for BulkString {
    fn from(value: &[u8]) -> Self {
        BulkString(value.to_vec())
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RespNullBulkString;
