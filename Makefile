CAFE_SYSROOT = $(CURDIR)/root

NVME_MI_UNIX = $(CAFE_SYSROOT)/bin/nvme-mi-unix
NVME = $(CAFE_SYSROOT)/bin/nvme

GDB =
ifeq ($(D), 1)
GDB = gdb --args
endif

STRACE =
ifeq ($(S), 1)
STRACE = strace -tt -y -Y -x -s 4096 -f
endif

.PHONY: all
all: test

$(CAFE_SYSROOT): Makefile
	mkdir -p $@

include Makefile.nvme-cli
include Makefile.nvme-mi-unix

.PHONY: nvme-help
nvme-help: $(NVME)
	LD_LIBRARY_PATH=$(CAFE_SYSROOT)/lib/x86_64-linux-gnu $(NVME) --help

include Makefile.tests

.PHONY: test
test: $(TESTS)

.PHONY: destructive-tests
destructive-tests: $(DESTRUCTIVE_TESTS)

.PHONY: clean
clean: clean-nvme-cli clean-nvme-mi-unix
	$(RM) .stamp.*
	$(RM) -r $(CAFE_SYSROOT)

.PHONY: update
update: update-nvme-mi-unix
