//! Clipboard with automatic clearing.
//!
//! One worker thread owns the clipboard handle (some platforms need the owner to
//! stay alive for the content to stay available). After a timeout it clears the
//! clipboard, but only if it still holds the text we put there.

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

struct Job {
    text: Zeroizing<String>,
    clear_after: u32,
    reply: Sender<Result<(), String>>,
}

static WORKER: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();

fn worker(rx: Receiver<Job>) {
    let mut cb: Option<arboard::Clipboard> = None;
    let mut pending: Option<(Instant, Zeroizing<String>)> = None;
    loop {
        let next = match &pending {
            Some((at, _)) => rx.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match next {
            Ok(job) => {
                if cb.is_none() {
                    cb = arboard::Clipboard::new().ok();
                }
                let res = match cb.as_mut() {
                    Some(c) => c.set_text(job.text.as_str()).map_err(|e| e.to_string()),
                    None => Err("The clipboard is not available".to_string()),
                };
                pending = if res.is_ok() && job.clear_after > 0 {
                    Some((Instant::now() + Duration::from_secs(job.clear_after.into()), job.text.clone()))
                } else {
                    None
                };
                let _ = job.reply.send(res);
            }
            Err(RecvTimeoutError::Timeout) => {
                if let (Some((_, text)), Some(c)) = (pending.take(), cb.as_mut()) {
                    if c.get_text().map(|t| Zeroizing::new(t) == text).unwrap_or(false) {
                        let _ = c.clear();
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// Put text on the clipboard; clear it after `clear_after` seconds (0 = never).
pub fn copy(text: &str, clear_after: u32) -> Result<(), String> {
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) = channel();
        std::thread::spawn(move || worker(rx));
        Mutex::new(tx)
    });
    let (reply, answer) = channel();
    tx.lock()
        .map_err(|_| "clipboard worker failed".to_string())?
        .send(Job { text: Zeroizing::new(text.to_string()), clear_after, reply })
        .map_err(|_| "clipboard worker stopped".to_string())?;
    answer.recv_timeout(Duration::from_secs(3)).map_err(|_| "The clipboard did not respond".to_string())?
}
