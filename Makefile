BINARY := cleaner
PREFIX ?= $(HOME)/.local/bin
VERSION := $(shell git describe --tags --always --dirty 2>/dev/null || echo dev)

APPDIR ?= /Applications
OS := $(shell uname -s)
# Where install-app puts the Linux binaries, launcher and icon.
LINUX_PREFIX ?= $(HOME)/.local

.PHONY: build test lint a11y install clean scan ui package install-app go-build go-test compare

build:
	cargo build --release

test:
	cargo test --workspace

lint:
	cargo clippy --workspace --all-targets

# Linux only: drives the window through AT-SPI, as a screen reader would.
a11y:
	cargo build --workspace
	scripts/a11y_test.py

# The window runs the engine binary that sits next to it.
ui:
	cargo build --release --workspace
	./target/release/cleaner-ui

install: build
	mkdir -p $(PREFIX)
	install -m 0755 target/release/$(BINARY) $(PREFIX)/$(BINARY)

ifeq ($(OS),Linux)
# dist/cleaner-<v>-linux-<machine>.tar.gz and dist/cleaner_<v>_<arch>.deb.
package:
	scripts/package-linux.sh

# Binaries, launcher and icon under LINUX_PREFIX.
install-app:
	scripts/package-linux.sh install $(LINUX_PREFIX)
else
# dist/Cleaner.app, the release zip and Casks/cleaner.rb for it.
package:
	scripts/package.sh

# A locally built app carries no quarantine flag, so it opens without the
# Gatekeeper prompt a downloaded unsigned app would get.
install-app: package
	rm -rf $(APPDIR)/Cleaner.app
	ditto dist/Cleaner.app $(APPDIR)/Cleaner.app
endif

scan: build
	./target/release/$(BINARY) --dry-run

go-build:
	cd go && go build -ldflags "-s -w -X main.appVersion=$(VERSION)" -o ../bin/$(BINARY)-go .

go-test:
	cd go && go test ./...

compare: build go-build
	scripts/compare.sh bin/$(BINARY)-go target/release/$(BINARY)

clean:
	rm -rf bin target dist
