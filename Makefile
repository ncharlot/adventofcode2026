format:
	@cargo fmt

lint:
	@cargo clippy

answer:
	@cargo run -- $(DAY) my-inputs/input$(DAY).txt

answer-build:
	@cargo build --release
	@time ./target/release/aoc $(DAY) my-inputs/input$(DAY).txt

test:
	@cargo test $(TEST)
