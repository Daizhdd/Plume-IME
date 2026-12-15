//! Opt-in candidate benchmark. Only stage names, request IDs and relative times leave the process.
use std::{
    io::{BufWriter, Stderr, Write},
    sync::{Mutex, OnceLock},
    time::Instant,
};

struct Trace {
    start: Instant,
    out: Mutex<BufWriter<Stderr>>,
}

fn trace() -> Option<&'static Trace> {
    static TRACE: OnceLock<Option<Trace>> = OnceLock::new();
    TRACE
        .get_or_init(|| {
            (std::env::var_os("SUYAN_PERF").as_deref() == Some("1".as_ref())).then(|| Trace {
                start: Instant::now(),
                out: Mutex::new(BufWriter::with_capacity(65536, std::io::stderr())),
            })
        })
        .as_ref()
}

pub fn mark(stage: &str, serial: u32) {
    if let Some(t) = trace() {
        let us = t.start.elapsed().as_micros();
        if let Ok(mut out) = t.out.lock() {
            let _ = writeln!(out, "perf {stage} {serial} {us}");
        }
    }
}

pub fn flush() {
    if let Some(t) = trace() {
        if let Ok(mut out) = t.out.lock() {
            let _ = out.flush();
        }
    }
}
