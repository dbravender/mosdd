.PHONY: check lock test test-money core pre-commit check-lf
CLI = --frozen --manifest-path cli/Cargo.toml

check lock: check-lf
	cargo run --quiet $(CLI) -- $(filter lock,$@)

check-lf core pre-commit test-money test:
	cargo run --quiet $(CLI) --example repo -- $@
