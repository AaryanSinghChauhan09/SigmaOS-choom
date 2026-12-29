# SigmaOS-choom

Display and adjust OOM-killer score: /proc oom_score/oom_score_adj read+write, -p/-n, exec mode with 126/127 errno mapping (util-linux choom port)

## Overview

`SigmaOS-choom` — Display and adjust OOM-killer score: /proc oom_score/oom_score_adj read+write, -p/-n, exec mode with 126/127 errno mapping (util-linux choom port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
