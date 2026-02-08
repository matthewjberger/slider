# Slider

A desktop slideshow application that uses [Bamboo](https://github.com/matthewjberger/bamboo) to generate presentations from markdown and renders them in a native window via [Nightshade](https://github.com/matthewjberger/nightshade)'s embedded WebView2.

## Features

- Write slides in markdown with HTML `<section>` blocks
- Bamboo's built-in slideshow template with keyboard navigation, progress bar, and slide counter
- Site generated at compile time and embedded into a single self-contained binary
- Native desktop window via Nightshade's WebView2

## Prerequisites

- [Rust](https://rustup.rs/) (1.90+, edition 2024)
- [just](https://github.com/casey/just) (optional, for task running)

## Getting Started

```bash
just run

# Or manually:
cargo run
```

## Commands

| Command | Description |
|---------|-------------|
| `just run` | Build and run the app |
| `just check` | Run cargo check |
| `just lint` | Run clippy |
| `just format` | Format code |

## Project Structure

```
src/
└── main.rs              # App entry point, webview setup, static file server

site/
├── bamboo.toml          # Bamboo site configuration
└── content/
    └── _index.md        # Slideshow content (all slides defined here)

build.rs                 # Generates the static site at compile time using bamboo-ssg
```

## How It Works

1. At compile time, `build.rs` uses `bamboo-ssg` to generate a static HTML slideshow from the content in `site/`
2. The generated output is embedded into the binary via `include_dir!`
3. At runtime, a lightweight HTTP server serves the embedded files on a random local port
4. Nightshade opens a WebView2 window pointing at that local server

## Creating Slides

Edit `site/content/_index.md` to define your slides. The file uses TOML frontmatter to select the slideshow template, and each slide is a `<section class="slide">` block:

```markdown
+++
title = "My Presentation"
template = "slideshow.html"
+++

<section class="slide">
<h1>Title Slide</h1>
<p class="subtitle">A subtitle for your presentation</p>
</section>

<section class="slide">
<h2>Bullet Points</h2>
<ul>
<li>First point</li>
<li>Second point</li>
<li>Third point</li>
</ul>
</section>

<section class="slide">
<h2>Code Example</h2>
<pre><code>fn main() {
    println!("Hello, world!");
}</code></pre>
</section>
```

### Slide Elements

Each slide supports any HTML content. Common patterns:

| Element | Usage |
|---------|-------|
| `<h1>` | Title slides with large gradient text |
| `<h2>` | Section headings in accent blue |
| `<p class="subtitle">` | Subtitle text in muted gray |
| `<ul>` / `<li>` | Bullet lists with arrow markers |
| `<pre><code>` | Code blocks with dark background |

### Navigation

| Input | Action |
|-------|--------|
| `→` / `Space` | Next slide |
| `←` | Previous slide |
| Previous / Next buttons | Navigate via mouse |

The progress bar at the bottom shows current position and a slide counter appears in the bottom right.

### Frontmatter

The slideshow uses Bamboo's frontmatter system. The key field is `template = "slideshow.html"` which selects the slideshow layout:

```markdown
+++
title = "My Presentation"
template = "slideshow.html"
+++
```

See the [Bamboo documentation](https://github.com/matthewjberger/bamboo) for full frontmatter options.

### Configuration

`site/bamboo.toml` controls the site-level configuration:

```toml
title = "Slider"
base_url = ""
description = "A slideshow built with Bamboo"
language = "en"
```

See the [Bamboo documentation](https://github.com/matthewjberger/bamboo) for all configuration options.

## License

MIT OR Apache-2.0
