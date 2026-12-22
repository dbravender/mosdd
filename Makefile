.PHONY: check lock test
check lock:
	cargo run --quiet --locked --manifest-path cli/Cargo.toml -- $@ -- $(MAKE) test

test:
	cargo test --locked --manifest-path cli/Cargo.toml
	cd trials/blind && shasum -a 256 -c frozen.sha256 submissions.sha256 masked/frozen.sha256
	cd trials/blind && go test -count=1 clean.go clean_test.go invariants_test.go match.go match_test.go unquote.go unquote_test.go
	@for trial in attachment csv glob ranges; do \
		echo "$$trial"; go test -count=1 trials/$$trial/*.go || exit 1; \
	done
