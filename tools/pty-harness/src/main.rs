//! PTY end-to-end harness for examples/interactive.
//!
//! Usage: pty-harness <demo-binary> [extra args...]
//!
//! Spawns the demo on a fresh pseudo-terminal (80x24)
//! as its stdin/stdout/stderr and controlling terminal,
//! then drives it like a user:
//!   1. initial frame: alternate screen entered, cursor
//!      hidden, "> Apple" selected, footer visible, and
//!      the slave termios is in raw mode (ICANON/ECHO
//!      cleared);
//!   2. "j"        -> selection moves to Banana;
//!   3. Down arrow -> selection moves to Cherry;
//!   4. "k"        -> selection back to Banana;
//!   5. Up arrow   -> selection back to Apple;
//!   6. resize pty 80x24 -> 60x20 (TIOCSWINSZ, kernel
//!      SIGWINCH) -> footer redrawn at row 20
//!      (ESC[20;1H) via the Resize event;
//!   7. "q"        -> exit status 0 within the timeout,
//!      leave-alternate-screen and show-cursor sequences
//!      in the output, slave termios ICANON/ECHO bits
//!      restored to their pre-spawn values.
//! Prints one PASS line per assertion and "PASS all" at
//! the end; exits nonzero on the first failure, dumping
//! the full captured output escaped.
//!
//! No external crates. std has no openpty, so the pty is
//! allocated with the POSIX route -- posix_openpt,
//! grantpt, unlockpt, ptsname_r, open the slave -- all
//! in libc, which Rust already links; no libutil
//! openpty and no #[link] attribute needed. poll, read,
//! write, fork, setsid, ioctl (TIOCSWINSZ/TIOCSCTTY),
//! tcgetattr, waitpid and kill are likewise declared
//! directly. Linux/glibc only, which is what CI runs.
//!
//! Termwiz mode (extra arg `termwiz`, Step 15): raw
//! enable emits bracketed paste (2004), mouse
//! 1003/1006 and modifyOtherKeys, the first flush
//! repaints (hide, clear, CRLF-separated lines), key
//! frames replay queued deltas (per-cell cup + attrs
//! + symbol, so selection text is asserted with
//! spaces removed from the stripped output -- cups
//! strip to spaces between delta cells), resize
//! autoresizes the surface and repaints (footer on
//! the last CRLF line, asserted via the repaint
//! clear + footer text instead of a row-20 cup), and
//! exit is the drop sequence (cnorm, 2004l, 1006l,
//! 1003l, modifyOtherKeys off, 1049l).
//!
//! Assertion contract with the demo (see c_notes.md):
//! the list highlight symbol is "> ", items are Apple,
//! Banana, Cherry, ... in that order, the footer text
//! is "j/k/arrows move, q quit", raw mode is enabled
//! before the first frame is drawn, and exit restores
//! cursor + alternate screen + cooked mode. Selection
//! assertions run on the output with ANSI escape
//! sequences stripped, so they do not depend on where
//! the backend puts SGR or cursor-move sequences inside
//! a frame; they only depend on emission order, which
//! is row-major cell order.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_ulong, c_void};
use std::time::{Duration, Instant};

const O_RDWR: c_int = 2;
const O_NOCTTY: c_int = 0o400;
const TIOCSWINSZ: c_ulong = 0x5414;
const TIOCSCTTY: c_ulong = 0x540e;
const ICANON: u32 = 0x0002;
const ECHO: u32 = 0x0008;
const POLLIN: i16 = 0x1;
const WNOHANG: c_int = 1;
const SIGKILL: c_int = 9;
const SIGWINCH: c_int = 28;
const PHASE_TIMEOUT: Duration = Duration::from_secs(5);

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

/// glibc struct termios (x86_64/aarch64 layout). Only
/// c_lflag is read; the rest is padding the kernel and
/// libc write into, so the full layout must be present.
#[repr(C)]
#[derive(Clone, Copy)]
struct Termios {
    c_iflag: u32,
    c_oflag: u32,
    c_cflag: u32,
    c_lflag: u32,
    c_line: u8,
    c_cc: [u8; 32],
    c_ispeed: u32,
    c_ospeed: u32,
}

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

