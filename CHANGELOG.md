# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking std host of the io-time requests, carved out of io-free-hosts' `time` module: `TimeHostStd` (`new`, `interruptible`, `now`, `sleep`), serving the `Time` group, its clock monotonic and its sleeps interruptible from another thread.

  Paths `io_free_hosts::time::std` become `io_time_std`: the crate root exports `Module<'a>` and `Slot` (`io_time::TimeSlot`), so a catalogue reads `time: io_time_std;`. The crate has no cargo feature.

