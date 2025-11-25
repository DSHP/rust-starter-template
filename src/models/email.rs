// src/models/email.rs
use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn parse(s: impl AsRef<str>) -> Result<Self> {
        let s = s.as_ref();
        if s.contains('@') && s.contains('.') {
            Ok(Email(s.to_lowercase()))
        } else {
            Err(crate::Error::InvalidEmail)
        }
    }
}

impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
