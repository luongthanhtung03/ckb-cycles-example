//! hash-lock: a lock that opens for whoever knows a secret.
//!
//! The script's args are the 32-byte blake2b-256 hash (CKB's personalization,
//! as `ckb-hash` computes it) of the secret. The first witness of the script
//! group is a `WitnessArgs` whose `lock` field holds the secret, of any length:
//! it is hashed as it is read, a chunk at a time.
#![no_std]
#![no_main]

mod error;
mod molecule;

use blake2b_ref::Blake2bBuilder;
use ckb_std::syscalls;
use error::Error;

ckb_std::entry!(program_entry);
ckb_std::default_alloc!();

const CHUNK: usize = 1024;

pub fn program_entry() -> i8 {
    match verify() {
        Ok(()) => 0,
        Err(err) => err as i8,
    }
}

fn verify() -> Result<(), Error> {
    let expected = load_args_hash()?;
    let (start, len) = molecule::witness_lock_range()?.ok_or(Error::MissingSecret)?;
    if hash_witness(start, len)? != expected {
        return Err(Error::WrongSecret);
    }
    Ok(())
}

/// The script's args, which must be a 32-byte hash.
fn load_args_hash() -> Result<[u8; 32], Error> {
    let mut buf = [0u8; 128];
    let len = syscalls::load_script(&mut buf, 0).map_err(|_| Error::InvalidArgs)?;
    let args = molecule::script_args(&buf[..len])?;
    args.try_into().map_err(|_| Error::InvalidArgs)
}

/// blake2b-256 (personalization `ckb-default-hash`) of `len` bytes of the
/// group's first witness, from `start`.
#[inline(never)]
fn hash_witness(start: usize, len: usize) -> Result<[u8; 32], Error> {
    let mut blake2b = Blake2bBuilder::new(32).personal(b"ckb-default-hash").build();
    let mut buf = [0u8; CHUNK];
    let mut done = 0;
    while done < len {
        let n = molecule::load_witness_at(&mut buf, start + done)?.min(len - done);
        if n == 0 {
            return Err(Error::Encoding);
        }
        // Demo of a cycle regression: the same hash, fed one byte per call.
        for byte in &buf[..n] {
            blake2b.update(core::slice::from_ref(byte));
        }
        done += n;
    }
    let mut out = [0u8; 32];
    blake2b.finalize(&mut out);
    Ok(out)
}
