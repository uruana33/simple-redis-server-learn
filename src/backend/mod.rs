use std::{ops::Deref, sync::Arc};

use dashmap::DashMap;

use crate::RespFrame;

#[derive(Debug, Clone)]
pub struct Backend(Arc<BackendInner>); // 便于clone和共享

#[derive(Debug)]
pub struct BackendInner {
    pub map: DashMap<String, RespFrame>,
    pub hmap: DashMap<String, DashMap<String, RespFrame>>,
}

impl BackendInner {
    pub fn new() -> Self {
        BackendInner {
            map: DashMap::new(),
            hmap: DashMap::new(),
        }
    }
}

impl Default for BackendInner {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for Backend {
    type Target = BackendInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Default for Backend {
    fn default() -> Self {
        Self::new()
    }
}

// 处理命令的真实存储操作，存放在内存中
impl Backend {
    pub fn new() -> Self {
        Backend(Arc::new(BackendInner::new()))
    }

    pub fn get(&self, key: &str) -> Option<RespFrame> {
        self.map.get(key).map(|v| v.clone())
    }

    pub fn set(&self, key: &str, value: RespFrame) {
        self.map.insert(key.to_string(), value);
    }

    pub fn hget(&self, key: &str, field: &str) -> Option<RespFrame> {
        self.hmap
            .get(key)
            .and_then(|v| v.get(field).map(|v| v.clone()))
    }

    pub fn hset(&self, key: &str, field: &str, value: RespFrame) {
        self.hmap
            .entry(key.to_string())
            .or_default()
            .insert(field.to_string(), value);
    }

    pub fn hgetall(&self, key: &str) -> Option<DashMap<String, RespFrame>> {
        self.hmap.get(key).map(|v| v.clone())
    }
}
