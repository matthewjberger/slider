set windows-shell := ["powershell.exe"]

@just:
    just --list

run:
  cargo run

format:
  cargo fmt --all

lint:
  cargo clippy --all -- -D warnings

check:
  cargo check --all
