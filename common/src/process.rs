//! Signals, privileges and descriptor polling.

use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Set by SIGINT, SIGTERM or SIGHUP once `handle_signals` ran.
pub static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn stop(_signal: libc::c_int) {
    STOP.store(true, Ordering::Relaxed);
}

/// The terminal is gone and writing to it fails, which would end the program in the middle of its cleanup.
extern "C" fn hang_up(signal: libc::c_int) {
    // SAFETY: open, dup2 and close may be used in a signal handler; errno is left as it was for the interrupted call.
    unsafe {
        let errno = *libc::__errno_location();
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
        if null >= 0 {
            libc::dup2(null, libc::STDOUT_FILENO);
            libc::dup2(null, libc::STDERR_FILENO);
            if null > libc::STDERR_FILENO {
                libc::close(null);
            }
        }
        *libc::__errno_location() = errno;
    }
    stop(signal);
}

pub fn is_stopping() -> bool {
    STOP.load(Ordering::Relaxed)
}

/// From here on SIGINT, SIGTERM and SIGHUP (a closed terminal) end the main loop, so cleanup always runs.
/// Under nohup, SIGHUP stays ignored.
pub fn handle_signals() {
    type Handler = extern "C" fn(libc::c_int);
    for (signal, handler) in [(libc::SIGINT, stop as Handler), (libc::SIGTERM, stop), (libc::SIGHUP, hang_up)] {
        // SAFETY: the handlers use only async-signal-safe calls. A zeroed sigaction has an empty mask and no
        // SA_RESTART, so blocking calls return EINTR.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            if signal == libc::SIGHUP {
                libc::sigaction(signal, std::ptr::null(), &mut action);
                if action.sa_sigaction == libc::SIG_IGN {
                    continue;
                }
                action = std::mem::zeroed();
            }
            action.sa_sigaction = handler as usize;
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

pub fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() == 0 }
}

/// Waits until one of the descriptors is readable (or in error).
pub fn wait_readable<const N: usize>(fds: [RawFd; N], timeout: Duration) -> [bool; N] {
    let mut polled = fds.map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
    // SAFETY: `polled` is a valid array of N entries.
    let ready = unsafe { libc::poll(polled.as_mut_ptr(), N as libc::nfds_t, timeout.as_millis() as libc::c_int) };
    polled.map(|entry| ready > 0 && entry.revents != 0)
}
