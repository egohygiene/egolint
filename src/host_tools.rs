//! Shared bounded capture for explicitly selected, pinned host adapters.

use std::io::{ErrorKind, Read};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Output from one completed direct-argv provider invocation.
#[derive(Debug)]
pub struct Capture {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub duration_ms: u64,
}

/// Sanitized process outcomes; raw provider diagnostics remain private.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureFailure {
    Missing,
    TimedOut,
    OutputLimit,
    Io,
}

/// Capture direct-argv output with a shared stdout/stderr budget and deadline.
///
/// The caller owns executable pinning, argument selection, offline environment
/// and isolated working directory. This helper neither installs a provider nor
/// promises an OS network sandbox. It never waits indefinitely for inherited
/// output pipes after the selected process exits.
///
/// # Errors
/// Reports missing executables, timeouts, excessive output and process I/O errors.
pub fn capture(
    mut command: Command,
    deadline: Instant,
    max_output: usize,
) -> Result<Capture, CaptureFailure> {
    let started = Instant::now();
    if started >= deadline {
        return Err(CaptureFailure::TimedOut);
    }
    if max_output == 0 {
        return Err(CaptureFailure::OutputLimit);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                CaptureFailure::Missing
            } else {
                CaptureFailure::Io
            }
        })?;
    let stdout = child.stdout.take().ok_or(CaptureFailure::Io)?;
    let stderr = child.stderr.take().ok_or(CaptureFailure::Io)?;
    let total = Arc::new(AtomicUsize::new(0));
    let overflow = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::sync_channel(2);
    let out_sender = sender.clone();
    let out_total = Arc::clone(&total);
    let out_overflow = Arc::clone(&overflow);
    std::thread::spawn(move || {
        let result = read_bounded(stdout, &out_total, &out_overflow, max_output);
        let _ = out_sender.send((true, result));
    });
    let err_overflow = Arc::clone(&overflow);
    std::thread::spawn(move || {
        let result = read_bounded(stderr, &total, &err_overflow, max_output);
        let _ = sender.send((false, result));
    });
    let code = loop {
        if overflow.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CaptureFailure::OutputLimit);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CaptureFailure::TimedOut);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(CaptureFailure::Io);
            }
        }
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    for _ in 0..2 {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let (is_stdout, output) = receiver.recv_timeout(remaining).map_err(|_| {
            if overflow.load(Ordering::Relaxed) {
                CaptureFailure::OutputLimit
            } else {
                CaptureFailure::TimedOut
            }
        })?;
        if is_stdout {
            stdout = output?;
        } else {
            stderr = output?;
        }
    }
    if overflow.load(Ordering::Relaxed) {
        return Err(CaptureFailure::OutputLimit);
    }
    Ok(Capture {
        code,
        stdout,
        stderr,
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    })
}

fn read_bounded(
    mut reader: impl Read,
    total: &AtomicUsize,
    overflow: &AtomicBool,
    maximum: usize,
) -> Result<Vec<u8>, CaptureFailure> {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 8192];
    loop {
        let count = reader.read(&mut chunk).map_err(|_| CaptureFailure::Io)?;
        if count == 0 {
            return Ok(bytes);
        }
        let previous = total.fetch_add(count, Ordering::Relaxed);
        let remaining = maximum.saturating_sub(previous);
        bytes.extend_from_slice(&chunk[..count.min(remaining)]);
        if count > remaining {
            overflow.store(true, Ordering::Relaxed);
            return Err(CaptureFailure::OutputLimit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_provider_and_elapsed_deadline_are_distinct() {
        let command = Command::new("egolint-synthetic-provider-that-does-not-exist");
        assert!(matches!(
            capture(command, Instant::now() + Duration::from_secs(1), 100),
            Err(CaptureFailure::Missing)
        ));
        assert!(matches!(
            capture(Command::new("unused"), Instant::now(), 100),
            Err(CaptureFailure::TimedOut)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn exit_status_and_both_streams_are_retained_with_one_output_budget() {
        let mut command = Command::new("sh");
        command.args(["-c", "printf out; printf err >&2; exit 7"]);
        let output = capture(command, Instant::now() + Duration::from_secs(2), 20).unwrap();
        assert_eq!(output.code, Some(7));
        assert_eq!(output.stdout, b"out");
        assert_eq!(output.stderr, b"err");
        let mut command = Command::new("sh");
        command.args(["-c", "printf 12345; printf 67890 >&2"]);
        assert!(matches!(
            capture(command, Instant::now() + Duration::from_secs(2), 9),
            Err(CaptureFailure::OutputLimit)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn inherited_pipe_cannot_hold_the_adapter_past_its_deadline() {
        let started = Instant::now();
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 2 & exit 0"]);
        assert!(matches!(
            capture(command, started + Duration::from_millis(100), 100),
            Err(CaptureFailure::TimedOut)
        ));
        assert!(started.elapsed() < Duration::from_secs(1));
    }
}
