//! Per-packet cost of the data plane crypto: `cargo run --release --example bench [packets]`.
//! In-process only; touches no network.

use std::collections::HashMap;
use std::time::Instant;

use vpn4hound_common::crypto::{public_key, random, respond, Initiator};

fn main() {
    let count: usize = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(20_000);
    let (server, client) = (random(), random());
    let mut initiator = Initiator::new(client, public_key(&server));
    let accepted = respond(&server, &initiator.create().unwrap(), &HashMap::from([(public_key(&client), 0)])).unwrap();
    let (mut from, mut to) = (initiator.consume(&accepted.reply).unwrap(), accepted.session);
    let packet = [0x45u8; 1380];
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let started = Instant::now();
        let frame = from.encrypt(&packet).unwrap();
        to.decrypt(&frame).unwrap();
        samples.push(started.elapsed());
    }
    samples.sort();
    let mean = samples.iter().sum::<std::time::Duration>() / count as u32;
    println!("1380-byte packet, encrypt + decrypt: p50 {:?}, p99 {:?}, mean {mean:?}", samples[count / 2], samples[count * 99 / 100]);
}
