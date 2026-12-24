# ckb-cycles-example

A small CKB script project that runs the
[CKB cycle report](https://github.com/luongthanhtung03/ckb-cycles-action) Action
(`luongthanhtung03/ckb-cycles-action@v1`) on every pull request. It is laid out
like a [ckb-script-templates](https://github.com/nervosnetwork/ckb-script-templates)
workspace: one Rust contract, tests on
[ckb-testtool](https://github.com/nervosnetwork/ckb-testtool), a Makefile.

On a pull request the Action builds the contract from the PR and from its
base, replays every test transaction in ckb-debugger with each build, and
posts the cycles per script group, base against head, as a table in the job
summary and in one comment that each push updates. On a push to `main` the
job summary lists the head's cycles alone. Both are under the Actions tab.

## The contract

`contracts/hash-lock` is a lock that opens for whoever knows a secret. Its
args are the 32-byte blake2b-256 hash (CKB's personalization) of the secret;
the first witness of the script group is a `WitnessArgs` whose `lock` field
holds the secret. The secret is hashed as it is read from the witness, 1 KiB
at a time, so its cost grows with its length.

| Exit code | |
|---:|---|
| 0 | the secret matches |
| 1 to 4 | syscall errors (no witness, bad encoding) |
| 5 | the args are not a 32-byte hash |
| 6 | the witness has no `lock` field |
| 7 | the secret does not match |

`tests/src/tests.rs` has five tests: a short and a 4 KiB secret, three inputs
in one group, a wrong secret and a missing one.

## How the report is made

```
make cycles-config    # build, run the tests, write cycles.json
```

1. `make build` builds the contract for `riscv64imac-unknown-none-elf` and
   writes `build/release/hash-lock` (stripped, as deployed) and
   `hash-lock.debug` (with symbols, so the report can name functions).
2. The tests run with `CKB_CYCLES_MOCKS` set. `verify_tx` in
   `tests/src/lib.rs` then writes each transaction it verifies to
   `target/ckb-cycles/` as a ckb-debugger mock transaction.
3. `ckb-cycles scan` (from [ckb-cycle-tools](https://github.com/luongthanhtung03/ckb-cycle-tools))
   writes `cycles.json`: one scenario per mock, and the binary the tests
   deployed, matched by its code hash.

In [`.github/workflows/cycles.yml`](.github/workflows/cycles.yml) that runs
before the Action. The Action then builds the base commit too (`build: make
build`) and measures it with the PR's `cycles.json` and mocks
(`base-config: head`), so both sides replay the same transactions. A script
group that grows by more than 5%, or that accepted and now rejects, fails the
check (`fail-above: 5`). `fail-on-result-change` is left off: it also fails on
every new group that rejects, which here means every test of a rejection (and
so every push to `main`, which has no base).

`cycles.json` and the mocks are generated on each run and not committed.

## Use it in your project

1. **Tests.** Copy `verify_tx` from [`tests/src/lib.rs`](tests/src/lib.rs)
   into your tests crate (add `serde_json = "1"` to its dependencies) and call
   it where your tests call `context.verify_tx`:

   ```rust
   let cycles = verify_tx(&context, &tx, MAX_CYCLES).expect("pass verification");
   ```

   For the tests `make generate` writes, one substitution changes them all:

   ```
   perl -0pi -e 's/context\s*\.verify_tx\(&tx,/verify_tx(&context, &tx,/g' tests/src/tests.rs
   ```

2. **Makefile.** Add the `cycles-config` target from this [`Makefile`](Makefile)
   (your `build` target already writes `build/release/<name>`; the template
   also writes `<name>.debug`).

3. **Workflow.** Copy [`.github/workflows/cycles.yml`](.github/workflows/cycles.yml).
   It needs `contents: read` and `pull-requests: write`.

The workflow refers to the Action as `@v1`, a tag that moves to each `v1.x.y`
release, because showing that reference is what this repository is for. Every
other action is pinned to a commit SHA. To pin the cycle report too, use the
commit `v1` points to, with the version in a comment:
`luongthanhtung03/ckb-cycles-action@<sha> # v1.0.0`.

### Pull requests from forks

In the one-job setup the PR's build runs in the job that holds the token that
can comment. That is fine for pull requests from branches of your own
repository. For pull requests from forks, use the two workflows in
[`examples/fork-safe/`](examples/fork-safe) instead: `cycles.yml` measures with
a read-only token and uploads the report as an artifact, and
`cycles-comment.yml` (on `workflow_run`, from the default branch) posts it
without checking out or running anything from the PR. Copy both into
`.github/workflows/`, replacing the one-job `cycles.yml`. Comments start once
`cycles-comment.yml` is on the default branch. The Action's
[README](https://github.com/luongthanhtung03/ckb-cycles-action#pull-requests-from-forks)
explains the split.

## Run it locally

On Linux or macOS with rustup, make and a C compiler (for ckb-testtool):

```
make test             # build and run the tests
make cycles           # also report each test's cycles (needs ckb-debugger on PATH)
```

`rust-toolchain.toml` pins Rust 1.99.0 with the RISC-V target and
`llvm-tools` (for `llvm-objcopy`). The contract uses ckb-std without its
default features: no C code, so no clang, and no molecule types (CKB-VM has no
atomic instructions, and `bytes` needs them).

## License

MIT
