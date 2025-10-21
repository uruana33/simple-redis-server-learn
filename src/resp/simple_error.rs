use std::ops::Deref;

pub struct SimpleError(pub(crate) String);

impl SimpleError {
    pub fn new(value: impl Into<String>) -> Self {
        SimpleError(value.into())
    }
}

impl Deref for SimpleError {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
