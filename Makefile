format:
	@cargo fmt

run:
	@cargo run -- $(DAY) inputs/input$(DAY).txt

run-build:
	@cargo build --release
	@time ./target/release/aoc $(DAY) inputs/my-input$(DAY).txt

test:
	@cargo test
