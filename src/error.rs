use std::{io, string::FromUtf16Error};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid product data")]
    InvalidProductData(),

    #[error("out of memory")]
    OutOfMemory(),

    #[error("failed to launch uninstaller")]
    Execution(#[source] io::Error),

    #[error("failed to transcode uuid")]
    WstrConversion(#[source] FromUtf16Error),

    #[error("failed to open package")]
    MsiOpen(),

    #[error("failed to query package's database")]
    MsiQuery(),

    #[error("invalid query")]
    InvalidQuery(),

    #[error("upgrade code longer than expected")]
    UpgradeCodeTooLong(),

    #[error("unknown upgrade code")]
    UnknownUpgradeCode(),

    #[error("failed to perform operation")]
    InvalidOperation(),

    #[error("failed to parse uuid")]
    UuidParse(#[source] uuid::Error),
}

impl Error {
    pub fn print(&self) {
        eprintln!("\x1b[91merror:\x1b[0m {self}");
    }
}
