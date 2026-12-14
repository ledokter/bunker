//! The pipe agents and scripts drive BUNKER through (`bunker --mcp`, `bunker call`, later the HTTP API): one request, one answer.
//!
//! A client connects, writes one request (UTF-8 JSON, ended by a line break or by closing its writing), reads one answer and the
//! server closes. Each connection is served on a thread of its own, so a long search does not hold up a quick question.
//!
//! SAFETY OF IT. The same security descriptor as the state pipe ([`crate::statepipe`]): only the user who runs bunker, SYSTEM and
//! administrators may connect, and remote clients are refused. What the request may do is the app's decision (`agent_api`: off
//! unless the user turns it on, only inside the drives and folders the user ticked); this module only carries text, and reads at
//! most [`REQUEST_MOST`] bytes of it.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, ERROR_PIPE_CONNECTED, GetLastError, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_NONE, FlushFileBuffers, OPEN_EXISTING, PIPE_ACCESS_DUPLEX,
    ReadFile, WriteFile,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    PeekNamedPipe, WaitNamedPipeW,
};
use windows::core::PCWSTR;

use crate::wide::wide;

/// The longest request read (a plan of many thousand moves fits; a runaway client does not fill the memory).
pub const REQUEST_MOST: usize = 16 << 20;

/// The pipe's name: per user and session, like the state pipe's.
pub fn pipe_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default().to_lowercase();
    format!(r"\\.\pipe\bunker-agents-{user}-{}", crate::single_instance::session_id())
}

/// Serves the pipe for as long as the process lives: each request is given to `answer` on a thread of its own. `false` when it
/// could not be set up.
pub fn serve(answer: impl Fn(String) -> String + Send + Sync + 'static) -> bool {
    serve_at(pipe_name(), answer)
}

fn serve_at(name: String, answer: impl Fn(String) -> String + Send + Sync + 'static) -> bool {
    let Some(sid) = crate::dock::startuser::current_sid() else { return false };
    let mut sd = PSECURITY_DESCRIPTOR::default();
    let text = wide(format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)(A;;GA;;;BA)"));
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(PCWSTR(text.as_ptr()), SDDL_REVISION_1, &mut sd, None) }.is_err() {
        return false;
    }
    let sd_addr = sd.0 as usize;
    let answer = std::sync::Arc::new(answer);
    std::thread::Builder::new()
        .name("rf-agent-pipe".into())
        .spawn(move || {
            let w = wide(&name);
            loop {
                let attrs = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd_addr as *mut _, bInheritHandle: false.into() };
                let pipe = unsafe {
                    CreateNamedPipeW(
                        PCWSTR(w.as_ptr()),
                        PIPE_ACCESS_DUPLEX,
                        PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                        PIPE_UNLIMITED_INSTANCES,
                        1 << 20,
                        1 << 20,
                        0,
                        Some(&attrs),
                    )
                };
                if pipe.is_invalid() {
                    log::warn!("agent pipe: could not be made");
                    break;
                }
                let connected = unsafe { ConnectNamedPipe(pipe, None) }.is_ok() || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
                if !connected {
                    let _ = unsafe { CloseHandle(pipe) };
                    continue;
                }
                // (the next client is waited for at once: this one is served on a thread of its own)
                let h = pipe.0 as usize;
                let answer = answer.clone();
                let _ = std::thread::Builder::new().name("rf-agent-call".into()).spawn(move || {
                    let pipe = HANDLE(h as *mut _);
                    if let Some(request) = read_request(pipe) {
                        let text = answer(request);
                        write_all(pipe, text.as_bytes());
                        let _ = unsafe { FlushFileBuffers(pipe) };
                    }
                    let _ = unsafe { DisconnectNamedPipe(pipe) };
                    let _ = unsafe { CloseHandle(pipe) };
                });
            }
            let _ = unsafe { LocalFree(Some(HLOCAL(sd_addr as *mut _))) };
        })
        .is_ok()
}

/// The request: up to the first line break, or all of it when the client closes its writing first. `None`: nothing came within
/// 30 s, it was longer than [`REQUEST_MOST`], or not UTF-8.
fn read_request(pipe: HANDLE) -> Option<String> {
    let until = Instant::now() + Duration::from_secs(30);
    let mut out = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let mut ready = 0u32;
        if unsafe { PeekNamedPipe(pipe, None, 0, None, Some(&mut ready), None) }.is_err() {
            break;
        }
        if ready == 0 {
            if Instant::now() >= until {
                return None;
            }
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        let mut got = 0u32;
        let n = (ready as usize).min(buf.len());
        if unsafe { ReadFile(pipe, Some(&mut buf[..n]), Some(&mut got), None) }.is_err() || got == 0 {
            break;
        }
        out.extend_from_slice(&buf[..got as usize]);
        if out.len() > REQUEST_MOST {
            return None;
        }
        if let Some(end) = out.iter().position(|b| *b == b'\n') {
            out.truncate(end);
            break;
        }
    }
    String::from_utf8(out).ok()
}

