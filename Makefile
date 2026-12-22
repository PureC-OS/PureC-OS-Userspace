ROOT_DIR ?= $(abspath ..)
BIN_DIR ?= $(ROOT_DIR)/bin
PROGRAM_DIR := $(BIN_DIR)/programs
LIB_DIR := $(BIN_DIR)/lib
LIBPUREC := $(LIB_DIR)/libpurec.a
LD_SCRIPT := $(CURDIR)/ld/userspace.ld

CARGO ?= cargo
TARGET := x86_64-unknown-none
PROFILE_FLAG := --release
TARGET_DIR := $(CURDIR)/target
OUT_DIR := $(TARGET_DIR)/$(TARGET)/release

BINS := hello desk_app desktop
VB_DIR := $(BIN_DIR)/video-backend
LIBVB := $(VB_DIR)/libvb.a
VERSION := $(shell cat VERSION)
PKGREL ?= 1
STAGED := $(BINS:%=$(OUT_DIR)/%)

export RUSTFLAGS := \
	-C no-redzone=yes \
	-C relocation-model=static \
	-C code-model=small \
	-C link-arg=-T$(LD_SCRIPT) \
	-C link-arg=-L$(VB_DIR) \
	-C link-arg=-l:libvb.a \
	-C link-arg=-L$(LIB_DIR) \
	-C link-arg=-l:libpurec.a

.PHONY: all libpurec libvb bins install package
all: install

libpurec:
	$(MAKE) -C $(PUREC_ROOT)/programs/PureC-OS-Core-Programs/libc

libvb:
	$(MAKE) -C $(ROOT_DIR)/video-backend

bins: libpurec libvb $(LD_SCRIPT)
	@if [ $(LIBVB) -nt $(OUT_DIR)/desktop ] || [ $(LIB_DIR)/libpurec.a -nt $(OUT_DIR)/desktop ]; then \
		find crates -name main.rs -exec touch {} +; fi
	$(CARGO) build $(PROFILE_FLAG) --target $(TARGET)

install: bins
	@mkdir -p $(PROGRAM_DIR)
	cp $(OUT_DIR)/hello $(PROGRAM_DIR)/hello-rs
	cp $(OUT_DIR)/desk_app $(PROGRAM_DIR)/desk-app
	cp $(OUT_DIR)/desktop $(PROGRAM_DIR)/desktop-rs
	@echo "staged: $(PROGRAM_DIR)/hello-rs $(PROGRAM_DIR)/desk-app $(PROGRAM_DIR)/desktop-rs"

PKG_OUT := $(BIN_DIR)/repo
PKG_FILE := $(PKG_OUT)/userspace-$(VERSION)-$(PKGREL)-x86_64.pkg.tar.gz
SIGN_KEY ?= $(HOME)/.config/purec-pkg/signing.pem
APP_ENTRIES := clock calc calendar
ICONS := $(notdir $(wildcard $(CURDIR)/assets/icons/*.icn))
WALLPAPERS := $(notdir $(wildcard $(CURDIR)/assets/wallpapers/*.png))
FONTS := $(notdir $(wildcard $(CURDIR)/assets/fonts/*.ttf))
THEMES := $(notdir $(wildcard $(CURDIR)/data/desktop/themes/*.toml))

package: bins
	@mkdir -p $(PKG_OUT)
	rm -f $(PKG_OUT)/userspace-*.pkg.tar.gz*
	python3 $(PUREC_ROOT)/mk/pkg/mkpkg.py --name userspace --version $(VERSION)-$(PKGREL) \
		--desc "PureC OS desktop: shell, panels and applications on video-backend" \
		--depend "video-backend>=2.0.0" -o $(PKG_OUT) \
		--file usr/bin/desktop-rs=$(OUT_DIR)/desktop \
		--file usr/bin/desk-app=$(OUT_DIR)/desk_app \
		--file usr/bin/hello-rs=$(OUT_DIR)/hello \
		$(foreach e,$(APP_ENTRIES),--file usr/share/applications/$(e).desktop=$(CURDIR)/desktop_entries/$(e).desktop) \
		$(foreach i,$(ICONS),--file usr/share/icons/purec/$(i)=$(CURDIR)/assets/icons/$(i)) \
		--file usr/share/icons/purec/NOTICE=$(CURDIR)/assets/icons/NOTICE \
		$(foreach w,$(WALLPAPERS),--file usr/share/wallpapers/$(w)=$(CURDIR)/assets/wallpapers/$(w)) \
		$(foreach f,$(FONTS),--file usr/share/fonts/purec/$(f)=$(CURDIR)/assets/fonts/$(f)) \
		--file usr/share/fonts/purec/NOTICE=$(CURDIR)/assets/fonts/NOTICE \
		--file usr/share/purec/desktop/desktop.toml=$(CURDIR)/data/desktop/desktop.toml \
		--file usr/share/purec/desktop/monitor.toml=$(CURDIR)/data/desktop/monitor.toml \
		$(foreach t,$(THEMES),--file usr/share/purec/desktop/themes/$(t)=$(CURDIR)/data/desktop/themes/$(t)) \
		--file usr/lib/init/system/desktop.service=$(CURDIR)/units/desktop.service \
		--file usr/lib/init/system/graphical.target.wants/desktop.service=$(CURDIR)/units/desktop.service
	if [ -f "$(SIGN_KEY)" ]; then python3 $(PUREC_ROOT)/mk/pkg/pkgsign.py sign $(SIGN_KEY) $(PKG_FILE) $(PKG_FILE).sig; fi
	@ls -l $(PKG_OUT)/userspace-*
