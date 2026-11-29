//! Cheap performance counters, shown on the Settings page: UI frames per second, CPU time
//! per thread (UI / watcher / everything else) and the cost of the periodic refreshes.

use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId, GetThreadTimes, OpenThread};

fn filetime(f: &FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

/// CPU time (ms) used so far by every thread of this process: thread id -> ms.
fn thread_cpu_ms() -> HashMap<u32, f64> {
    let mut out = HashMap::new();
    unsafe {
        let me = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e: THREADENTRY32 = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut ok = Thread32First(snap, &mut e);
        while ok != 0 {
            if e.th32OwnerProcessID == me {
                let h = OpenThread(0x0800, 0, e.th32ThreadID); // THREAD_QUERY_LIMITED_INFORMATION
                if !h.is_null() {
                    let mut created: FILETIME = std::mem::zeroed();
                    let mut exited: FILETIME = std::mem::zeroed();
                    let mut kernel: FILETIME = std::mem::zeroed();
                    let mut user: FILETIME = std::mem::zeroed();
                    if GetThreadTimes(h, &mut created, &mut exited, &mut kernel, &mut user) != 0 {
                        out.insert(e.th32ThreadID, (filetime(&kernel) + filetime(&user)) as f64 / 10_000.0);
                    }
                    CloseHandle(h);
                }
            }
            ok = Thread32Next(snap, &mut e);
        }
        CloseHandle(snap);
    }
    out
}

pub struct Diag {
    window_start: Instant,
    frames: u32,
    busy: Duration,
    longest: Duration,
    main_tid: u32,
    last_threads: HashMap<u32, f64>,

    /// UI frames per second over the last 5 s window
    pub fps: f32,
    pub avg_ms: f32,
    pub max_ms: f32,
    /// CPU in percent of ONE core (100 = one core fully busy)
    pub cpu_main: f32,
    pub cpu_watcher: f32,
    pub cpu_other: f32,
    /// the busiest other thread: (thread id, percent)
    pub busiest_other: Option<(u32, f32)>,
    /// cost of the last periodic refreshes, ms
    pub summaries_ms: f32,
    pub conns_ms: f32,
}

impl Diag {
    /// Must be created on the UI thread.
    pub fn new() -> Self {
        Self {
            window_start: Instant::now(),
            frames: 0,
            busy: Duration::ZERO,
            longest: Duration::ZERO,
            main_tid: unsafe { GetCurrentThreadId() },
            last_threads: thread_cpu_ms(),
            fps: 0.0,
            avg_ms: 0.0,
            max_ms: 0.0,
            cpu_main: 0.0,
            cpu_watcher: 0.0,
            cpu_other: 0.0,
            busiest_other: None,
            summaries_ms: 0.0,
            conns_ms: 0.0,
        }
    }

    /// Called once per UI frame with the time the frame took.
    pub fn record(&mut self, frame: Duration) {
        self.frames += 1;
        self.busy += frame;
        self.longest = self.longest.max(frame);

        let elapsed = self.window_start.elapsed();
        if elapsed < Duration::from_secs(5) {
            return;
        }
        let secs = elapsed.as_secs_f32();
        self.fps = self.frames as f32 / secs;
        self.avg_ms = self.busy.as_secs_f32() * 1000.0 / self.frames.max(1) as f32;
        self.max_ms = self.longest.as_secs_f32() * 1000.0;

        // CPU per thread: difference of the thread times since the last window
        let now = thread_cpu_ms();
        let watcher_tid = crate::watcher::TID.load(std::sync::atomic::Ordering::Relaxed);
        let (mut main, mut watcher, mut other) = (0.0_f32, 0.0_f32, 0.0_f32);
        let mut busiest: Option<(u32, f32)> = None;
        for (tid, ms) in &now {
            let before = self.last_threads.get(tid).copied().unwrap_or(0.0);
            let pct = ((ms - before) / (secs as f64 * 1000.0) * 100.0).max(0.0) as f32;
            if *tid == self.main_tid {
                main += pct;
            } else if *tid == watcher_tid {
                watcher += pct;
            } else {
                other += pct;
                if busiest.map(|(_, p)| pct > p).unwrap_or(pct > 0.0) {
                    busiest = Some((*tid, pct));
                }
            }
        }
        self.cpu_main = main;
        self.cpu_watcher = watcher;
        self.cpu_other = other;
        self.busiest_other = busiest;
        self.last_threads = now;

        self.window_start = Instant::now();
        self.frames = 0;
        self.busy = Duration::ZERO;
        self.longest = Duration::ZERO;
    }
}

/// Milliseconds since `t`.
pub fn ms(t: Instant) -> f32 {
    t.elapsed().as_secs_f32() * 1000.0
}
