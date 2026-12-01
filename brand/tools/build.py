#!/usr/bin/env python3
"""Builds every Dialtone brand asset from geometry: mark, icon, glyphs, wordmark, tokens, board.
Standard library only. Run brand/tools/build.sh, which also rasterizes the PNGs."""

import json
import math
import os
import sys

OUT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), ".."))

# Palette. Paper is the light theme, Scope the dark one. Status colours are foreground tokens.
PAPER = {
    "canvas": "#F2F0EA", "surface": "#FAF9F5", "raised": "#E8E5DC", "border": "#D3CFC4",
    "text": "#1C1B18", "muted": "#5A564D", "control": "#1C1B18", "on-control": "#FAF9F5",
    "phosphor": "#1F6B47",
    "clear": "#1D6A3F", "strained": "#8A5200", "poor": "#B3261E", "offline": "#5A564D",
    "measuring": "#5A564D",
}
SCOPE = {
    "canvas": "#11120F", "surface": "#191A16", "raised": "#23241F", "border": "#34352E",
    "text": "#ECE9E0", "muted": "#A39F94", "control": "#ECE9E0", "on-control": "#11120F",
    "phosphor": "#7CE3A1",
    "clear": "#7CD9A0", "strained": "#EDB35C", "poor": "#FF8B7E", "offline": "#A39F94",
    "measuring": "#A39F94",
}
ICON = {"bezel": "#2A2A24", "bezel-edge": "#3A3A32", "screen": "#0C100D", "graticule": "#22332A",
        "trace": "#7CE3A1"}
FOREGROUNDS = ["text", "muted", "phosphor", "clear", "strained", "poor", "offline", "measuring"]
STATES = [
    ("clear", "Clear", "Good enough for anything."),
    ("strained", "Strained", "Works, but slow or unsteady."),
    ("poor", "Poor", "Submits and sign-ins will likely fail."),
    ("offline", "Offline", "Nothing is answering. No tone."),
    ("measuring", "Measuring", "No reading yet, or the last one is old."),
]
SANS = "-apple-system, system-ui, 'Segoe UI Variable', 'Segoe UI', Cantarell, 'Noto Sans', sans-serif"
MONO = "ui-monospace, 'SF Mono', Menlo, Consolas, 'Liberation Mono', monospace"


