//! # Hello
//!
//! A coroutine timing a nap on the host's clock, run on an application
//! whose time module is io-time-std's. README.md shows this file as is.

use std::time::Duration;

use io_free::{app, io::Io, run::Run};
use io_time::{TimeAsk, TimeInterrupted, TimeIo};

/// The protocol: no clock, no runtime, only requests.
async fn nap<V: TimeIo>(io: Io<V>, length: Duration) -> Result<Duration, TimeInterrupted> {
    let start = io.now().await;
    io.sleep(length).await?;
    Ok(io.now().await - start)
}

app! {
    time: io_time_std;
}

fn main() {
    let mut app = App::new(&());
    let slept = app.run(|io| nap(io, Duration::from_millis(250)));
    println!("slept {:?}", slept.unwrap());
}