fn write_all(pipe: HANDLE, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        let mut wrote = 0u32;
        if unsafe { WriteFile(pipe, Some(bytes), Some(&mut wrote), None) }.is_err() || wrote == 0 {
            return;
        }
        bytes = &bytes[wrote as usize..];
    }
}

/// Whether a BUNKER serves the pipe now (waits at most `wait` for a free instance).
pub fn is_served(wait: Duration) -> bool {
    let w = wide(pipe_name());
    unsafe { WaitNamedPipeW(PCWSTR(w.as_ptr()), wait.as_millis().min(u32::MAX as u128) as u32) }.as_bool()
}

/// Sends `request` to the running BUNKER and returns its answer. `None`: none serves the pipe, or no answer came within
/// `answer_limit` (a search of a whole drive without the index, a hash of a big file: the caller chooses).
pub fn call(request: &str, wait: Duration, answer_limit: Duration) -> Option<String> {
    call_at(&pipe_name(), request, wait, answer_limit)
}

fn call_at(name: &str, request: &str, wait: Duration, answer_limit: Duration) -> Option<String> {
    let w = wide(name);
    unsafe {
        let _ = WaitNamedPipeW(PCWSTR(w.as_ptr()), wait.as_millis().min(u32::MAX as u128) as u32);
        let h: HANDLE =
            CreateFileW(PCWSTR(w.as_ptr()), FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0, FILE_SHARE_NONE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None)
                .ok()?;
        let mut line = request.replace(['\r', '\n'], " ");
        line.push('\n');
        write_all(h, line.as_bytes());
        // (as the state pipe's question: read what is there, never a read that could wait for ever on a server being torn down)
        let until = Instant::now() + answer_limit;
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        let ended = loop {
            let mut ready = 0u32;
            if PeekNamedPipe(h, None, 0, None, Some(&mut ready), None).is_err() {
                break true;
            }
            if ready == 0 {
                if Instant::now() >= until {
                    break false;
                }
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            let mut got = 0u32;
            let n = (ready as usize).min(buf.len());
            if ReadFile(h, Some(&mut buf[..n]), Some(&mut got), None).is_err() || got == 0 {
                break true;
            }
            out.extend_from_slice(&buf[..got as usize]);
        };
        let _ = CloseHandle(h);
        if !ended {
            return None;
        }
        String::from_utf8(out).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_pipe(what: &str) -> String {
        format!(r"\\.\pipe\bunker-agents-test-{what}-{}", std::process::id())
    }

    #[test]
    fn a_request_gets_its_answer() {
        let name = test_pipe("echo");
        assert!(serve_at(name.clone(), |req| format!("{{\"got\":{}}}", req.len())));
        let got = (0..50).find_map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            call_at(&name, "{\"tool\":\"x\"}", Duration::from_millis(200), Duration::from_secs(5))
        });
        assert_eq!(got.as_deref(), Some("{\"got\":12}"));
    }

    #[test]
    fn line_breaks_in_a_request_do_not_cut_it() {
        let name = test_pipe("lines");
        assert!(serve_at(name.clone(), |req| req));
        let got = (0..50).find_map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            call_at(&name, "a\nb\r\nc", Duration::from_millis(200), Duration::from_secs(5))
        });
        assert_eq!(got.as_deref(), Some("a b  c"));
    }

    #[test]
    fn two_callers_at_once_are_both_answered() {
        let name = test_pipe("two");
        assert!(serve_at(name.clone(), |req| {
            if req == "slow" {
                std::thread::sleep(Duration::from_millis(600));
            }
            req
        }));
        std::thread::sleep(Duration::from_millis(100));
        let n2 = name.clone();
        let slow = std::thread::spawn(move || call_at(&n2, "slow", Duration::from_secs(2), Duration::from_secs(5)));
        std::thread::sleep(Duration::from_millis(50));
        let t = Instant::now();
        let quick = call_at(&name, "quick", Duration::from_secs(2), Duration::from_secs(5));
        assert_eq!(quick.as_deref(), Some("quick"));
        assert!(t.elapsed() < Duration::from_millis(500), "the quick one waited for the slow one: {:?}", t.elapsed());
        assert_eq!(slow.join().unwrap().as_deref(), Some("slow"));
    }

    #[test]
    fn nobody_serving_is_none() {
        assert_eq!(call_at(&test_pipe("nobody"), "x", Duration::from_millis(50), Duration::from_millis(200)), None);
    }
}
