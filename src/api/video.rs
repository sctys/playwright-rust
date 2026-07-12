use crate::imp::{core::*, prelude::*, video::Video as Impl};

#[derive(Debug, Clone)]
pub struct Video {
    inner: Impl,
}

impl Video {
    pub(crate) fn new(inner: Impl) -> Self {
        Self { inner }
    }

    pub fn path(&self) -> Result<PathBuf, Error> {
        self.inner.path()
    }
}
