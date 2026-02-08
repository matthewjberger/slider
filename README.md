# Slider

A desktop slideshow application that uses [Bamboo](https://github.com/matthewjberger/bamboo) to generate presentations from markdown and renders them in a native window via [Nightshade](https://github.com/matthewjberger/nightshade)'s embedded WebView2.

## Features

- Write slides in markdown separated by `---`
- Presenter notes with `:::notes` blocks
- Fullscreen, overview grid, auto-advance timer
- Three color schemes: dark, light, high-contrast
- Configurable transitions: fade, slide, none
- Touch/swipe navigation
- Dev mode with live reload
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

## Dev Mode

Live reload while editing slides:

```bash
just dev

# Or manually:
cargo run --features dev
```

Edit `site/content/_index.md`, save, and the presentation reloads automatically.

## Commands

| Command | Description |
|---------|-------------|
| `just run` | Build and run the app |
| `just dev` | Run with live reload |
| `just check` | Run cargo check |
| `just lint` | Run clippy |
| `just format` | Format code |
| `just new <name>` | Create a new slide deck |

## Creating Slides

Edit `site/content/_index.md`. Slides are separated by `---` on its own line:

```markdown
+++
title = "My Presentation"
template = "slideshow.html"
+++

# Title Slide

A subtitle for your presentation

---

## Second Slide

- Bullet points
- Written in **markdown**
- No HTML required

---

## Code Example

` `` rust
fn main() {
    println!("Hello, world!");
}
` ``
```

### Presenter Notes

Add notes visible only to the presenter using `:::notes` blocks:

```markdown
## My Slide

Content the audience sees

:::notes
These notes are only visible when you
press **N** to open the notes panel.
:::
```

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `←` `→` `Space` | Navigate slides |
| `F` | Toggle fullscreen |
| `G` | Overview grid |
| `N` | Presenter notes |
| `T` | Auto-advance timer |
| `C` | Cycle color scheme (dark / light / high-contrast) |
| `Esc` | Exit overview |

Touch/swipe left and right is also supported.

### Slide Elements

Slides support all standard markdown:

| Element | Rendered As |
|---------|-------------|
| `# Heading` | Title with gradient text |
| `## Heading` | Section heading in accent color |
| `- item` | Bullet list with arrow markers |
| `1. item` | Numbered list |
| `` `code` `` | Inline code |
| Code fences | Syntax-highlighted code blocks |
| `**bold**` | Bold in accent color |
| Tables | Styled tables |
| `> quote` | Blockquote with accent border |
| Images | Responsive images |

## Configuration

`site/bamboo.toml` controls theming and behavior:

```toml
title = "Slider"
base_url = ""
description = "A slideshow built with Bamboo"
language = "en"

[extra]
accent_color = "#3b82f6"
scheme = "dark"
font_family = "system-ui, -apple-system, 'Segoe UI', sans-serif"
transition = "fade"
auto_advance_interval = 5
```

| Option | Values | Default |
|--------|--------|---------|
| `accent_color` | Any CSS color | `#3b82f6` |
| `scheme` | `dark`, `light`, `high-contrast` | `dark` |
| `transition` | `fade`, `slide`, `none` | `fade` |
| `font_family` | Any CSS font stack | `system-ui` |
| `auto_advance_interval` | Seconds between slides | `5` |

## Multiple Decks

Create additional slide decks under `site/content/`:

```bash
just new my-talk
```

This creates `site/content/my-talk/_index.md` with a starter template.

## Project Structure

```
src/
├── main.rs              # App entry point, webview setup, static file server
└── dev.rs               # Dev mode: filesystem serving, file watching, live reload

shared/
└── preprocessor.rs      # Slide preprocessing (--- splitting, :::notes extraction)

site/
├── bamboo.toml          # Site configuration and theme settings
├── content/
│   └── _index.md        # Slideshow content (slides separated by ---)
└── templates/
    └── slideshow.html   # Slideshow template with CSS/JS

build.rs                 # Preprocesses slides and builds site at compile time

.github/workflows/
├── ci.yml               # Check, fmt, clippy
└── pages.yml            # Build and deploy to GitHub Pages
```

## How It Works

1. The **preprocessor** splits markdown at `---` separators, extracts `:::notes` blocks, renders each slide's markdown to HTML, and wraps them in `<section class="slide">` elements
2. **Bamboo** builds the static site using the custom slideshow template with all CSS and JS embedded
3. At compile time, `build.rs` runs the preprocessor and bamboo, then the generated site is embedded into the binary via `include_dir!`
4. At runtime, a lightweight HTTP server serves the embedded files on a random local port, and Nightshade opens a WebView2 window pointing at it

In **dev mode** (`--features dev`), the site is built from the filesystem instead of being embedded, and a file watcher triggers automatic rebuilds with browser reload on changes.

## GitHub Pages

The `pages.yml` workflow automatically builds and deploys the presentation to GitHub Pages on push to `main`. Enable GitHub Pages in your repository settings with source set to "GitHub Actions".

## License

MIT OR Apache-2.0
