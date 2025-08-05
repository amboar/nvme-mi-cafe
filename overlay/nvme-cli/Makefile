.PHONY: clean
clean:
	! [ -d build ] || meson compile -C build --clean

.PHONY: prepare
prepare:
	meson subprojects checkout origin/HEAD
	meson setup --force-fallback-for=libnvme --prefix=/ --sbindir=bin --reconfigure build

.PHONY: configure
configure:
	meson setup --force-fallback-for=libnvme --prefix=/ --sbindir=bin --reconfigure build

.PHONY: build
build:
	meson compile -C build

.PHONY: install
install:
	meson install -C build --no-rebuild --destdir=$(SYSROOT)
