---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q1 (tests/readme.rs, family-wide) and Q2 (the 2 s deadline bound): open, both tests left as they are.
- [ ] Move readme_shows_the_hello_example as ruled in Q1; delete tests/readme.rs.
- [ ] an_interruptible_sleep_keeps_to_its_deadline as ruled in Q2.
- [x] Keep the 7 I tests of tests/time.rs.
- [x] Take over io-free's catalogue tests the time module can carry (family ruling 11), in the moves below.
- [x] Replace the inline-qualified `io_free::app!` of the crate doc by a `use` (GUIDELINES crate-004).
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` default and all features, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, time 7, readme 1) and after (lib 0, allocations 2, time 8, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 and Q2 are ruled and carried out.

## Moves (family ruling 11, io-free to this crate)

| From | To |
| --- | --- |
| io-free tests/app.rs an_overridden_module_answers_in_its_slot | tests/time.rs a_replaced_module_answers_in_its_slot: one coroutine on two `App`s, the module replaced in its slot on one. The type-level override (two module types for one slot in two catalogues) needs a second time host; none exists. |
| io-free tests/allocations.rs a_catalogue_run_allocates_nothing (the run part) | tests/allocations.rs a_catalogue_run_allocates_nothing and an_interruptible_sleep_allocates_nothing, alone in their binary (family ruling 9). The nested-front part has no real front here and stays with io-free. |
