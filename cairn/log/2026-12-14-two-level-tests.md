---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out here, the change left active on two owner questions.

- The 7 tests of tests/time.rs run the host and its module against the OS's clock and sleep: integration, kept.
- Family ruling 11 moves io-free's catalogue tests to the host crates with their real modules. This crate takes two: a_replaced_module_answers_in_its_slot (tests/time.rs), one coroutine answered by the module an `App` built and by the one replacing it in its slot; and tests/allocations.rs, alone in its binary with a counting global allocator (ruling 9), a run of the clock and a sleep on the catalogue allocating nothing, interruptible or not.
- The crate doc's catalogue example imports `app!` instead of naming `io_free::app!` inline (GUIDELINES crate-004).
- Left for the owner: tests/readme.rs (family-wide question Q1) and the 2.05 s bound of an_interruptible_sleep_keeps_to_its_deadline (Q2).

Counts per binary, before and after: lib 0 to 0, time 7 to 8, readme 1 to 1, allocations new with 2. No test disappeared.
