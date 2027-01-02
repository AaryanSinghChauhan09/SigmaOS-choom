# SigmaOS-choom

Display and adjust OOM-killer score: /proc oom_score/oom_score_adj read+write, -p/-n, exec mode with 126/127 errno mapping (util-linux choom port)

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `choom`, `sigmaos-choom`, `oom-score`
- **Depends on:** none declared
- **Test evidence:** `16 tests green; differential vs util-linux 2.41.3 choom byte-identical stdout/stderr/rc across 40 invocations`
- **Next milestone:** none — flag-complete port

## Overview

`choom` displays and adjusts the OOM-killer score of a process — a
faithful port of util-linux `choom(1)` (2.41 semantics).

## Usage

```sh
sigmaos-choom -p 1234            # show OOM score + adjust value
sigmaos-choom -n 500 -p 1234     # set oom_score_adj to 500
sigmaos-choom -n -800 make       # run a command with adjusted score
```

## Options

| Option | Meaning |
|---|---|
| `-n`, `--adjust <num>` | set `oom_score_adj` (kernel range ±1000) |
| `-p`, `--pid <num>` | target process (omit for self/exec mode) |
| `-h`, `--help`, `-V`, `--version` | help / version |

## Behaviour notes

- `strtos32` base-10 parsing: leading whitespace/`+`/`-` ok,
  trailing junk rejected, ERANGE appends `: Numerical result out of
  range`.
- `pid` is a C `pid_t` — `-p 0` is falsy and falls through to the
  no-PID/no-command diagnostics, exactly like the reference.
- Show mode prints both `oom_score` (badness) and `oom_score_adj`.
- Set mode reads the old value, writes the new one, and reports
  `changed from X to Y`; kernel errors (EINVAL range, EPERM
  privilege) surface as `failed to set score adjust value`.
- Exec mode sets the score on self then `execvp`s; failures map
  ENOENT→127, everything else→126.

## Build & test

```sh
cargo build && cargo test
cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

License: GPL-3.0-or-later.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-choom)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