extern "C" {
    fn posix_openpt(flags: c_int) -> c_int;
    fn grantpt(fd: c_int) -> c_int;
    fn unlockpt(fd: c_int) -> c_int;
    fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: usize) -> c_int;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn dup2(oldfd: c_int, newfd: c_int) -> c_int;
    fn fork() -> c_int;
    fn setsid() -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int;
    fn tcgetattr(fd: c_int, termios: *mut Termios) -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn kill(pid: c_int, sig: c_int) -> c_int;
    fn _exit(status: c_int) -> !;
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn __errno_location() -> *mut c_int;
}

fn errno() -> c_int {
    unsafe { *__errno_location() }
}

fn sys_err(what: &str) -> String {
    format!("{what} failed, errno {}", errno())
}

/// Escape bytes for the failure dump: ESC as \e, the
/// usual \\ \n \r \t, printable ASCII raw, everything
/// else \xNN. (Unlike the scene escape, bytes >= 0x80
/// are hex-escaped here so the dump is pure ASCII.)
fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        match b {
            0x1b => out.push_str("\\e"),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out
}

/// Remove CSI (ESC [ ... final) and OSC (ESC ] ... BEL
/// or ESC \) sequences, plus any other two-byte ESC
/// sequence, leaving the printed text in emission
/// order. A cursor-position sequence (final H or f)
/// becomes one space: the cell diff skips unchanged
/// space cells and jumps over them with a MoveTo, so
/// without this the footer words would run together
/// ("j/k/arrowsmove,qquit", CI 51258819383).
fn strip_ansi(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'[' => {
                    i += 2;
                    while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                        i += 1;
                    }
                    if i < bytes.len() && (bytes[i] == b'H' || bytes[i] == b'f') {
                        out.push(b' ');
                    }
                    i += 1; // the final byte
                }
                b']' => {
                    i += 2;
                    while i < bytes.len() && bytes[i] != 0x07 {
                        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                            i += 1;
                            break;
                        }
                        i += 1;
                    }
                    i += 1;
                }
                _ => i += 2,
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn stripped_contains(bytes: &[u8], needle: &str) -> bool {
    contains(&strip_ansi(bytes), needle.as_bytes())
}

/// Termwiz delta frames put a cup before every queued
/// cell, and cups strip to spaces, so contiguous text
/// only holds with spaces removed on both sides.
fn stripped_nospace_contains(bytes: &[u8], needle: &str) -> bool {
    let hay: Vec<u8> = strip_ansi(bytes)
        .into_iter()
        .filter(|b| *b != b' ' && *b != b'\r' && *b != b'\n')
        .collect();
    let want: Vec<u8> = needle.bytes().filter(|b| *b != b' ').collect();
    contains(&hay, &want)
}

/// Selection/footer predicate: exact stripped text,
/// or space-insensitive in termwiz mode (see above).
fn text_contains(bytes: &[u8], needle: &str, termwiz_mode: bool) -> bool {
    if termwiz_mode {
        stripped_nospace_contains(bytes, needle)
    } else {
        stripped_contains(bytes, needle)
    }
}

struct Session {
    pid: c_int,
    master: c_int,
    slave: c_int,
    out: Vec<u8>,
    exit_status: Option<c_int>,
}

impl Session {
    fn mark(&self) -> usize {
        self.out.len()
    }

