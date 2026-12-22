//! Package detection, portable settings, and restarting after configuration changes.

use std::path::{Path, PathBuf};
use std::process::Command;

const AFTER_FLAG: &str = "--after=";

pub fn build_version() -> String {
    option_env!("YTM_VERSION")
        .filter(|v| !v.is_empty())
        .unwrap_or(env!("CARGO_PKG_VERSION"))
        .to_owned()
}

pub fn installed() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    if cfg!(target_os = "macos") {
        return bundle_of(&exe).is_some() && portable_dir().is_none();
    }
    if appimage() {
        return true;
    }
    let marker = if cfg!(windows) {
        "unins000.exe"
    } else {
        "install.txt"
    };
    exe.parent().is_some_and(|d| d.join(marker).exists())
}

pub fn appimage() -> bool {
    static APPIMAGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *APPIMAGE.get_or_init(|| {
        cfg!(target_os = "linux")
            && std::env::current_exe()
                .ok()
                .and_then(|e| Some(e.parent()?.join("appimage.txt").exists()))
                .unwrap_or(false)
    })
}

pub fn flatpak() -> bool {
    static FLATPAK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FLATPAK.get_or_init(|| {
        cfg!(target_os = "linux")
            && in_flatpak(
                Path::new("/.flatpak-info"),
                std::env::var_os("YTM_UPDATE_FLATPAK").is_some(),
            )
    })
}

fn in_flatpak(info: &Path, pretend: bool) -> bool {
    pretend || info.is_file()
}

/// The macOS application bundle that contains this executable.
pub(crate) fn bundle_of(exe: &Path) -> Option<&Path> {
    exe.ancestors()
        .nth(3)
        .filter(|a| a.extension().is_some_and(|x| x == "app"))
}

pub fn portable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if let Some(app) = bundle_of(&exe) {
        // Opened without being moved out of quarantine, macOS runs the app from a
        // random read-only copy; there's no folder beside it to keep data in.
        if app.to_string_lossy().contains("/AppTranslocation/") {
            return None;
        }
        if !app.join("Contents/Resources/portable.txt").exists() {
            return None;
        }
        return app.parent().map(Path::to_path_buf);
    }
    let dir = exe.parent()?.to_path_buf();
    dir.join("portable.txt").exists().then_some(dir)
}

/// A relaunch (`--after=<pid>`) waits for the copy that started it to exit, so the two
/// never run at once. Before anything else, even the single-instance handoff.
pub fn wait_for_predecessor() {
    let pid = std::env::args_os()
        .skip(1)
        .find_map(|a| a.to_str()?.strip_prefix(AFTER_FLAG)?.parse().ok());
    if let Some(pid) = pid {
        wait_for_exit(pid);
    }
}

/// Start `exe` once this process has exited: it waits for this one
/// ([`wait_for_predecessor`]), so this process can take as long as it needs to close.
pub fn start_after_exit(exe: &Path) -> bool {
    start_after_exit_with_args(exe, &[])
}

/// Start again with extra arguments, after this process exits.
pub fn start_after_exit_with_args(exe: &Path, args: &[&str]) -> bool {
    let after = format!("{AFTER_FLAG}{}", std::process::id());
    #[cfg(target_os = "macos")]
    if let Some(app) = bundle_of(exe) {
        // Through Launch Services; `-n` starts a new copy while this one is still up.
        return spawn(
            Command::new("open")
                .arg("-n")
                .arg(app)
                .arg("--args")
                .arg(&after)
                .args(args),
        );
    }
    spawn(Command::new(exe).arg(after).args(args))
}

/// Wait for process `pid` to exit, however long it takes: going ahead early would run
/// two copies at once (or hand off to one that's closing).
#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
    use windows::Win32::System::Threading::{
        GetCurrentProcess, GetProcessTimes, INFINITE, OpenProcess,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    // SAFETY: out-params of the right types, and a handle opened, waited on and closed
    // here. One that can't be opened belongs to a process that has already exited.
    unsafe {
        let started = |h: HANDLE| {
            let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
            let _ = GetProcessTimes(h, &mut created, &mut exited, &mut kernel, &mut user);
            (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime)
        };
        if let Ok(h) = OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        ) {
            // One started after this process has the id only because ours has exited.
            if started(h) <= started(GetCurrentProcess()) {
                let _ = WaitForSingleObject(h, INFINITE);
            }
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(unix)]
fn wait_for_exit(pid: u32) {
    // Started straight from it (always, but for `open` on macOS), this process is its
    // child until it exits: as a zombie it would still answer `kill`. Through `open`,
    // it's gone once `kill` can't find it.
    let child = cfg!(not(target_os = "macos")) || std::os::unix::process::parent_id() == pid;
    // SAFETY: signal 0 only checks that the process exists.
    let alive = || {
        if child {
            std::os::unix::process::parent_id() == pid
        } else {
            unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
        }
    };
    while alive() {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Start a program that outlives this process; false if it couldn't be.
fn spawn(cmd: &mut Command) -> bool {
    cmd.stdin(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Its own process group, so it isn't taken down with this one.
        cmd.process_group(0);
    }
    cmd.spawn()
        .inspect_err(|e| {
            log::warn!(
                "update: couldn't start {}: {e}",
                cmd.get_program().display()
            )
        })
        .is_ok()
}
