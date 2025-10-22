use std::ops::Deref;

#[derive(Debug, PartialEq, Eq)]
pub struct BulkString(pub(crate) Vec<u8>);

impl BulkString {
    pub fn new(value: Vec<u8>) -> Self {
        BulkString(value)
    }
}

impl Deref for BulkString {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RespNullBulkString;
