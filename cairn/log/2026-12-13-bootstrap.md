---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free-hosts' time module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, `io-<id>-std` being the blocking one and the base of the others. This is the time domain's std host, answering io-time.

The host, its clock and its sleeps came over unchanged in behaviour. What changed is the shape around them:

- paths: `io_free_hosts::time::std` became the crate root, `io_time_std`, exporting `Module<'a>` and `Slot`; the requests are io-time's (`io_time::*` for `io_free::time::*`);
- `Slot` names io-time's `TimeSlot`, where it named `io_free::slot::Time`;
- no cargo feature: the `time` and `std` features of io-free-hosts are the crate itself;

io-free-hosts' tests/time.rs came over (7 tests).

Capabilities recorded: time.
