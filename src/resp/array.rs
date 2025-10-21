use std::ops::Deref;

use crate::RespFrame;

pub struct RespArray(pub(crate) Vec<RespFrame>);

impl RespArray {
    pub fn new(value: Vec<RespFrame>) -> Self {
        RespArray(value)
    }
}

impl IntoIterator for RespArray {
    type Item = RespFrame;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl Deref for RespArray {
    type Target = Vec<RespFrame>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub struct RespNullArray;
