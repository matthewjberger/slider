+++
title = "Slider"
template = "slideshow.html"
+++

<section class="slide">
<h1>Slider</h1>
<p class="subtitle">Desktop slideshows powered by Bamboo and Nightshade</p>
</section>

<section class="slide">
<h2>What is Slider?</h2>
<ul>
<li>Write slides in Markdown with HTML sections</li>
<li>Compile-time site generation via Bamboo</li>
<li>Native desktop window via Nightshade WebView</li>
<li>Single self-contained binary</li>
</ul>
</section>

<section class="slide">
<h2>How It Works</h2>
<ul>
<li>Edit slides in <code>site/content/_index.md</code></li>
<li>Each <code>&lt;section class="slide"&gt;</code> is one slide</li>
<li>Bamboo generates HTML at compile time</li>
<li>The result is embedded directly into the binary</li>
</ul>
</section>

<section class="slide">
<h2>Slide Anatomy</h2>
<pre><code>&lt;section class="slide"&gt;
&lt;h2&gt;Your Title&lt;/h2&gt;
&lt;ul&gt;
&lt;li&gt;Bullet points&lt;/li&gt;
&lt;li&gt;Code blocks&lt;/li&gt;
&lt;li&gt;Any HTML you want&lt;/li&gt;
&lt;/ul&gt;
&lt;/section&gt;</code></pre>
</section>

<section class="slide">
<h2>Navigation</h2>
<ul>
<li>Arrow keys: <code>←</code> <code>→</code> to navigate</li>
<li>Spacebar: advance to next slide</li>
<li>Click the Previous / Next buttons</li>
<li>Progress bar at the bottom tracks position</li>
</ul>
</section>

<section class="slide">
<h2>Built With</h2>
<ul>
<li><strong>Bamboo</strong> &mdash; static site generator with slideshow template</li>
<li><strong>Nightshade</strong> &mdash; desktop engine with embedded WebView2</li>
<li><strong>tiny_http</strong> &mdash; lightweight HTTP server for serving embedded files</li>
<li><strong>include_dir</strong> &mdash; embeds generated site into the binary</li>
</ul>
</section>

<section class="slide">
<h2>Getting Started</h2>
<pre><code>1. Edit site/content/_index.md
2. Add &lt;section class="slide"&gt; blocks
3. cargo run
4. Present!</code></pre>
</section>

<section class="slide">
<h1>Happy Presenting!</h1>
<p class="subtitle">github.com/matthewjberger/slider</p>
</section>
