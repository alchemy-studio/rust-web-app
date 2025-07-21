use serde::Serialize;
use serde_with::{serde_as, DisplayFromStr};
use std::fmt;

pub type Result<T> = core::result::Result<T, Error>;

#[serde_as]
#[derive(Clone, Debug, Serialize)]
pub enum Error {
    EntityNotFound { entity: &'static str, id: i64 },

    // -- Store
    StoreFailToCreatePool(String),

    // -- Externals
    Sqlx(String),
}

// region: --- Froms

impl From<sqlx::Error> for Error {
    fn from(val: sqlx::Error) -> Self {
        Self::Sqlx(val.to_string())
    }
}

// endregion: -- Froms

// region: --- Error Boilerplate

impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> core::result::Result<(), fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}

// endregion: --- Error Boilerplate
