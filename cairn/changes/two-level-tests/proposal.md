---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. This proposal is the inventory; it changes no code.

io-time-std is a host: what it does is the OS's monotonic clock and `thread::sleep`. Every test of tests/time.rs runs `TimeHostStd` itself or the crate's module in an `app!` catalogue against the real clock, a flag raised from a real thread included: integration on the OS, kept as is. Only the README check moves.

## Summary

Pure unit tests in src/: 0.

Classified: 8 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 1 | readme.rs 1 |
| H, hand driver in tests/ | 0 | |
| F, fake module | 0 | |
| C, O, P, G | 0 | |
| I, integration (OS clock and threads) | 7 | time.rs 7 |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, time 7, readme 1. After: lib 1, time 7, readme gone.

## Tables

### tests/time.rs (the OS)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_clock_starts_with_the_host_and_never_goes_back | I | `Instant` from the host's creation, a real sleep between two reads. | keep |
| a_plain_sleep_runs_to_its_end | I | `thread::sleep`, a zero sleep included. | keep |
| a_sleep_is_interrupted_by_its_flag | I | A flag raised by a real thread stops `Duration::MAX`; a raised flag stops every later sleep. | keep |
| a_zero_poll_still_sleeps_in_steps | I | The 1 ms floor of the poll step, timed. | keep |
| an_interruptible_sleep_keeps_to_its_deadline | I | 2 s in 1 ms steps against the deadline, the oversleep bounded to 50 ms. | keep; question Q2 |
| a_coroutine_is_answered_by_the_module | I | The crate's own module in `app!`, `now` and `sleep` through `Run`. | keep |
| a_catalogue_takes_an_interruptible_module | I | A module replaced on the `App`, its sleep interrupted. | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; question Q1 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. The `app!` catalogue of tests/time.rs (lines 20-22) names the crate's own module.

## Integration gaps

None worth a test: the uninterruptible `Duration::MAX` sleep never returns, and the deadline overflow path (`checked_add` giving `None`) is already crossed by a_sleep_is_interrupted_by_its_flag.

## Questions for the owner

- Q1 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
- Q2: an_interruptible_sleep_keeps_to_its_deadline sleeps 2 s and fails past 2.05 s. On a loaded CI runner one late wakeup can break the bound; keep it, widen it, or shorten the sleep (the summed oversleep it guards against grows with the step count, so 500 ms in 1 ms steps still shows it).
