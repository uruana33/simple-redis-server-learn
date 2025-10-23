use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
};

use crate::RespFrame;

#[derive(Debug, PartialEq, Clone)]
pub struct RespMap(pub(crate) BTreeMap<String, RespFrame>);

impl RespMap {
    pub fn new() -> Self {
        RespMap(BTreeMap::new())
    }
}

impl Default for RespMap {
    fn default() -> Self {
        Self::new()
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

impl DerefMut for RespMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
