# GHOST market genesis — runner guard

Local synthetic testing only. This repairs the Python runner's lack of a wall-clock limit and child-process cleanup. It is not a Rust/Xark evaluator fix and does not establish why a test stalled. The existing circuit sources, compiled artifacts, isolated Rust source transformation, 43-case schedule and acceptance conditions are unchanged. No proving, signing, settlement or deployment.

Each Cargo invocation has a 120-second wall-clock limit (including any compile time), a heartbeat every 15 seconds, and a private process group. On timeout or interruption the group is terminated. Resource diagnostics (PID, PPID, process group, state, elapsed time, CPU time, CPU%, RSS and command name) are stored in a separate `.watchdog` file. No memory dumps or command arguments. A timeout is a failure, never a pass or a skipped case. Uninterruptible OS tasks may still require OS-level recovery.

## Diagnose the existing case first

`python3 -I -B diagnose-existing.py "$W" "$C" "$ORIGINAL_ZIP"`

`C` is the directory printed as `Isolated candidate:` in the interrupted FIX1 run, not the original combined-run directory. Default case: `transition:200-05-sell`. The `--case` flag may select a different existing scheduled case. The diagnostic checks the pinned original ZIP, exact copied source and generated isolated harness, and prior recorded compiled artifact hashes. It writes its separate logs next to the candidate, not into the candidate's existing evidence. It does not declare a suite pass or change prior statuses. Do not start it while the prior test is still running.

## Full suite, only after the stall is understood

`python3 -I -B resume-isolated.py "$W" "$FAILED" "$ORIGINAL_ZIP"`

`FAILED` is the original failed `ghost-market-identity-genesis` directory (not the FIX1 isolated directory). This starts a new candidate and requires every original check to pass; it does not reuse prior success markers as new evidence. If it times out, preserve the logs and stop. No deployment approval.

## Authoring verification

15 Python tests passed, including three live subprocess checks (success, nonzero exit, timeout with child cleanup). Actual original ZIP fingerprint and source transformation anchors verified. Diagnostic CLI syntax checked. The user's Rust/Xark runtime and local candidate are not available here, so no Rust test pass or resolution of its hang is claimed. Release remains blocked.
