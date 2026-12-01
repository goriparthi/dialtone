# Brand prompt for Dialtone

Paste everything below the line into ChatGPT (image generation on). Ask for one deliverable
at a time if it truncates; the numbered list is the order to request them in.

---

You are the brand designer for **Dialtone**, a small desktop utility. Build a complete, production
ready brand kit. Precision and restraint matter more than novelty. Explain each decision in one
line; do not pad.

## The product

Dialtone sits in the macOS menu bar, the Windows notification area and the Linux tray, and answers
one question at a glance: **is my connection good enough to do real work right now?** It tells you
before a form submit, a VPN login or a video call fails on a weak link (hotel Wi-Fi, in-flight
Starlink, a phone hotspot, a congested office). It measures quietly in the background with tiny
probes, costs almost nothing in data or battery, and never phones home.

- **Name:** Dialtone (one word, capital D only)
- **Tagline:** Know before you hit send.
- **Descriptor:** Network quality at a glance, for macOS, Windows and Linux.
- **Audience:** engineers, IT people, consultants and frequent travellers. Technical, skeptical of
  hype, allergic to gimmicks.
- **Siblings:** made by the same person as RedLine (an AI usage monitor; carbon, chalk and a single
  red limit line) and Wattsup (MacBook power telemetry; iris and citron trace). Dialtone should sit
  beside them as a family member with its own colour, not copy either.

## Brand idea

A dial tone is the original "the line is live" signal: steady and continuous when all is well,
broken when it is not. The mark is **a line**. Its continuity is the status. A clear connection
is an unbroken tone; a strained one has gaps; a poor one is fragmented; offline is no line at all.
Build the whole identity from that one idea.

## States (the heart of the system)

Five states, each must be identifiable **by shape alone**, in grayscale, at 16 px, by someone with
any colour vision deficiency. Colour is a second cue, never the only one.

| State | Meaning | Shape cue to explore |
| --- | --- | --- |
| Clear | good enough for anything | one continuous line |
| Strained | works, but slow or unsteady | line with one or two gaps |
| Poor | submits and logins will likely fail | short broken fragments |
| Offline | nothing answering | flat baseline with a stroke through it, or an empty frame |
| Measuring | no reading yet, or reading is stale | dotted line |

## Voice

Calm, plain, technical, candid. Short sentences. State the measurement, then what it means for
the user. UI words: **Clear, Strained, Poor, Offline, Measuring, Loss, Latency, Jitter, Connect.**
Example: "Poor. 10% of probes lost. Submits will likely time out."

Avoid: alarm language, speed or racing metaphors, "blazing", "supercharge", "AI powered",
exclamation marks, emoji, and em dashes or en dashes anywhere in copy (use a period, comma or
semicolon).

## Do not make it look like a vibe-coded tool

This is the most important constraint. Reject on sight:

- purple to blue gradients, neon glows, glassmorphism, frosted blur cards, aurora backgrounds
- sparkles, stars, magic wands, rockets, lightning bolts, brains, robots
- speedometers, gauges with needles, Wi-Fi fan icons, signal bars, globes, padlocks
- generic rounded-square app icon with a centered glyph on a gradient and nothing else
- Inter at default settings as the only typographic decision; stock "SaaS landing page" layouts
- 3D clay renders, isometric illustrations, mascots

Reach instead for the language of **instruments and telecom hardware**: a lab oscilloscope trace,
a Braun or Dieter Rams control panel, a Swiss railway clock, a 1970s Bell System handset label,
aviation cockpit annunciators, the type on a Leica lens barrel. Flat, exact, confident, a little
warm. It should feel engineered by someone who has opinions, not generated.

## Colour

Propose one brand colour that is distinct from RedLine red (#FF3B30) and Wattsup iris (#4835A5)
and citron (#D8F98B). Suggested territory: a signal green or phosphor teal from old CRT and
oscilloscope displays, set on warm neutrals; argue for your pick.

Deliver tokens for **light and dark** themes:

- Brand primary, brand secondary
- Clear, Strained, Poor, Offline, Measuring status colours
- Text primary, text secondary, canvas, elevated surface, hairline border
- Every foreground token must reach WCAG AA 4.5:1 against both surfaces in its theme; list the
  ratio next to each pair
- Status colours must remain distinct under protanopia, deuteranopia and tritanopia simulation;
  say how you checked
- Budget: a typical screen is about 80% neutral, at most 5% brand colour

## Typography

- UI: the system font on each OS (SF Pro, Segoe UI Variable, Cantarell or system sans). Do not
  bundle a UI font.
- Numbers: tabular figures always; a monospaced companion for readings.
- Wordmark and marketing: pick one characterful but disciplined typeface with an open licence
  (OFL) and a fallback stack. Justify it in one line. Not Inter, not Space Grotesk.
- Sentence case everywhere except the name.

## Deliverables, in this order

1. **Three icon directions** as a single board, each built from the line idea. Recommend one.
2. **App icon** for the chosen direction: 1024 px master, plus a proof board at 1024, 128, 32 and
   16 px side by side. Must read at 16 px. Give the exact construction (grid, stroke weight, corner
   radius, colours) so it can be rebuilt as SVG.
3. **Tray and menu bar glyphs** for all five states:
   - macOS: 18 x 18 pt template images, pure black on transparent (the OS tints them), 1x, 2x, 3x
   - Windows: 16, 20, 24 and 32 px, separate versions for light and dark taskbars, coloured by
     status
   - Linux: 22 and 24 px symbolic (single colour) versions
   Provide SVG path data for each, on a stated grid, with stroke widths in points.
4. **Wordmark** and lockups: horizontal and stacked, light and dark, one colour, with clear space
   and minimum size rules.
5. **Colour system** board and a `tokens.json` (light and dark) plus a `tokens.css` that defines
   every token as a CSS custom property on `:root`, overridden under
   `@media (prefers-color-scheme: dark)` and under `[data-theme="dark"]`.
6. **Typography** board with the scale for the popover UI and for the marketing site.
7. **Marketing site direction** for a single page GitHub Pages site: hero, three feature rows,
   a "what it costs your network" section (tiny probes, about 1 KB a minute), platforms, download.
   Give the layout at desktop and 375 px phone width, and the CSS for the hero and one feature row
   using only the tokens. No stock photography; the product and the line motif carry it.
8. **Social card** 1280 x 640 and **README banner** 1600 x 400.
9. **BRAND.md**: brand idea, messaging, voice rules with five do and five don't examples, the token
   table with contrast ratios, glyph specs, icon construction, usage rules (what never to do to the
   mark).

For every image, also give the exact SVG or the precise geometry so a developer can rebuild it
without the raster.
