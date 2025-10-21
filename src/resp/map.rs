use std::{collections::BTreeMap, ops::Deref};

use crate::RespFrame;

pub struct RespMap(pub(crate) BTreeMap<String, RespFrame>);

impl RespMap {
    pub fn new(value: BTreeMap<String, RespFrame>) -> Self {
        RespMap(value)
    }
}

impl IntoIterator for RespMap {
    type Item = (String, RespFrame);
    type IntoIter = std::collections::btree_map::IntoIter<String, RespFrame>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl Deref for RespMap {
    type Target = BTreeMap<String, RespFrame>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
