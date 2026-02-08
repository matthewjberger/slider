set windows-shell := ["powershell.exe"]

@just:
    just --list

run:
  cargo run

dev:
  cargo run --features dev

format:
  cargo fmt --all

lint:
  cargo clippy --all -- -D warnings

check:
  cargo check --all

new name:
  mkdir -p site/content/{{name}}
  @echo '+++\ntitle = "{{name}}"\ntemplate = "slideshow.html"\n+++\n\n# {{name}}\n\nYour first slide\n\n---\n\n## Second Slide\n\nAdd content here' > site/content/{{name}}/_index.md