def luminance(hex_):
    c = [int(hex_[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    c = [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def contrast(a, b):
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


# The tone: 350 Hz + 440 Hz sums to a 395 Hz carrier inside a 45 Hz envelope, beating 90 times a
# second. One beat is one envelope lobe holding 395 / 90 = 4.39 carrier cycles.
BEAT_CYCLES = 395 / 90


def tone(x0, width, cy, amp, cycles=BEAT_CYCLES, n=360):
    pts = []
    for i in range(n + 1):
        u = i / n
        v = math.sin(math.pi * u) * math.sin(2 * math.pi * cycles * (u - 0.5))
        pts.append((x0 + u * width, cy - v * amp))
    return pts


GLYPH_STROKE = 1.8
GLYPH_N = 240


def glyph_wave():
    # Tray reduction: 1.5 cycles, shallow, so every cut lands on a zero crossing and each
    # fragment stays a readable arc at 16 px.
    return [(2 + 12 * i / GLYPH_N, 8 - 2.6 * math.cos(3 * math.pi * (i / GLYPH_N - 0.5)))
            for i in range(GLYPH_N + 1)]


def cumulative(pts):
    out = [0.0]
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        out.append(out[-1] + math.hypot(bx - ax, by - ay))
    return out


def cut(pts, ranges):
    """Sub-polylines covering the given fractions of the path length."""
    lens = cumulative(pts)
    total = lens[-1]
    pieces = []
    for a, b in ranges:
        lo, hi = a * total, b * total
        piece = [interp(pts, lens, lo)]
        piece += [p for p, l in zip(pts, lens) if lo < l < hi]
        piece.append(interp(pts, lens, hi))
        pieces.append(piece)
    return pieces


def interp(pts, lens, at):
    for i in range(1, len(lens)):
        if lens[i] >= at:
            t = (at - lens[i - 1]) / ((lens[i] - lens[i - 1]) or 1)
            (ax, ay), (bx, by) = pts[i - 1], pts[i]
            return (ax + (bx - ax) * t, ay + (by - ay) * t)
    return pts[-1]


def d(polylines, prec=2):
    f = f"{{:.{prec}f}}"
    out = []
    for pl in polylines:
        out.append("M" + " L".join(f"{f.format(x)} {f.format(y)}" for x, y in pl))
    return "".join(out)


def dots(pts, fractions):
    lens = cumulative(pts)
    return "".join(f"M{x:.2f} {y:.2f}h0.01" for x, y in (interp(pts, lens, f * lens[-1]) for f in fractions))


def glyph_path(state):
    w = glyph_wave()
    lens = cumulative(w)
    at = lambda x_frac: lens[round(x_frac * GLYPH_N)] / lens[-1]  # x position to length fraction
    z1, z2 = at(1 / 3), at(2 / 3)
    if state == "clear":
        return d([w])
    if state == "strained":  # one break
        return d(cut(w, [(0, z1 - 0.075), (z1 + 0.075, 1)]))
    if state == "poor":  # broken at every crossing
        return d(cut(w, [(0, z1 - 0.09), (z1 + 0.09, z2 - 0.09), (z2 + 0.09, 1)]))
    if state == "measuring":  # the tone in dots: ends and the three extremes
        return dots(w, [0, at(1 / 6), at(1 / 2), at(5 / 6), 1])
    return "M3 8H13"  # offline: no tone


def stroke(path, color, width, extra=""):
    return (f'<path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" '
            f'stroke-linecap="round" stroke-linejoin="round"{extra}/>')


def svg(w, h, body, title=None, size=True):
    dims = f' width="{w}" height="{h}"' if size else ""
    t = f"<title>{title}</title>" if title else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"{dims}>{t}{body}</svg>\n'


# Wordmark: monoline capitals and lowercase on a 10 unit cap height, after engraving lettering
# (Gorton) used on telephone and instrument panels. Centerlines; the stroke supplies the weight.
LETTERS = {
    "D": ("M0 0V10H3.1C6.6 10 8.2 7.8 8.2 5C8.2 2.2 6.6 0 3.1 0Z", 8.2),
    "i": ("M0 3.1V10M0 0.45h0.01", 0),
    "a": ("M6.8 3.1V10M6.8 6.55A3.4 3.45 0 1 0 6.8 6.56", 6.8),
    "l": ("M0 0V10", 0),
    "t": ("M1.3 0.7V8.3Q1.3 10 3.0 10H3.5M0 3.1H3.3", 3.5),
    "o": ("M0 6.55A3.45 3.45 0 1 0 6.9 6.55A3.45 3.45 0 1 0 0 6.55Z", 6.9),
    "n": ("M0 3.1V10M0 6.4A3.15 3.15 0 0 1 6.3 6.4V10", 6.3),
    "e": ("M0 6.55H6.9A3.45 3.45 0 1 0 5.9 9.0", 6.9),
}
WM_STROKE = 1.35
WM_SPACING = {"Di": 2.5, "ia": 2.3, "al": 2.4, "lt": 2.0, "to": 2.0, "on": 2.3, "ne": 2.2}


def wordmark(x, y, scale, color):
    """Returns (svg group, width in user units)."""
    parts, cx, word = [], 0.0, "Dialtone"
    for i, ch in enumerate(word):
        path, w = LETTERS[ch]
        parts.append(f'<path transform="translate({cx:.2f} 0)" d="{path}"/>')
        cx += w + (WM_SPACING[word[i:i + 2]] if i + 1 < len(word) else 0)
    g = (f'<g transform="translate({x} {y}) scale({scale})" fill="none" stroke="{color}" '
         f'stroke-width="{WM_STROKE}" stroke-linecap="round" stroke-linejoin="round" '
         f'aria-label="Dialtone">{"".join(parts)}</g>')
    return g, cx * scale


def lockup(trace, text, stacked=False):
    if stacked:
        wm, ww = wordmark(0, 0, 1, text)
        pad = 3
        width = ww + 2 * pad
        t = tone(width / 2 - 9, 18, 5, 4.2)
        body = stroke(d([t]), trace, 1.35) + f'<g transform="translate({pad} 14.5)">{wm}</g>'
        return svg(round(width, 2), 28, body, "Dialtone", size=False)
    wm, ww = wordmark(25, 3, 1, text)
    t = tone(1.5, 18.5, 8, 4.6)
    return svg(round(25 + ww + 1.5, 2), 16, stroke(d([t]), trace, 1.35) + wm, "Dialtone", size=False)


def mark(color, bg=None):
    t = tone(3, 26, 16, 7.5)
    back = f'<rect width="32" height="32" rx="7" fill="{bg}"/>' if bg else ""
    return svg(32, 32, back + stroke(d([t]), color, 2.2), "Dialtone")


def app_icon():
    return svg(1024, 1024, app_icon_body(), "Dialtone app icon", size=False)


def app_icon_body():
    # Flat instrument: a bezel, a scope screen with a faint graticule, one beat of the tone.
    sx, sy, sw, sh = 176, 254, 672, 516
    ticks = []
    for i in range(1, 10):
        x = sx + sw * i / 10
        ticks.append(f"M{x:.1f} {sy + sh / 2 - 9}V{sy + sh / 2 + 9}")
    for i in range(1, 8):
        y = sy + sh * i / 8
        ticks.append(f"M{sx + sw / 2 - 9} {y:.1f}H{sx + sw / 2 + 9}")
    graticule = (
        f'<path d="M{sx + 24} {sy + sh / 2}H{sx + sw - 24}M{sx + sw / 2} {sy + 24}V{sy + sh - 24}" '
        f'stroke="{ICON["graticule"]}" stroke-width="4"/>'
        f'<path d="{"".join(ticks)}" stroke="{ICON["graticule"]}" stroke-width="4"/>'
    )
    trace = stroke(d([tone(sx + 40, sw - 80, sy + sh / 2, 168)], 1), ICON["trace"], 26)
    body = (
        f'<rect x="100" y="100" width="824" height="824" rx="186" fill="{ICON["bezel"]}"/>'
        f'<rect x="102" y="102" width="820" height="820" rx="184" fill="none" '
        f'stroke="{ICON["bezel-edge"]}" stroke-width="4"/>'
        f'<rect x="{sx}" y="{sy}" width="{sw}" height="{sh}" rx="40" fill="{ICON["screen"]}"/>'
        f"{graticule}{trace}"
        # Two set screws: the only nod to hardware, and they anchor the screen optically.
        f'<circle cx="512" cy="182" r="14" fill="{ICON["bezel-edge"]}"/>'
        f'<circle cx="512" cy="842" r="14" fill="{ICON["bezel-edge"]}"/>'
    )
    return body


def glyph(state, color, title):
    return svg(16, 16, stroke(glyph_path(state), color, GLYPH_STROKE), f"Dialtone: {title}")


def tokens_css():
    lines = [
        "/* Dialtone design tokens. Generated by brand/tools/build.py; edit the generator, not this. */",
        ":root {",
        "  color-scheme: light;",
        f"  --dt-font-sans: {SANS};",
        f"  --dt-font-mono: {MONO};",
        "  --dt-numeric: tabular-nums;",
        "  --dt-space-1: 4px;", "  --dt-space-2: 8px;", "  --dt-space-3: 12px;",
        "  --dt-space-4: 16px;", "  --dt-space-5: 24px;", "  --dt-space-6: 40px;",
        "  --dt-radius-small: 3px;", "  --dt-radius-medium: 6px;", "  --dt-radius-large: 10px;",
        "  --dt-hairline: 1px;",
    ]
    block = lambda pal, ind: [f"{ind}--dt-color-{k}: {v};" for k, v in pal.items()]
    lines += block(PAPER, "  ") + ["}"]
    lines += ["@media (prefers-color-scheme: dark) {", "  :root:not([data-theme]) {", "    color-scheme: dark;"]
    lines += block(SCOPE, "    ") + ["  }", "}"]
    lines += [':root[data-theme="dark"] {', "  color-scheme: dark;"] + block(SCOPE, "  ") + ["}"]
    lines += [':root[data-theme="light"] {', "  color-scheme: light;"] + block(PAPER, "  ") + ["}"]
    return "\n".join(lines) + "\n"


def tokens_json():
    def theme(pal):
        return {
            "color": pal,
            "contrast": {
                k: {"canvas": round(contrast(pal[k], pal["canvas"]), 2),
                    "surface": round(contrast(pal[k], pal["surface"]), 2)}
                for k in FOREGROUNDS
            },
        }
    return json.dumps({
        "name": "Dialtone",
        "font": {"sans": SANS, "mono": MONO, "numeric": "tabular-nums"},
        "icon": ICON,
        "themes": {"paper": theme(PAPER), "scope": theme(SCOPE)},
        "tone": {"hz": [350, 440], "carrier_hz": 395, "beat_hz": 90, "cycles_per_beat": round(BEAT_CYCLES, 3)},
    }, indent=2) + "\n"


def text(x, y, s, size, color, weight=400, family=SANS, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" font-weight="{weight}" '
            f'fill="{color}" text-anchor="{anchor}">{s}</text>')


def board():
    W, H, P = 1440, 1180, PAPER
    b = [f'<rect width="{W}" height="{H}" fill="{P["canvas"]}"/>']
    # Identity
    wm, _ = wordmark(64, 72, 6.2, P["text"])
    b.append(stroke(d([tone(64, 100, 102, 26)]), P["phosphor"], 7.5))
    b.append(wm.replace('translate(64 72)', 'translate(196 72)'))
    b.append(text(64, 196, "Know before you hit send.", 34, P["text"], 600))
    b.append(text(64, 232, "Network quality at a glance, for macOS, Windows and Linux.", 19, P["muted"]))
    b.append(f'<g transform="translate(1150 20) scale({252 / 1024})">{app_icon_body()}</g>')
    # The tone
    y0 = 300
    b.append(f'<path d="M64 {y0}H{W - 64}" stroke="{P["border"]}" stroke-width="1"/>')
    b.append(text(64, y0 + 36, "The mark", 15, P["muted"], 600))
    b.append(text(64, y0 + 62, "A real dial tone: 350 Hz and 440 Hz played together. Their sum beats 90 times", 17, P["text"]))
    b.append(text(64, y0 + 86, "a second, and the mark is one beat: 4.39 cycles of a 395 Hz carrier.", 17, P["text"]))
    axis = y0 + 170
    ticks = "".join(f"M{64 + i * 131.2:.1f} {axis - 6}V{axis + 6}" for i in range(11))
    b.append(f'<path d="M64 {axis}H{W - 64}{ticks}" stroke="{P["border"]}" stroke-width="1.5"/>')
    b.append(stroke(d([tone(64, (W - 128) / 2, axis, 52)]), P["phosphor"], 3))
    b.append(stroke(d([tone(64 + (W - 128) / 2, (W - 128) / 2, axis, 52)]), P["phosphor"], 3))
    b.append(text(64, axis + 86, "0 ms", 13, P["muted"], family=MONO))
    b.append(text(64 + (W - 128) / 2, axis + 86, "11.1 ms", 13, P["muted"], family=MONO, anchor="middle"))
    b.append(text(W - 64, axis + 86, "22.2 ms", 13, P["muted"], family=MONO, anchor="end"))
    # States
    y1 = 600
    b.append(f'<path d="M64 {y1}H{W - 64}" stroke="{P["border"]}" stroke-width="1"/>')
    b.append(text(64, y1 + 36, "Tray states. Shape carries the state; colour only repeats it.", 15, P["muted"], 600))
    col = (W - 128) / 5
    for i, (key, label, line) in enumerate(STATES):
        x = 64 + i * col
        b.append(f'<rect x="{x}" y="{y1 + 60}" width="64" height="64" rx="6" fill="{P["surface"]}" stroke="{P["border"]}"/>')
        b.append(f'<g transform="translate({x + 8} {y1 + 68}) scale(3)">{stroke(glyph_path(key), P[key], GLYPH_STROKE)}</g>')
        b.append(f'<rect x="{x + 76}" y="{y1 + 60}" width="64" height="64" rx="6" fill="{SCOPE["canvas"]}"/>')
        b.append(f'<g transform="translate({x + 84} {y1 + 68}) scale(3)">{stroke(glyph_path(key), SCOPE[key], GLYPH_STROKE)}</g>')
        b.append(f'<g transform="translate({x + 152} {y1 + 84})">{stroke(glyph_path(key), P["text"], GLYPH_STROKE)}</g>')
        b.append(text(x, y1 + 156, label, 19, P["text"], 600))
        b.append(text(x, y1 + 180, line, 14, P["muted"]))
    # Palette
    y2 = 830
    b.append(f'<path d="M64 {y2}H{W - 64}" stroke="{P["border"]}" stroke-width="1"/>')
    b.append(text(64, y2 + 36, "Colour. Paper and Scope; about 80% neutral, colour only where it means something.", 15, P["muted"], 600))
    sw = 74
    for row, (name, pal) in enumerate((("Paper", PAPER), ("Scope", SCOPE))):
        yy = y2 + 60 + row * 112
        b.append(text(64, yy + 22, name, 15, P["text"], 600))
        for j, k in enumerate(["canvas", "surface", "text", "muted", "phosphor", "clear", "strained", "poor"]):
            x = 150 + j * (sw + 12)
            b.append(f'<rect x="{x}" y="{yy}" width="{sw}" height="44" rx="3" fill="{pal[k]}" stroke="{P["border"]}"/>')
            b.append(text(x, yy + 62, k, 12, P["muted"]))
            b.append(text(x, yy + 78, pal[k], 12, P["text"], family=MONO))
    # Popover
    px, py, pw = 900, y2 + 52, 476
    b.append(f'<rect x="{px}" y="{py}" width="{pw}" height="272" rx="10" fill="{P["surface"]}" stroke="{P["border"]}"/>')
    b.append(f'<g transform="translate({px + 22} {py + 20}) scale(1.25)">{stroke(glyph_path("poor"), P["poor"], GLYPH_STROKE)}</g>')
    b.append(text(px + 52, py + 37, "Poor", 15, P["poor"], 600))
    b.append(text(px + pw - 22, py + 37, "checked 12:41", 13, P["muted"], family=MONO, anchor="end"))
    b.append(text(px + 22, py + 84, "Wait before sending.", 26, P["text"], 600))
    b.append(text(px + 22, py + 112, "10% of probes lost. Requests may time out.", 15, P["muted"]))
    b.append(f'<path d="M{px + 22} {py + 134}H{px + pw - 22}" stroke="{P["border"]}"/>')
    for j, (v, k) in enumerate((("10%", "loss"), ("281 ms", "latency"), ("131 ms", "jitter"), ("320 ms", "connect"))):
        x = px + 22 + j * 110
        b.append(text(x, py + 168, v, 19, P["text"], family=MONO))
        b.append(text(x, py + 188, k, 12, P["muted"]))
    b.append(f'<rect x="{px + 22}" y="{py + 212}" width="132" height="38" rx="6" fill="{P["control"]}"/>')
    b.append(text(px + 88, py + 236, "Run full test", 14, P["on-control"], 600, anchor="middle"))
    b.append(text(px + pw - 22, py + 236, "runs only when you ask", 12, P["muted"], anchor="end"))
    return svg(W, H, "".join(b), "Dialtone brand board")


def write(rel, content):
    path = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(content)


def main():
    write("icons/dialtone-app-icon.svg", app_icon())
    write("logos/dialtone-mark-light.svg", mark(PAPER["phosphor"]))
    write("logos/dialtone-mark-dark.svg", mark(SCOPE["phosphor"]))
    write("logos/dialtone-mark-mono.svg", mark(PAPER["text"]))
    write("logos/dialtone-mark-white.svg", mark("#FFFFFF"))
    for variant, trace, ink in (("light", PAPER["phosphor"], PAPER["text"]), ("dark", SCOPE["phosphor"], SCOPE["text"]),
                                ("mono", PAPER["text"], PAPER["text"]), ("white", "#FFFFFF", "#FFFFFF")):
        write(f"logos/dialtone-lockup-{variant}.svg", lockup(trace, ink))
        write(f"logos/dialtone-lockup-stacked-{variant}.svg", lockup(trace, ink, stacked=True))
    for key, label, _ in STATES:
        write(f"glyphs/template/dialtone-{key}.svg", glyph(key, "#000000", label))
        write(f"glyphs/light/dialtone-{key}.svg", glyph(key, PAPER[key], label))
        write(f"glyphs/dark/dialtone-{key}.svg", glyph(key, SCOPE[key], label))
    write("tokens/tokens.css", tokens_css())
    write("tokens/tokens.json", tokens_json())
    write("preview/dialtone-brand-board.svg", board())
    failures = [
        f"{name}.{k} on {bg}: {contrast(pal[k], pal[bg]):.2f}"
        for name, pal in (("paper", PAPER), ("scope", SCOPE)) for k in FOREGROUNDS for bg in ("canvas", "surface")
        if contrast(pal[k], pal[bg]) < 4.5
    ]
    if failures:
        sys.exit("contrast below 4.5:1: " + "; ".join(failures))
    print(f"wrote SVGs and tokens to {OUT}; all foregrounds clear 4.5:1")


if __name__ == "__main__":
    main()
