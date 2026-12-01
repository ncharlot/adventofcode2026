format:
	@cargo fmt

lint:
	@cargo clippy

run:
	@cargo run -- $(DAY) my-inputs/input$(DAY).txt

run-build:
	@cargo build --release
	@time ./target/release/aoc $(DAY) my-inputs/input$(DAY).txt

test:
	@cargo test
