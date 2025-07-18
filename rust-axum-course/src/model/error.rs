use serde::Serialize;
use crate::mode::store;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub enum Error {
    // -- Modules
    Store(store::Error),
}

// region: --- Froms

impl From<store::Error> for Error {
    fn from(val: store::Error) -> Self {
        Self::Store(val)
    }
}

// endregion: -- Froms
