# Dialtone: network quality in the menu bar and tray

Working name Dialtone (alternates below). Sibling of RedLine and Wattsup; same house rules.

## Problem

On weak links (Starlink in flight, double hop VPN) web submits and VPN logins time out with
misleading errors. Measured 2026-12-01: 0.79 Mbps down, 22 RPM, 10% loss; GlobalProtect
pre-login hit its 5 s limit. A glance at the menu bar should say "don't submit now".

## Names

| Name | Tagline | Collision check (2026-12-01) |
| --- | --- | --- |
| **Dialtone** (pick) | Know before you hit send. | 15 star max repo, no cask |
| Throughline | Is anything getting through? | 80 star max repo, no cask |
| Backhaul | Your link, honestly. | 896 star repo, no cask |
| Headwind | When the network is against you. | 1.4k star repo |
| Headroom | rejected | 81k star repo and a cask |

Dialtone fits the family: telecom nostalgia, a "line" pun beside RedLine, and the dial tone is the
original "the line works" signal. Run a trademark search before the site goes live.

## Language: Rust core, Tauri 2 shell

One codebase for macOS, Windows, Linux. RedLine's Swift spec plus C# port doubled every change;
avoid that here.

```
crates/
  dialtone-core     probes, scoring, scheduler policy, RPM test. No UI, no OS calls; injectable clock.
  dialtone-platform power state, network change and sleep/wake events per OS.
  dialtone-app      Tauri 2 tray app. Popover webview created on open, destroyed on close.
  dialtone-cli      `dialtonectl status | test | log`.
site/               GitHub Pages marketing site, same CSS tokens as the app.
brand/              BRAND.md, tokens, glyphs (from the brand prompt).
```

Why Tauri: Rust process idles at a few MB; the system webview (WKWebView, WebView2, WebKitGTK)
exists only while the popover is open; brand CSS is shared verbatim by app and site.
Tradeoff: popover uses 30 to 60 MB while open. Acceptable; it is closed almost always.

## networkQuality is not portable, and we do not need it

Apple's `networkQuality` implements the open IETF draft "Responsiveness under Working Conditions"
(RPM). Implement that method in `dialtone-core` so all three platforms report the same number.
On macOS, `networkQuality -c` stays available as a cross check in tests, never as a runtime dependency.
Server: configurable; default to a public endpoint, verified before choosing.

## Measurement budget

Always on, unprivileged, identical on every OS:

- **Loss, RTT, jitter:** 5 UDP DNS queries to two anycast resolvers (about 100 B each). Works
  without root on all three OSes, unlike ICMP.
- **Connect:** one TCP handshake to 1.1.1.1:443, closed at once (built). A timed HTTPS HEAD
  (DNS, connect, TLS, first byte) is the planned upgrade once a TLS crate can be pulled; it is
  closer to what a submit waits on, at about 5 KB a round.
- **Free signals (planned, tray app):** interface type, VPN up, metered or Low Data Mode, Wi-Fi
  RSSI, interface byte counters for real throughput. Event driven, no polling.

Cadence: 60 s on AC; 5 min on battery or Low Power Mode; 30 s while offline; 15 s (30 s on battery)
for the first 5 min of Poor. About 1 KB a round, so under 1.5 MB a day on AC. Pausing while
asleep or locked arrives with the tray app's OS events.

The full RPM test (several MB) runs only from "Run full test". Never scheduled. Not built yet.

## Verdict

Built in `dialtone-core::verdict`; the README carries the live thresholds. Last four rounds within
15 minutes; Poor needs two rounds to show and two to clear.

| State | Rule (any one) |
| --- | --- |
| Poor | loss > 5%, connect > 1.5 s or failed, round trip > 1 s |
| Strained | loss > 2%, connect > 600 ms, round trip > 400 ms, or jitter > 100 ms |
| Clear | otherwise |
| Offline | nothing answered in the latest round |
| Measuring | no reading yet |

Red needs 2 consecutive rounds before it shows or notifies (hysteresis); recovery needs 2 green.

## v1 scope

Tray glyph by state; popover with current reading, why it is that colour, last hour sparkline;
Run full test; notify on red and on recovery; launch at login; local log; `/health` equivalent
is `dialtonectl status`. No account, no analytics, nothing leaves the machine except the probes
and a daily release check (switchable off), as Wattsup does.

## Distribution

macOS: notarized DMG plus cask, reusing the `redline` notary profile. Windows: per user MSI from
the Tauri bundler, unsigned at first (SmartScreen note, as RedLine). Linux: AppImage and .deb.
Site: `site/` to goriparthi.github.io/dialtone on push to main, as Wattsup.

## Open questions

1. Name final.
2. Default probe endpoints (prefer ones that publish an acceptable use policy).
3. Repo public from day one, like RedLine and Wattsup?
