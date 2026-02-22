# App-level Makefile - delegates to root Makefile
#
# For convenience, you can run make commands from this directory.
# All commands are forwarded to the root Makefile.

ROOT_DIR := $(shell dirname $(realpath $(lastword $(MAKEFILE_LIST))))/..

.PHONY: all build flash clean shell help

# Forward all targets to root Makefile
%:
	@$(MAKE) -C $(ROOT_DIR) $@

# Default target
all:
	@$(MAKE) -C $(ROOT_DIR) all
