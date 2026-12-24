use ckb_testtool::ckb_error::Error;
use ckb_testtool::ckb_types::bytes::Bytes;
use ckb_testtool::ckb_types::core::{Cycle, TransactionView};
use ckb_testtool::context::Context;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// build/release/<name>, where `make build` puts each contract.
pub fn load_binary(name: &str) -> Bytes {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../build/release").join(name);
    std::fs::read(&path).unwrap_or_else(|_| panic!("{path:?} is missing: run make build")).into()
}

/// `context.verify_tx(tx, max_cycles)`, and, when `CKB_CYCLES_MOCKS` names a
/// directory, the transaction written there as a ckb-debugger mock named after
/// the test (`tests::test_x` is `tests.test_x.json`, a second transaction in the
/// same test `tests.test_x-2.json`), accepted or rejected. `ckb-cycles scan`
/// turns that directory into cycles.json (`make cycles-config`).
///
/// A copy of ckb-cycle-tools' `integrations/ckb-testtool` helper (MIT):
/// https://github.com/luongthanhtung03/ckb-cycle-tools/tree/main/integrations/ckb-testtool
pub fn verify_tx(context: &Context, tx: &TransactionView, max_cycles: u64) -> Result<Cycle, Error> {
    let result = context.verify_tx(tx, max_cycles);
    if let Some(dir) = std::env::var_os("CKB_CYCLES_MOCKS") {
        let test = std::thread::current().name().filter(|n| *n != "main").unwrap_or("tx").replace("::", ".");
        let mock = context.dump_tx(tx).expect("ckb-testtool could not dump the transaction");
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("CKB_CYCLES_MOCKS: cannot create the directory");
        let mut file = dir.join(format!("{test}.json"));
        for n in 2.. {
            if !file.exists() {
                break;
            }
            file = dir.join(format!("{test}-{n}.json"));
        }
        std::fs::write(&file, serde_json::to_string_pretty(&mock).unwrap()).expect("CKB_CYCLES_MOCKS: cannot write");
    }
    result
}
