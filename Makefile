.PHONY: check lock test
check lock:
	cargo run --quiet --locked --manifest-path cli/Cargo.toml -- $(filter lock,$@)

test:
	cargo test --locked --manifest-path cli/Cargo.toml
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
