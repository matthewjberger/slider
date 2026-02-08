+++
title = "Slider"
template = "slideshow.html"
+++

# Slider

A desktop slideshow app powered by Bamboo and Nightshade

---

## What is Slider?

- Write slides in **markdown** separated by `---`
- Compile-time site generation via Bamboo
- Native desktop window via Nightshade WebView2
- Single self-contained binary
- Presenter notes, theming, fullscreen, and more

---

## Writing Slides

Separate slides with `---` on its own line:

```markdown
# Title Slide

Subtitle text goes here

---

## Second Slide

- Bullet points
- Written in markdown
- No HTML required
```

---

## Presenter Notes

Add notes with `:::notes` blocks:

```markdown
## My Slide

Content the audience sees

:::notes
These notes are only visible when
you press **N** to open the notes panel.
:::
```

:::notes
This is an example of presenter notes. Press **N** to toggle this panel.
:::

---

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `←` `→` `Space` | Navigate slides |
| `F` | Toggle fullscreen |
| `G` | Overview grid |
| `N` | Presenter notes |
| `T` | Auto-advance timer |
| `C` | Cycle color scheme |

---

## Theming

Configure in `bamboo.toml`:

```toml
[extra]
accent_color = "#3b82f6"
scheme = "dark"
transition = "fade"
auto_advance_interval = 5
```

Three color schemes: **dark**, **light**, **high-contrast**

Transitions: **fade**, **slide**, **none**

---

## Dev Mode

Live reload while editing slides:

```
just dev
```

Edit your markdown, save, and the presentation reloads automatically.

---

## Getting Started

1. Edit `site/content/_index.md`
2. Write slides separated by `---`
3. `just run` to build and present
4. `just dev` for live reload

---

# Happy Presenting!

github.com/matthewjberger/slider
