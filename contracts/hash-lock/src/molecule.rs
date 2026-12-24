//! The two molecule structures the lock reads, parsed by hand from the raw
//! syscall data: `Script` (its args) and `WitnessArgs` (where its lock field is).

use crate::error::Error;
use ckb_std::ckb_constants::Source;
use ckb_std::error::SysError;
use ckb_std::syscalls;

fn u32_at(buf: &[u8], at: usize) -> Result<usize, Error> {
    let bytes = buf.get(at..at + 4).ok_or(Error::Encoding)?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
}

/// A `Script` table (code_hash, hash_type, args): the bytes of args.
pub fn script_args(script: &[u8]) -> Result<&[u8], Error> {
    if u32_at(script, 0)? != script.len() || u32_at(script, 4)? != 16 {
        return Err(Error::Encoding);
    }
    let at = u32_at(script, 12)?;
    let len = u32_at(script, at)?;
    if at + 4 + len != script.len() {
        return Err(Error::Encoding);
    }
    Ok(&script[at + 4..])
}

/// Up to `buf.len()` bytes of the group's first witness from `offset`; returns
/// how many were read.
pub fn load_witness_at(buf: &mut [u8], offset: usize) -> Result<usize, Error> {
    match syscalls::load_witness(buf, offset, 0, Source::GroupInput) {
        Ok(n) => Ok(n),
        Err(SysError::LengthNotEnough(_)) => Ok(buf.len()),
        Err(err) => Err(err.into()),
    }
}

/// The group's first witness as `WitnessArgs` (lock, input_type, output_type,
/// each `BytesOpt`): where the bytes of `lock` start and how many there are,
/// or None when it has no lock.
pub fn witness_lock_range() -> Result<Option<(usize, usize)>, Error> {
    let mut header = [0u8; 20];
    let read = load_witness_at(&mut header, 0)?;
    let total = match syscalls::load_witness(&mut [], 0, 0, Source::GroupInput) {
        Err(SysError::LengthNotEnough(n)) => n,
        Ok(n) => n,
        Err(err) => return Err(err.into()),
    };
    if read < 16 || u32_at(&header, 0)? != total || u32_at(&header, 4)? != 16 {
        return Err(Error::Encoding);
    }
    let lock_at = u32_at(&header, 4)?;
    let lock_end = u32_at(&header, 8)?;
    if lock_end == lock_at {
        return Ok(None);
    }
    if read < 20 || lock_end > total {
        return Err(Error::Encoding);
    }
    let len = u32_at(&header, 16)?;
    if lock_at + 4 + len != lock_end {
        return Err(Error::Encoding);
    }
    Ok(Some((lock_at + 4, len)))
}
