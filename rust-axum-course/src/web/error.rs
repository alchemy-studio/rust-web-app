use std::fmt;
use crate::model;
use crate::crypt;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub enum Error {
    // Login
    LoginFailUsernameNotFound,
    LoginFailUserHasNowPwd {user_id: i64},
    LoginFailPwdNotMatching {user_id: i64},

    // CtxExtError
    CtxExt(web::mw_auth::CtxExtError),

    // Modules
    Model(model::Error),
    Crypt(crypt::Error),

}

// region: --- Error Boilerplate

impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> core::result::Result<(), fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}

// endregion: --- Error Boilerplate

impl From<model::Error> for Error {
    fn from(val: crate::model::Error) -> Self {
        Self::Model(val)
    }
}

impl From<crypt::Error> for Error {
    fn from(val: crate::model::Error) -> Self {
        Self::Crypt(val)
    }
}

