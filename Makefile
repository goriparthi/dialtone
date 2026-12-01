# Every target delegates to cargo or scripts/, so CI, humans and agents run the same code path.
.PHONY: help build test ci status watch release clean

help:
	@echo "dialtone targets:"
	@echo "  make build    Release build of dialtonectl"
	@echo "  make test     Unit tests"
	@echo "  make ci       Everything CI runs"
	@echo "  make status   One live reading (about 1 KB of traffic)"
	@echo "  make watch    Keep measuring, paced by power source"
	@echo "  make release  Sign, notarize and publish a GitHub release"
	@echo "  make clean    Remove target/ and dist/"

build:
	@cargo build --release -p dialtonectl
test:
	@cargo test --workspace
ci:
	@scripts/ci.sh
status:
	@cargo run --quiet --release -p dialtonectl -- status
watch:
	@cargo run --quiet --release -p dialtonectl -- watch
release:
	@scripts/release.sh
clean:
	@rm -rf target dist
