# Dialtone

Personal project, sibling of `../redline` and `../wattsup`. Read `README.md` for layout and commands
and `docs/DESIGN.md` for the why.

## Conventions

- **No Jira ticket and no ticket-prefixed branch.** Plain short commit subjects, e.g.
  `Probe: skip late DNS replies instead of counting them`.
- No em or en dashes anywhere; `make ci` fails on them.
- Code comments and file headers: two lines maximum.
- **One codebase for every OS.** Logic lives in Rust crates shared by macOS, Windows and Linux.
  Per OS code goes only in `dialtone-platform` behind `cfg(target_os)`, with its parsing pure and
  tested on every OS. Never fork behaviour per platform in the core.
- `dialtone-core` stays pure: no network, no clock, no OS calls. Time and readings are passed in.
- **Light on the network.** Background probes stay around 1 KB a round. Anything heavier (a
  throughput test) runs only on an explicit user action, never on a schedule.
- Never guess a number the user reads as fact. Thresholds live in `Thresholds` and the README.

## Checks

`make ci` is the gate. Verify probe changes with a live `make status`, not by reading the code.
