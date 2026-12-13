# Makefile for egglog-demo web build and deploy

.PHONY: all build dist serve clean static/examples.json

PORT ?= 8080

all: build dist

build: tutorial-upstream
	RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target no-modules --no-typescript

dist: static/examples.json static/ pkg/
	mkdir -p  $@
	cp -rf static/*  $@
	cp -rf pkg/*  $@

tutorial-upstream:
	git clone https://github.com/egraphs-good/egglog-tutorial.git --depth 1 $@

# Build, then serve the demo at http://localhost:$(PORT).
serve: all
	python3 -m http.server $(PORT) --directory dist

# Regenerated on every build so examples stay current. Written to a temporary
# file first so a failed run leaves no empty examples.json behind.
static/examples.json: tutorial-upstream
	trap 'rm -f $@.tmp' EXIT; ./examples.py > $@.tmp && mv $@.tmp $@

clean:
	rm -rf pkg dist tutorial-upstream static/examples.json static/examples.json.tmp
