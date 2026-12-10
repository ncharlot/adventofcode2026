TXT = my-inputs/input$(patsubst %b,%,$(patsubst %a,%,$(DAY))).txt

format:
	@cargo fmt

lint:
	@cargo clippy

answer:
	cargo run -- $(DAY) $(TXT)

answer-build:
	@cargo build --release
	@time ./target/release/aoc $(DAY) $(TXT)

test:
	@cargo test $(TEST)
