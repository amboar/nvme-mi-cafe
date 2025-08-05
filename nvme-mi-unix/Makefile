.PHONY: all
all: build

.PHONY: clean
clean:
	cargo clean

.PHONY: install
install:
	cargo install ${CARGO_FLAGS} --debug --root=$(SYSROOT) --path .
