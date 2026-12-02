use anyhow::Context;
use std::borrow::Cow;
use std::fs;
use std::ops::Deref;
use std::path::PathBuf;

pub struct Input(Cow<'static, str>);

const BASE_PATH: &str = "input/";

impl Input {
    pub fn new(day: u8) -> anyhow::Result<Self> {
        let path = PathBuf::from(BASE_PATH).join(format!("{day:02}.txt"));
        let text = fs::read_to_string(&path).with_context(|| path.to_string_lossy().to_string())?;
        Ok(Self(text.into()))
    }
    pub fn new_debug(text: &'static str) -> Self {
        Self(text.into())
    }
}

impl Deref for Input {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for Input {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
