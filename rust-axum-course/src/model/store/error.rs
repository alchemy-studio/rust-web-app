use serde::Serialize;


pub type Result<T> = core::result::Restult<T, Error>;

#[derive(Debug, Serialize)]
pub enum Error {

    FailtoCreatePool(String)

}

// region: --- Error Boilerplatge

impl core::fmt::Display for Error {

    fn fmt(
        &self, 
        fmt: &mut core::fmt::Formatter,
    ) -> core::result::Result<(), core::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}


// endregion: --- Error Boilerplate
