//! A clean stop: Ctrl+C, SIGTERM, or the terminal closing.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// From now on, a stop request sets the returned flag instead of killing the
/// program. `on_stop` runs at the first one. A second Ctrl+C ends the program
/// at once.
#[cfg(unix)]
pub fn listen(on_stop: impl Fn() + Send + 'static) -> std::io::Result<Arc<AtomicBool>> {
    use tokio::signal::unix::{signal, SignalKind};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    // `nohup` asks to outlive the terminal: leave it that way.
    let mut hangup = if hangup_is_ignored() {
        None
    } else {
        Some(signal(SignalKind::hangup())?)
    };
    let flag = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&flag);
    tokio::spawn(async move {
        let mut interrupts = 0;
        loop {
            tokio::select! {
                _ = interrupt.recv() => interrupts += 1,
                _ = terminate.recv() => {}
                _ = async {
                    match hangup.as_mut() {
                        Some(hangup) => hangup.recv().await,
                        None => std::future::pending().await,
                    }
                } => {}
            }
            if interrupts >= 2 {
                std::process::exit(i32::from(super::exit::INTERRUPTED));
            }
            if !stop.swap(true, Ordering::SeqCst) {
                on_stop();
            }
        }
    });
    Ok(flag)
}

#[cfg(not(unix))]
pub fn listen(on_stop: impl Fn() + Send + 'static) -> std::io::Result<Arc<AtomicBool>> {
    let flag = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&flag);
    tokio::spawn(async move {
        while tokio::signal::ctrl_c().await.is_ok() {
            if stop.swap(true, Ordering::SeqCst) {
                std::process::exit(i32::from(super::exit::INTERRUPTED));
            }
            on_stop();
        }
    });
    Ok(flag)
}

/// Whether the program was started with SIGHUP ignored. Only Linux tells it
/// without unsafe code; elsewhere, the terminal closing stops the run.
#[cfg(unix)]
fn hangup_is_ignored() -> bool {
    const SIGHUP: u32 = 1;
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            let mask = status
                .lines()
                .find_map(|line| line.strip_prefix("SigIgn:"))?;
            u64::from_str_radix(mask.trim(), 16).ok()
        })
        .is_some_and(|mask| mask & (1 << (SIGHUP - 1)) != 0)
}
