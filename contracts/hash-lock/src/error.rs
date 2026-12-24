use ckb_std::error::SysError;

/// The script's exit codes.
#[repr(i8)]
pub enum Error {
    IndexOutOfBound = 1,
    ItemMissing,
    LengthNotEnough,
    Encoding,
    /// The args are not a 32-byte hash.
    InvalidArgs,
    /// The group's first witness has no `lock` field.
    MissingSecret,
    /// The secret does not hash to the args.
    WrongSecret,
}

impl From<SysError> for Error {
    fn from(err: SysError) -> Self {
        match err {
            SysError::IndexOutOfBound => Self::IndexOutOfBound,
            SysError::ItemMissing => Self::ItemMissing,
            SysError::LengthNotEnough(_) => Self::LengthNotEnough,
            _ => Self::Encoding,
        }
    }
}
