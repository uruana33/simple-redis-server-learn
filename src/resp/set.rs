use crate::RespFrame;
use std::ops::Deref;

#[derive(Debug, PartialEq, Clone)]
pub struct RespSet(pub(crate) Vec<RespFrame>);

impl RespSet {
    pub fn new(value: impl Into<Vec<RespFrame>>) -> Self {
        // TODO: 去重
        RespSet(value.into())
    }
}

impl IntoIterator for RespSet {
    type Item = RespFrame;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl Deref for RespSet {
    type Target = Vec<RespFrame>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