    /// Poll the master once (up to `ms`), appending any
    /// output. Returns false on EOF/EIO (child gone).
    fn drain_once(&mut self, ms: c_int) -> bool {
        let mut pfd = PollFd {
            fd: self.master,
            events: POLLIN,
            revents: 0,
        };
        let ready = unsafe { poll(&mut pfd, 1, ms) };
        if ready <= 0 {
            return true; // timeout or EINTR: no data, not EOF
        }
        let mut buf = [0u8; 4096];
        let n = unsafe { read(self.master, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if n > 0 {
            self.out.extend_from_slice(&buf[..n as usize]);
            true
        } else {
            false
        }
    }

    /// Drain whatever is already buffered on the master
    /// without waiting. Used after the child exits so
    /// final bytes are captured before asserting.
    fn drain_available(&mut self) {
        loop {
            let mut pfd = PollFd {
                fd: self.master,
                events: POLLIN,
                revents: 0,
            };
            let ready = unsafe { poll(&mut pfd, 1, 0) };
            if ready <= 0 {
                return;
            }
            let mut buf = [0u8; 4096];
            let n = unsafe { read(self.master, buf.as_mut_ptr() as *mut c_void, buf.len()) };
            if n > 0 {
                self.out.extend_from_slice(&buf[..n as usize]);
            } else {
                return;
            }
        }
    }

    /// Record the child's exit status if it has exited.
    fn reap(&mut self) -> Option<c_int> {
        if self.exit_status.is_none() && self.pid > 0 {
            let mut status: c_int = 0;
            let done = unsafe { waitpid(self.pid, &mut status, WNOHANG) };
            if done == self.pid {
                self.exit_status = Some(status);
            }
        }
        self.exit_status
    }

    /// Wait until `pred` holds for the output captured
    /// since `mark`, the child exits, or the phase
    /// timeout runs out.
    fn wait_from(
        &mut self,
        mark: usize,
        what: &str,
        pred: impl Fn(&[u8]) -> bool,
    ) -> Result<(), String> {
        let deadline = Instant::now() + PHASE_TIMEOUT;
        loop {
            if pred(&self.out[mark..]) {
                return Ok(());
            }
            if let Some(status) = self.reap() {
                // One last drain: final bytes may still be
                // sitting in the pty buffer.
                self.drain_available();
                if pred(&self.out[mark..]) {
                    return Ok(());
                }
                return Err(format!(
                    "child exited (status {status}) while waiting for {what}"
                ));
            }
            if Instant::now() >= deadline {
                return Err(format!("timeout waiting for {what}"));
            }
            self.drain_once(50);
        }
    }

    fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut sent = 0;
        while sent < bytes.len() {
            let n = unsafe {
                write(
                    self.master,
                    bytes[sent..].as_ptr() as *const c_void,
                    bytes.len() - sent,
                )
            };
            if n <= 0 {
                return Err(sys_err("write to pty master"));
            }
            sent += n as usize;
        }
        Ok(())
    }

    /// Wait for the child to exit, draining output, and
    /// return its exit code (None if killed by signal).
    fn wait_exit(&mut self) -> Result<Option<c_int>, String> {
        let deadline = Instant::now() + PHASE_TIMEOUT;
        loop {
            self.drain_once(20);
            if let Some(status) = self.reap() {
                self.drain_available();
                if status & 0x7f == 0 {
                    return Ok(Some((status >> 8) & 0xff));
                }
                return Ok(None);
            }
            if Instant::now() >= deadline {
                return Err("timeout waiting for child to exit".to_string());
            }
        }
    }

    fn slave_lflag(&self) -> Result<u32, String> {
        let mut tio = Termios {
            c_iflag: 0,
            c_oflag: 0,
            c_cflag: 0,
            c_lflag: 0,
            c_line: 0,
            c_cc: [0; 32],
            c_ispeed: 0,
            c_ospeed: 0,
        };
        if unsafe { tcgetattr(self.slave, &mut tio) } != 0 {
            return Err(sys_err("tcgetattr on pty slave"));
        }
        Ok(tio.c_lflag)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // Never leave a demo running on a pty behind us.
        if self.pid > 0 && self.exit_status.is_none() {
            unsafe {
                kill(self.pid, SIGKILL);
                let mut status: c_int = 0;
                waitpid(self.pid, &mut status, 0);
            }
        }
        unsafe {
            close(self.master);
            close(self.slave);
        }
    }
}

fn run(program: &str, extra_args: &[String]) -> Result<(), String> {
    // Allocate the pty pair.
    let master = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    if master < 0 {
        return Err(sys_err("posix_openpt"));
    }
    if unsafe { grantpt(master) } != 0 {
        return Err(sys_err("grantpt"));
    }
    if unsafe { unlockpt(master) } != 0 {
        return Err(sys_err("unlockpt"));
    }
    let mut name_buf = [0 as c_char; 128];
    if unsafe { ptsname_r(master, name_buf.as_mut_ptr(), name_buf.len()) } != 0 {
        return Err(sys_err("ptsname_r"));
    }
    let name_len = name_buf.iter().position(|&c| c == 0).unwrap_or(0);
    let slave_name: Vec<u8> = name_buf[..name_len].iter().map(|&c| c as u8).collect();
    let slave_c = CString::new(slave_name).map_err(|_| "bad slave name".to_string())?;
    let slave = unsafe { open(slave_c.as_ptr(), O_RDWR | O_NOCTTY) };
    if slave < 0 {
        return Err(sys_err("open pty slave"));
    }

    // Window size before spawn, so the demo's first
    // frame is already 80x24.
    let ws = Winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    if unsafe { ioctl(slave, TIOCSWINSZ, &ws as *const Winsize) } != 0 {
        return Err(sys_err("ioctl TIOCSWINSZ"));
    }

    let mut session = Session {
        pid: 0,
        master,
        slave,
        out: Vec::new(),
        exit_status: None,
    };
    let lflag_before = session.slave_lflag()?;

    // argv for execvp: program plus any extra args.
    let mut c_args: Vec<CString> = Vec::new();
    c_args.push(CString::new(program).map_err(|_| "bad program path".to_string())?);
    for arg in extra_args {
        c_args.push(CString::new(arg.as_str()).map_err(|_| "bad argument".to_string())?);
    }
    let mut argv: Vec<*const c_char> = c_args.iter().map(|a| a.as_ptr()).collect();
    argv.push(std::ptr::null());

    let pid = unsafe { fork() };
    if pid < 0 {
        return Err(sys_err("fork"));
    }
    if pid == 0 {
        // Child: new session, slave as controlling
        // terminal and as stdin/stdout/stderr, then exec.
        // Only async-signal-safe calls between fork and
        // exec; on any failure exit 127 so the parent
        // reports it instead of hanging.
        unsafe {
            if setsid() < 0 {
                _exit(127);
            }
            if ioctl(slave, TIOCSCTTY, 0 as c_int) != 0 {
                _exit(127);
            }
            if dup2(slave, 0) < 0 || dup2(slave, 1) < 0 || dup2(slave, 2) < 0 {
                _exit(127);
            }
            close(master);
            if slave > 2 {
                close(slave);
            }
            execvp(argv[0], argv.as_ptr());
            _exit(127);
        }
    }
    session.pid = pid;
    // The parent keeps its slave fd open on purpose: it
    // is how tcgetattr observes raw mode and restore.
    // EOF on the master is therefore not used as a
    // signal; child exit is detected with waitpid.

    let termion_mode = extra_args.iter().any(|a| a == "termion");
    let termina_mode = extra_args.iter().any(|a| a == "termina");
    let termwiz_mode = extra_args.iter().any(|a| a == "termwiz");
    let result = drive(
        &mut session,
        lflag_before,
        termion_mode,
        termina_mode,
        termwiz_mode,
    );
    if let Err(message) = &result {
        eprintln!("FAIL {message}");
        eprintln!("---- captured output (escaped) ----");
        eprintln!("{}", escape(&session.out));
        eprintln!("---- end captured output ----");
    }
    result
}

fn drive(
    session: &mut Session,
    lflag_before: u32,
    termion_mode: bool,
    termina_mode: bool,
    termwiz_mode: bool,
) -> Result<(), String> {
    // 1. Initial frame.
    // Termina mouse capture is 1000/1002/1006 with no
    // 1015 (that is the crossterm/termion set), and
    // termwiz is 1003/1006 with no 1015 either, so the
    // shared initial-frame predicate drops 1015 there
    // and the mode blocks below pin their own sets.
    // The termwiz first frame is a repaint: hide +
    // clear + CRLF lines, asserted in its block.
    session.wait_from(0, "initial frame", |chunk| {
        contains(chunk, b"\x1b[?1049h")
            && contains(chunk, b"\x1b[?25l")
            && (termina_mode || termwiz_mode || contains(chunk, b"\x1b[?1015h"))
            && text_contains(chunk, "> Apple", termwiz_mode)
            && text_contains(chunk, "j/k/arrows move, q quit", termwiz_mode)
    })?;
    if termion_mode {
        // Termion MouseTerminal: 1000/1002/1015/1006,
        // never crossterm's extra 1003.
        if !contains(&session.out, b"\x1b[?1006h") {
            return Err("termion mouse 1006 enable missing".to_string());
        }
        if contains(&session.out, b"\x1b[?1003h") {
            return Err("crossterm mouse 1003 present in termion mode".to_string());
        }
        println!("PASS termion mouse capture (1006 present, no 1003)");
    }
    if termina_mode {
        // Termina: mouse 1000/1002/1006 (never
        // crossterm's 1003, never 1015), bracketed
        // paste 2004, focus tracking 1004.
        for seq in [
            &b"\x1b[?1000h"[..],
            &b"\x1b[?1002h"[..],
            &b"\x1b[?1006h"[..],
            &b"\x1b[?2004h"[..],
            &b"\x1b[?1004h"[..],
        ] {
            if !contains(&session.out, seq) {
                return Err(format!(
                    "termina enable sequence missing: {}",
                    escape(seq)
                ));
            }
        }
        if contains(&session.out, b"\x1b[?1003h") {
            return Err("crossterm mouse 1003 present in termina mode".to_string());
        }
        if contains(&session.out, b"\x1b[?1015h") {
            return Err("mouse 1015 present in termina mode".to_string());
        }
        println!(
            "PASS termina capture (1006/2004/1004 present, no 1003, no 1015)"
        );
    }
    if termwiz_mode {
        // Termwiz: raw enable emits paste 2004 and
        // mouse 1003/1006 (never 1000/1002/1015, never
        // focus 1004); first flush repaints with clear.
        for seq in [
            &b"\x1b[?1003h"[..],
            &b"\x1b[?1006h"[..],
            &b"\x1b[?2004h"[..],
            &b"\x1b[2J"[..],
        ] {
            if !contains(&session.out, seq) {
                return Err(format!(
                    "termwiz enable sequence missing: {}",
                    escape(seq)
                ));
            }
        }
        for seq in [
            &b"\x1b[?1000h"[..],
            &b"\x1b[?1002h"[..],
            &b"\x1b[?1015h"[..],
            &b"\x1b[?1004h"[..],
        ] {
            if contains(&session.out, seq) {
                return Err(format!(
                    "unexpected sequence in termwiz mode: {}",
                    escape(seq)
                ));
            }
        }
        println!(
            "PASS termwiz capture (1003/1006/2004 present, no 1000, no 1002, no 1015, no 1004)"
        );
    }
    println!("PASS initial frame (alternate screen, hidden cursor, mouse, > Apple, footer)");

    let lflag_raw = session.slave_lflag()?;
    if lflag_raw & (ICANON | ECHO) != 0 {
        return Err(format!(
            "raw mode not in effect after first frame: c_lflag {lflag_raw:#x} still has ICANON/ECHO"
        ));
    }
    println!("PASS raw mode (ICANON and ECHO cleared)");

    // 2. j moves down.
    let mark = session.mark();
    session.send(b"j")?;
    session.wait_from(mark, "selection on Banana after j", |chunk| {
        text_contains(chunk, "> Banana", termwiz_mode)
    })?;
    println!("PASS j moves selection to Banana");

    // 3. Down arrow moves down.
    let mark = session.mark();
    session.send(b"\x1b[B")?;
    session.wait_from(mark, "selection on Cherry after Down", |chunk| {
        text_contains(chunk, "> Cherry", termwiz_mode)
    })?;
    println!("PASS Down arrow moves selection to Cherry");

    // 4. k moves up.
    let mark = session.mark();
    session.send(b"k")?;
    session.wait_from(mark, "selection on Banana after k", |chunk| {
        text_contains(chunk, "> Banana", termwiz_mode)
    })?;
    println!("PASS k moves selection back to Banana");

    // 5. Up arrow moves up.
    let mark = session.mark();
    session.send(b"\x1b[A")?;
    session.wait_from(mark, "selection on Apple after Up", |chunk| {
        text_contains(chunk, "> Apple", termwiz_mode)
    })?;
    println!("PASS Up arrow moves selection back to Apple");

    // 6. Resize: TIOCSWINSZ on the slave makes the
    // kernel send SIGWINCH to the foreground process
    // group; the demo's reader queues a Resize event
    // and redraws at 60x20, footer on row 20. The demo
    // has no poll-timeout size re-check (Step 8), so
    // this only passes through the SIGWINCH path.
    let mark = session.mark();
    let ws = Winsize {
        ws_row: 20,
        ws_col: 60,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    if unsafe { ioctl(session.slave, TIOCSWINSZ, &ws as *const Winsize) } != 0 {
        return Err(sys_err("ioctl TIOCSWINSZ resize"));
    }
    // The kernel should SIGWINCH the foreground pgrp;
    // send it explicitly too (CI runners may have the
    // demo in a pgrp the tty does not signal), the
    // assertion is the demo's handler + redraw path.
    unsafe { kill(session.pid, SIGWINCH) };
    // Termwiz resize repaints CRLF-separated lines, so
    // there is no row-20 cup: the repaint clear plus
    // the footer as the last line is the assertion.
    session.wait_from(mark, "footer redraw at row 20 after resize", |chunk| {
        if termwiz_mode {
            contains(chunk, b"\x1b[2J")
                && text_contains(chunk, "j/k/arrows move, q quit", true)
        } else {
            contains(chunk, b"\x1b[20;1H")
                && stripped_contains(chunk, "j/k/arrows move, q quit")
        }
    })?;
    println!("PASS resize SIGWINCH redraws footer at row 20 (60x20)");

    // 7. q quits cleanly and restores the terminal.
    let mark = session.mark();
    session.send(b"q")?;
    let code = session.wait_exit()?;
    if code != Some(0) {
        return Err(format!("demo exit code {code:?}, want Some(0)"));
    }
    println!("PASS q exits with status 0");

    let tail = &session.out[mark..];
    if !contains(tail, b"\x1b[?1049l") {
        return Err("leave-alternate-screen sequence missing after q".to_string());
    }
    if !contains(tail, b"\x1b[?25h") {
        return Err("show-cursor sequence missing after q".to_string());
    }
    if termion_mode {
        if !contains(tail, b"\x1b[?1006l") || !contains(tail, b"\x1b[?1000l") {
            return Err("termion mouse disable sequences missing after q".to_string());
        }
        if contains(tail, b"\x1b[?1003l") {
            return Err("crossterm mouse 1003 disable present in termion mode".to_string());
        }
        println!("PASS termion mouse restore (1006l..1000l, no 1003l)");
    }
    if termina_mode {
        // Exact reverse of enter: focus, paste, mouse
        // (1006l..1000l) off before cursor/alternate
        // restore, which the shared checks above pin.
        for seq in [
            &b"\x1b[?1004l"[..],
            &b"\x1b[?2004l"[..],
            &b"\x1b[?1006l"[..],
            &b"\x1b[?1002l"[..],
            &b"\x1b[?1000l"[..],
        ] {
            if !contains(tail, seq) {
                return Err(format!(
                    "termina disable sequence missing after q: {}",
                    escape(seq)
                ));
            }
        }
        if contains(tail, b"\x1b[?1003l") {
            return Err("crossterm mouse 1003 disable present in termina mode".to_string());
        }
        if contains(tail, b"\x1b[?1015l") {
            return Err("mouse 1015 disable present in termina mode".to_string());
        }
        println!(
            "PASS termina restore (1004l, 2004l, 1006l..1000l, no 1003l, no 1015l)"
        );
    }
    if termwiz_mode {
        // Drop sequence: cnorm, paste off, mouse off,
        // modifyOtherKeys off, leave alternate screen.
        for seq in [
            &b"\x1b[?12l"[..],
            &b"\x1b[?25h"[..],
            &b"\x1b[?2004l"[..],
            &b"\x1b[?1006l"[..],
            &b"\x1b[?1003l"[..],
            &b"\x1b[>4;0m"[..],
            &b"\x1b[?1049l"[..],
        ] {
            if !contains(tail, seq) {
                return Err(format!(
                    "termwiz drop sequence missing after q: {}",
                    escape(seq)
                ));
            }
        }
        println!(
            "PASS termwiz restore (cnorm, 2004l, 1006l, 1003l, modifyOtherKeys off, 1049l)"
        );
    }
    println!("PASS restore sequences (show cursor, leave alternate screen)");

    let lflag_after = session.slave_lflag()?;
    if lflag_after & (ICANON | ECHO) != lflag_before & (ICANON | ECHO) {
        return Err(format!(
            "termios not restored: ICANON/ECHO bits before {:#x}, after {:#x}",
            lflag_before & (ICANON | ECHO),
            lflag_after & (ICANON | ECHO)
        ));
    }
    println!("PASS termios restored (ICANON/ECHO bits match pre-spawn)");

    println!("PASS all");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: pty-harness <demo-binary> [extra args...]");
        std::process::exit(2);
    }
    match run(&args[1], &args[2..]) {
        Ok(()) => {}
        Err(_) => std::process::exit(1),
    }
}
