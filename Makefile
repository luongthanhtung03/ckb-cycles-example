# The targets of a ckb-script-templates workspace, plus `cycles-config`: the
# tests leave each transaction they verify as a ckb-debugger mock, and
# `ckb-cycles scan` writes cycles.json from them (both generated, not committed).
MODE := release
BUILD_DIR := build/$(MODE)
TARGET := riscv64imac-unknown-none-elf
CARGO_TARGET_DIR ?= target
CONTRACTS := hash-lock
# rustup's llvm-tools (rust-toolchain.toml installs it), so no system LLVM is needed.
OBJCOPY ?= $(shell rustc --print sysroot)/lib/rustlib/$(shell rustc -vV | sed -n 's/^host: //p')/bin/llvm-objcopy
CKB_CYCLES ?= npx -y -p ckb-cycle-tools@1.8.0 ckb-cycles
CYCLES_MOCKS := $(CARGO_TARGET_DIR)/ckb-cycles

# build/release/<name> is the deployed (stripped) binary; <name>.debug keeps
# the symbols, for the per-function cycles in the report.
build:
	cargo build --release --target $(TARGET) $(foreach c,$(CONTRACTS),-p $(c))
	mkdir -p $(BUILD_DIR)
	for c in $(CONTRACTS); do \
		cp $(CARGO_TARGET_DIR)/$(TARGET)/$(MODE)/$$c $(BUILD_DIR)/$$c.debug; \
		"$(OBJCOPY)" --strip-debug --strip-all $(BUILD_DIR)/$$c.debug $(BUILD_DIR)/$$c; \
	done

test: build
	cargo test -p tests

# One scenario per mock; the binaries are matched by the code the tests deployed.
cycles-config: build
	rm -rf $(CYCLES_MOCKS)
	CKB_CYCLES_MOCKS="$(abspath $(CYCLES_MOCKS))" cargo test -p tests
	$(CKB_CYCLES) scan $(CYCLES_MOCKS) --binaries $(BUILD_DIR) --functions -o cycles.json

cycles: cycles-config
	$(CKB_CYCLES) report cycles.json

clean:
	rm -rf build
	cargo clean

.PHONY: build test cycles-config cycles clean
