.PHONY: check lock test core pre-commit check-lf
CLI = --frozen --manifest-path cli/Cargo.toml

check lock: check-lf
	cargo run --quiet $(CLI) -- $(filter lock,$@)

check-lf:
	@git ls-files --eol -co --exclude-standard | awk '\
		$$1 ~ /^i\/(crlf|mixed)$$/ || $$2 ~ /^w\/(crlf|mixed)$$/ { print "Expected LF:", $$0; bad=1 } \
		END { exit bad }'

# Include deletion-only commits, which filename filters miss.
pre-commit:
	@if git diff --cached --quiet -- . && ! git diff --cached --quiet -- :/; then exit 0; fi; \
	untracked=$$(git ls-files --others --exclude-standard -- .) || exit 1; \
	if test -n "$$untracked"; then echo "Untracked SDD files: $$untracked"; exit 1; fi; \
	$(MAKE) core

core: check-lf
	git diff --cached --check -- .
	cd cli && cargo fmt --all --check
	cargo clippy $(CLI) --all-targets --all-features -- -D warnings
	cargo run --quiet $(CLI) --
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
	cd trials/viterbi && python3 -B -m unittest test_decoder
	cd trials/inventory && python3 -B -m unittest test_change
	cd trials/checkout && PYTHONPATH=starter python3 -B -m unittest test_change
	cd trials/checkout && PYTHONPATH=updated:starter python3 -B -m unittest tests.test_supermarket
	cd trials && PYTHONPATH=checkout:checkout/starter python3 -B -m unittest compare_python.Translations
