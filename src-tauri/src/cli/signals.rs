//! A clean stop: Ctrl+C, SIGTERM, or the terminal closing.
//!
//! Once a signal has been listened to, the system no longer ends the program
//! by itself, for as long as it lives: tokio never gives the signal back. One
//! thread therefore watches to the end, and ends the program when no command
//! is listening (another command of the menu, the rest of an `open --unpack`).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The command that wants a clean stop, if any.
static LISTENER: Mutex<Option<Arc<Listener>>> = Mutex::new(None);
static WATCHING: Mutex<bool> = Mutex::new(false);
/// A stop was asked for since the last [`take_stop`].
static STOPPED: AtomicBool = AtomicBool::new(false);

/// What the shell shows for a program ended by Ctrl+C: 128 + SIGINT.
const INTERRUPT: i32 = super::exit::INTERRUPTED as i32;

struct Listener {
    stop: Arc<AtomicBool>,
    interrupts: AtomicU32,
    on_stop: Box<dyn Fn() + Send + Sync>,
}

/// While it lives, a stop request is left to the command to handle. After, it
/// ends the program at once.
pub struct Listening {
    stop: Arc<AtomicBool>,
}

impl Listening {
    pub fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// The flag set by a stop request.
    pub fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.stop)
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        *held(&LISTENER) = None;
    }
}

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// From now on, a stop request sets the flag of the returned guard instead of
/// ending the program. `on_stop` runs at the first one. A second Ctrl+C ends
/// the program at once.
pub fn listen(on_stop: impl Fn() + Send + Sync + 'static) -> std::io::Result<Listening> {
    let stop = Arc::new(AtomicBool::new(false));
    *held(&LISTENER) = Some(Arc::new(Listener {
        stop: Arc::clone(&stop),
        interrupts: AtomicU32::new(0),
        on_stop: Box::new(on_stop),
    }));
    let listening = Listening { stop };
    let mut watching = held(&WATCHING);
    if !*watching {
        start_watching()?;
        *watching = true;
    }
    Ok(listening)
}

/// Whether a stop was asked for since the last call, even too late for the
/// command under way to be cut: what follows it must not start.
pub fn take_stop() -> bool {
    STOPPED.swap(false, Ordering::SeqCst)
}

/// A signal came; `code` is the exit code of a program it ends.
fn received(code: i32) {
    let listener = held(&LISTENER).clone();
    let Some(listener) = listener else {
        std::process::exit(code);
    };
    STOPPED.store(true, Ordering::SeqCst);
    if code == INTERRUPT && listener.interrupts.fetch_add(1, Ordering::SeqCst) > 0 {
        std::process::exit(code);
    }
    if !listener.stop.swap(true, Ordering::SeqCst) {
        (listener.on_stop)();
    }
}

/// Watch from a thread of its own: the runtime of a command ends with it.
/// Returns once the signals are listened to.
fn start_watching() -> std::io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (ready, started) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("signals".to_string())
        .spawn(move || {
            runtime.block_on(async {
                let ended = watch(|| drop(ready.send(Ok(())))).await;
                let _ = ready.send(ended);
            });
        })?;
    started
        .recv()
        .unwrap_or_else(|_| Err(std::io::Error::other("signals are not listened to")))
}

/// Returns only when the signals cannot be listened to.
#[cfg(unix)]
async fn watch(ready: impl FnOnce()) -> std::io::Result<()> {
    use tokio::signal::unix::{signal, SignalKind};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    // `nohup` asks to outlive the terminal: leave it that way.
    let mut hangup = if hangup_is_ignored() {
        None
    } else {
        Some(signal(SignalKind::hangup())?)
    };
    ready();
    loop {
        let kind = tokio::select! {
            _ = interrupt.recv() => SignalKind::interrupt(),
            _ = terminate.recv() => SignalKind::terminate(),
            _ = async {
                match hangup.as_mut() {
                    Some(hangup) => hangup.recv().await,
                    None => std::future::pending().await,
                }
            } => SignalKind::hangup(),
        };
        received(128 + kind.as_raw_value());
    }
}

/// Returns only when Ctrl+C cannot be listened to.
#[cfg(not(unix))]
async fn watch(ready: impl FnOnce()) -> std::io::Result<()> {
    let mut interrupt = tokio::signal::windows::ctrl_c()?;
    ready();
    while interrupt.recv().await.is_some() {
        received(INTERRUPT);
    }
    Ok(())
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
