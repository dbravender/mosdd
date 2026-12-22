.PHONY: check lock test core pre-commit
CLI = --frozen --manifest-path cli/Cargo.toml

check lock:
	cargo run --quiet $(CLI) -- $(filter lock,$@)

# Include deletion-only commits, which filename filters miss.
pre-commit:
	@if git diff --cached --quiet -- . ':!trials' && ! git diff --cached --quiet -- :/; then exit 0; fi; \
	untracked=$$(git ls-files --others --exclude-standard -- cli Makefile README.md SKILL.md principles.md prek.toml sdd.lock) || exit 1; \
	if test -n "$$untracked"; then echo "Unstaged core files: $$untracked"; exit 1; fi; \
	$(MAKE) core

core:
	git diff --cached --check -- . ':!trials'
	cd cli && cargo fmt --all --check
	cargo clippy $(CLI) --all-targets --all-features -- -D warnings
	cargo run --quiet $(CLI) -- cli
	unset $$(git rev-parse --local-env-vars); cargo test $(CLI) --all-targets --all-features

test:
	cargo test $(CLI)
	cargo test $(CLI) --test mutations -- --ignored
	cd trials && shasum -a 256 -c pilot.sha256 reference.sha256
	cd trials && go test -count=1 ./clean ./glob ./glob/pilot ./unquote ./csv ./ranges ./attachment ./crdt ./merge ./recurrence
	@set -e; d=$$(mktemp -d); trap 'rm -f "$$d/candidate.go" "$$d/grid_test.go"; rmdir "$$d"' EXIT; \
	for n in attachment csv ranges; do \
		cp trials/$$n/replay/candidate.go "$$d/candidate.go"; \
		cp trials/$$n/$${n}_test.go "$$d/grid_test.go"; \
		go test -count=1 "$$d/candidate.go" "$$d/grid_test.go"; \
	done
	cd trials/inventory && python3 -B -m unittest test_change
	cd trials/checkout && PYTHONPATH=starter python3 -B -m unittest test_change
	cd trials/checkout && PYTHONPATH=updated:starter python3 -B -m unittest tests.test_supermarket
	cd trials && PYTHONPATH=checkout:checkout/starter python3 -B -m unittest compare_python.Translations
