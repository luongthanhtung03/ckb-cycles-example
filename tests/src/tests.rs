use crate::{load_binary, verify_tx};
use ckb_testtool::ckb_hash::blake2b_256;
use ckb_testtool::ckb_types::{bytes::Bytes, core::TransactionBuilder, core::TransactionView, packed::*, prelude::*};
use ckb_testtool::context::Context;

const MAX_CYCLES: u64 = 10_000_000;

/// `inputs` cells locked by hash-lock with `args`, spent into one output; the
/// first witness is a WitnessArgs whose lock is `secret` (None: no lock).
fn spend(context: &mut Context, args: &[u8], inputs: usize, secret: Option<&[u8]>) -> TransactionView {
    let out_point = context.deploy_cell(load_binary("hash-lock"));
    let lock = context.build_script(&out_point, Bytes::copy_from_slice(args)).expect("script");
    let mut tx = TransactionBuilder::default()
        .output(CellOutput::new_builder().capacity(1000u64 * inputs as u64).lock(lock.clone()).build())
        .output_data(Bytes::new().pack());
    for _ in 0..inputs {
        let cell = context.create_cell(CellOutput::new_builder().capacity(1000u64).lock(lock.clone()).build(), Bytes::new());
        tx = tx.input(CellInput::new_builder().previous_output(cell).build());
    }
    let witness = WitnessArgs::new_builder().lock(secret.map(Bytes::copy_from_slice).pack()).build();
    let tx = tx.witness(witness.as_bytes().pack()).build();
    context.complete_tx(tx)
}

fn hash(secret: &[u8]) -> [u8; 32] {
    blake2b_256(secret)
}

#[test]
fn test_short_secret() {
    let mut context = Context::default();
    let secret: &[u8] = b"correct horse battery staple";
    let tx = spend(&mut context, &hash(secret), 1, Some(secret));
    verify_tx(&context, &tx, MAX_CYCLES).expect("pass verification");
}

#[test]
fn test_long_secret() {
    let mut context = Context::default();
    let secret = vec![0x5au8; 4096];
    let tx = spend(&mut context, &hash(&secret), 1, Some(secret.as_slice()));
    verify_tx(&context, &tx, MAX_CYCLES).expect("pass verification");
}

#[test]
fn test_three_inputs_one_witness() {
    // One script group of three inputs: the lock runs once, on the first witness.
    let mut context = Context::default();
    let secret: &[u8] = b"one secret opens the group";
    let tx = spend(&mut context, &hash(secret), 3, Some(secret));
    verify_tx(&context, &tx, MAX_CYCLES).expect("pass verification");
}

#[test]
fn test_wrong_secret() {
    let mut context = Context::default();
    let tx = spend(&mut context, &hash(b"the real secret"), 1, Some(&b"a guess"[..]));
    verify_tx(&context, &tx, MAX_CYCLES).expect_err("a wrong secret is rejected (exit 7)");
}

#[test]
fn test_missing_secret() {
    let mut context = Context::default();
    let tx = spend(&mut context, &hash(b"the real secret"), 1, None);
    verify_tx(&context, &tx, MAX_CYCLES).expect_err("no secret is rejected (exit 6)");
}
