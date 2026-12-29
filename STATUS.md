# STATUS — SigmaOS-SigmaOS-choom

## Maturity

Beta — implemented, tested, oracle-verified.

## What works

- `/proc/<pid>/oom_score` and `oom_score_adj` reads; decimal write
  without trailing newline (matching `ul_path_write_s64`).
- All three modes: show (`-p`), change (`-n` + `-p`), exec
  (`-n` + command).
- util-linux-faithful diagnostics: `invalid PID/adjust argument`
  (with ERANGE strerror suffix), `no PID or COMMAND specified`,
  `no OOM score adjust value specified`, `invalid argument: X`,
  `failed to execute X` with 126/127 errno mapping, Try-help only
  for getopt-class errors.
- `pid_t` falsy-zero quirk (`-p 0` → no-PID path), getopt
  permutation, long-option abbreviation.

## Verification

- 3 lib + 13 CLI tests green; clippy `-D warnings` + fmt clean.
- **40-invocation differential vs util-linux 2.41.3 choom**:
  stdout/stderr/rc byte-identical across show/set/exec/error paths.

## Known limits

- Lowering `oom_score_adj` (negative values) requires
  CAP_SYS_RESOURCE — kernel EPERM surfaces identically.
