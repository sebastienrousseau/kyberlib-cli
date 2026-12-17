# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Standard variables: override any of them on the command line, for
# example `make install PREFIX=$HOME/.local` or `make CARGO=cargo +1.89.0`.

CARGO ?= cargo
INSTALL ?= install
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
DESTDIR ?=

BIN = kyberlib-cli

.PHONY: all build test fmt-check clippy lint coverage ci check-docs install uninstall demo

all: build

build:
	$(CARGO) build --release --locked

test:
	$(CARGO) test --locked

fmt-check:
	$(CARGO) fmt --all -- --check

clippy:
	$(CARGO) clippy --locked --all-targets -- -D warnings

lint: fmt-check clippy

# Needs cargo-llvm-cov (`cargo install cargo-llvm-cov`); CI runs the same gate.
coverage:
	$(CARGO) llvm-cov --locked --summary-only --fail-under-lines 80

ci: lint test

check-docs:
	python3 scripts/check_docs.py
	python3 scripts/test_release_notes.py

install: build
	$(INSTALL) -d $(DESTDIR)$(BINDIR)
	$(INSTALL) -m 0755 target/release/$(BIN) $(DESTDIR)$(BINDIR)/$(BIN)

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/$(BIN)

demo:
	vhs .github/demo.tape
