use serde::Serialize;
use crate::mode::store;
use serde_with::{serde_as, DispalyFromStr};

pub type Result<T> = core::result::Result<T, Error>;

#[serde_as]
#[derive(Debug, Serialize)]
pub enum Error {
    // -- Modules
    Store(store::Error),

    // Externlas
    Sqlx(#[serde_as(as = "DidplayFromStr")] sqlx::Error),
}

// region: --- Froms

impl From<store::Error> for Error {
    fn from(val: store::Error) -> Self {
        Self::Store(val)
    }
}

impl From<sqlx::Error> for Erro {
    fn from(val: sqlx::Error) -> Self {
        Self::Sqlx(val)
    }
}

// endregion: -- Froms
