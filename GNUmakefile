PREFIX ?= /usr/local
DESTDIR ?=

all:
	cargo build --release --locked

test:
	cargo test --locked

install:
	install -d $(DESTDIR)$(PREFIX)/bin

include Makefile
