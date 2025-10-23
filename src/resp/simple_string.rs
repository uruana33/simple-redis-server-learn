use std::ops::Deref;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct SimpleString(pub(crate) String);

impl SimpleString {
    pub fn new(value: impl Into<String>) -> Self {
        SimpleString(value.into())
    }
}

impl Deref for SimpleString {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
