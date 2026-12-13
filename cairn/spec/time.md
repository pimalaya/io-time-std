---
cairn: spec
capability: time
status: current
---

# Time

The blocking time module of an application's catalogue, answering io-time's `Time` group (`TimeNow` and `TimeSleep`) on std. A coroutine has no clock: it asks for the time and for sleeps, and `TimeHostStd` answers them, its sleeps interruptible from another thread through a shared flag. A time host of another runtime builds on it.

### Requirement: A clock and sleeps for coroutines

`TimeHostStd` SHALL answer `TimeNow` with the time since it was created, on a monotonic clock, and `TimeSleep` by sleeping the asked duration, any duration taken. Built with `interruptible(flag, poll)`, a sleep SHALL look at the flag before it starts and every `poll`, 1 ms at least, SHALL answer `TimeInterrupted` once it is raised, and SHALL sleep to a deadline on the monotonic clock, so the steps' oversleep does not add up, counting its steps down only when the deadline is past what the clock holds.

#### Scenario: A watch winding down
- GIVEN a coroutine sleeping `Duration::MAX` on an interruptible host
- WHEN another thread raises the flag
- THEN the sleep answers `TimeInterrupted` within a poll, without panicking

#### Scenario: A long sleep in short steps
- GIVEN an interruptible host polling every 1 ms
- WHEN a coroutine sleeps 2 s
- THEN the sleep lasts 2 s and a few milliseconds at most, not 2 s plus the oversleep of 2000 steps

### Requirement: A catalogue module

The crate root SHALL export `Module<'a>`, naming `TimeHostStd`, and `Slot`, naming io-time's `TimeSlot`, so a catalogue reads `time: io_time_std;`. The module SHALL be built from nothing, its clock starting then and its sleeps not interruptible, and SHALL serve io-time's `Time` group; an application wanting them interruptible replaces its `App`'s module with one built by `interruptible`. The crate SHALL have no cargo feature.

#### Scenario: A catalogue made interruptible
- GIVEN an `App` whose time module the application replaced with an interruptible one, its flag raised
- WHEN a coroutine run on it sleeps `Duration::MAX`
- THEN the sleep answers `TimeInterrupted`
