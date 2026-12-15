//! Isolated client for scripts/stress-candidate.ps1. No text is written to the trace.
use std::thread::sleep;
use std::time::{Duration, Instant};
use suyan_core::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let seconds: u32 = args.next().unwrap().parse().unwrap();
    let rounds: u32 = args.next().unwrap().parse().unwrap();
    let rates: Vec<u32> = args
        .next()
        .unwrap()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();
    let soak = args.next().as_deref() == Some("soak");
    let session = (std::process::id() as u64) << 32 | 17;
    let mut serial = 0;
    let mut call = |action| {
        serial += 1;
        let f = ipc::call(&Request {
            session,
            serial,
            action,
        })
        .expect("candidate IPC failed");
        assert_eq!(f.serial, serial);
        f
    };
    let anchor = Anchor {
        left: 310,
        top: 300,
        bottom: 324,
        ..Default::default()
    };
    // Warm up the popup and exercise real transitions before timing the stream.
    call(Action::Focus("candidate-bench".into()));
    for c in "shi".chars() {
        call(Action::Input(Key::Char(c)));
    }
    call(Action::Show(anchor));
    sleep(Duration::from_secs(1));
    for key in [Key::Down, Key::Up, Key::Next, Key::Prev] {
        let f = call(Action::Input(key));
        assert!(!f.choices.is_empty());
        call(Action::Show(anchor));
        sleep(Duration::from_millis(50));
    }
    let first = call(Action::Input(Key::Up));
    call(Action::Show(anchor));
    sleep(Duration::from_millis(50));
    assert_eq!(call(Action::Input(Key::Pick(0))).commit, first.choices[0]);
    call(Action::Blur);
    let mut cases: Vec<_> = (1..=rounds)
        .flat_map(|round| rates.iter().map(move |&hz| (round, hz, seconds)))
        .collect();
    if soak {
        cases.push((rounds + 1, 120, 900));
    }
    for (round, hz, seconds) in cases {
        assert!(!call(Action::Focus("candidate-bench".into())).english);
        for c in "ni".chars() {
            call(Action::Input(Key::Char(c)));
        }
        call(Action::Show(anchor));
        sleep(Duration::from_millis(200));
        let start = Instant::now();
        let mut count = 0;
        let mut rows = Vec::new();
        let mut previous = Vec::new();
        while start.elapsed() < Duration::from_secs(seconds.into()) {
            let key = match count % 6 {
                0 => Key::Char('h'),
                1 => Key::Char('a'),
                2 => Key::Char('o'),
                _ => Key::Back,
            };
            let now = Instant::now();
            let f = call(Action::Input(key));
            let us = now.elapsed().as_micros();
            assert!(!f.choices.is_empty());
            if count % 6 == 2 {
                assert_eq!(f.choices[0], "你好");
            }
            call(Action::Show(anchor));
            rows.push((f.serial, us, previous != f.choices));
            previous = f.choices;
            count += 1;
            if hz > 0 {
                let deadline = start + Duration::from_secs_f64(count as f64 / hz as f64);
                sleep(deadline.saturating_duration_since(Instant::now()));
            }
        }
        let elapsed = start.elapsed().as_micros();
        sleep(Duration::from_millis(200));
        call(Action::Blur);
        for (id, us, changed) in rows {
            println!("{round} {hz} {elapsed} {id} {us} {}", changed as u8);
        }
    }
    if soak {
        call(Action::Focus("candidate-bench".into()));
        call(Action::Input(Key::Char('a')));
        call(Action::Show(anchor));
        sleep(Duration::from_secs(60));
        call(Action::Hide);
        sleep(Duration::from_secs(60));
        call(Action::Blur);
    }
}
