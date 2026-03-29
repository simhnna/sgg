use std::io::Write;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

struct SpinnerState {
    spinner_idx: usize,
    current: usize,
    total: usize,
    path: String,
    width: usize,
}

pub struct Progress {
    lines_mode: bool,
    current: usize,
    total: usize,
    width: usize,
    shared: Arc<Mutex<SpinnerState>>,
    active: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Progress {
    pub fn new(total: usize, lines_mode: bool) -> Self {
        let width = if total == 0 { 1 } else { total.to_string().len() };
        let shared = Arc::new(Mutex::new(SpinnerState {
            spinner_idx: 0,
            current: 0,
            total,
            path: String::new(),
            width,
        }));
        let active = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));

        let handle = if !lines_mode {
            let shared2 = shared.clone();
            let active2 = active.clone();
            let done2 = done.clone();
            Some(thread::spawn(move || {
                loop {
                    if done2.load(Ordering::Relaxed) {
                        break;
                    }
                    if active2.load(Ordering::Relaxed) {
                        let mut s = shared2.lock().unwrap();
                        let spinner = SPINNER[s.spinner_idx % SPINNER.len()];
                        s.spinner_idx += 1;
                        let line = format!("\r{} {:>width$}/{} processing {}\x1b[K",
                            spinner, s.current, s.total, s.path, width = s.width);
                        drop(s);
                        print!("{}", line);
                        std::io::stdout().flush().unwrap();
                    }
                    thread::sleep(Duration::from_millis(80));
                }
            }))
        } else {
            None
        };

        Progress { lines_mode, current: 0, total, width, shared, active, done, handle }
    }

    pub fn start(&mut self, path: &str) {
        self.current += 1;
        if !self.lines_mode {
            let mut s = self.shared.lock().unwrap();
            s.current = self.current;
            s.path = path.to_string();
            drop(s);
            self.active.store(true, Ordering::Relaxed);
        }
    }

    pub fn stop(&mut self, path: &str) {
        if self.lines_mode {
            println!("{:>width$}/{} processing {}", self.current, self.total, path, width = self.width);
        } else {
            self.active.store(false, Ordering::Relaxed);
        }
    }

    pub fn status(&mut self, msg: &str) {
        if self.lines_mode {
            println!("{:>width$}/{} {}", self.current, self.total, msg, width = self.width);
        } else {
            let mut s = self.shared.lock().unwrap();
            s.path = msg.to_string();
            drop(s);
            self.active.store(true, Ordering::Relaxed);
        }
    }

    pub fn clear_status(&mut self) {
        if !self.lines_mode {
            self.active.store(false, Ordering::Relaxed);
        }
    }

    pub fn finish(&mut self) {
        if !self.lines_mode {
            self.active.store(false, Ordering::Relaxed);
            self.done.store(true, Ordering::Relaxed);
            if let Some(handle) = self.handle.take() {
                handle.join().unwrap();
            }
            println!();
        }
    }
}
