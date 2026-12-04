// SPDX-License-Identifier: MIT OR Apache-2.0
//! The petter's hands on the phone. Everything it needs at the end - the kernel log, the sysrq trigger - is
//! opened once at the start and held: after the init hands over with switch_root, a process the ramdisk started
//! is left in the emptied ramdisk (no /proc, no reboot applet; research
//! walleye-petter-is-stranded-after-switch-root), and a held handle still reaches what its path no longer does.
//! Nothing here may block or end the process before the restart is tried: no write to a terminal once the
//! kernel log is open, no read without a bound.

use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const KERNEL_LOG: &str = "/dev/kmsg";
const SYSRQ_TRIGGER: &str = "/proc/sysrq-trigger";

pub struct Phone {
    watchdog_at: PathBuf,
    watchdog: Option<File>,
    kernel_log: Option<File>,
    sysrq_trigger: Option<File>,
}

impl Phone {
    /// Open the kernel log, the sysrq trigger and the watchdog. One that does not open is said and done
    /// without: the deadline still runs, and a restart is still tried by reboot(2).
    pub fn open(watchdog_at: PathBuf) -> Phone {
        let mut phone = Phone {
            watchdog_at,
            watchdog: None,
            kernel_log: write_only(Path::new(KERNEL_LOG)).ok(),
            sysrq_trigger: None,
        };
        match write_only(Path::new(SYSRQ_TRIGGER)) {
            Ok(file) => phone.sysrq_trigger = Some(file),
            Err(e) => phone.say(&format!(
                "no sysrq trigger at {SYSRQ_TRIGGER}: {e} - the fall back is reboot(2) alone"
            )),
        }
        if let Err(e) = phone.watchdog_opened() {
            phone.say(&format!(
                "no watchdog at {} yet: {e} - the deadline runs without it, the open is tried again every beat",
                phone.watchdog_at.display()
            ));
        }
        phone
    }

    /// One line on the kernel log (a warning, so the console shows it); on stderr only when there is no kernel
    /// log, and never minding whether stderr took it.
    pub fn say(&mut self, line: &str) {
        match &mut self.kernel_log {
            Some(log) => drop(log.write_all(format!("<4>walleye-petter: {line}\n").as_bytes())),
            None => drop(writeln!(std::io::stderr(), "walleye-petter: {line}")),
        }
    }

    /// Any write is a pet (Documentation/watchdog/watchdog-api.rst); never the letter V, which would disarm it.
    /// A watchdog another process still held at the start (EBUSY) is opened as soon as it is free.
    pub fn pet(&mut self) {
        if self.watchdog.is_none() && self.watchdog_opened().is_ok() {
            self.say("the watchdog is open now");
        }
        if let Some(watchdog) = &mut self.watchdog {
            let _ = watchdog.write_all(b"\n");
        }
    }

    fn watchdog_opened(&mut self) -> std::io::Result<()> {
        self.watchdog = Some(write_only(&self.watchdog_at)?);
        Ok(())
    }

    /// Whole seconds since boot, suspend counted: the clock /proc/uptime shows, read without /proc. None when
    /// the kernel does not give it.
    pub fn uptime_s(&self) -> Option<u64> {
        let mut t = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: clock_gettime writes one timespec through a valid pointer.
        let rc = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
        if rc == 0 {
            u64::try_from(t.tv_sec).ok()
        } else {
            None
        }
    }

    /// Restart the phone through the held sysrq trigger: s (the kernel's own sync, which does not wait on a
    /// stuck filesystem), a second for it, then b - the composed images' way back, with no device shutdown,
    /// which hangs with ipa bound (research walleye-modem-way-back-slow-read-reboot-f-hangs-with-ipa). Then
    /// reboot(2). Returning means neither restarted it: the caller ends, the watchdog is no longer petted and
    /// bites.
    pub fn fall_back(&mut self) {
        if let Some(trigger) = &mut self.sysrq_trigger {
            let _ = trigger.write_all(b"s");
            std::thread::sleep(std::time::Duration::from_secs(1));
            let _ = trigger.write_all(b"b");
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        self.say("sysrq b did not restart the phone: reboot(2)");
        // SAFETY: reboot(RB_AUTOBOOT) takes no pointers.
        unsafe { libc::reboot(libc::RB_AUTOBOOT) };
    }
}

fn write_only(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
}

/// Whether the petter still stands in the ramdisk or has entered the pushed root.
pub enum Standing {
    Ramdisk { root: PathBuf },
    Root,
}

impl Standing {
    /// Enter the root as soon as it is mounted: chroot into it, so that after switch_root moves it to `/` the
    /// lease is read where the root's own shell writes it. The install mounts the root long before it enters it
    /// (the push and the unpack lie between), so a beat's delay is enough; a petter that did miss it stays in
    /// the ramdisk, takes no lease of the root and falls back at the window's end by its held handles. The
    /// entered root is held by this process until the restart: the mount cannot be taken away under it.
    pub fn entered_once_mounted(self) -> Result<Standing, (Standing, std::io::Error)> {
        let Standing::Ramdisk { root } = self else {
            return Ok(self);
        };
        if !is_a_mount(&root) {
            return Ok(Standing::Ramdisk { root });
        }
        // the folder first, the root last: when the second fails nothing has changed but where relative paths start
        match std::env::set_current_dir(&root).and_then(|()| std::os::unix::fs::chroot(".")) {
            Ok(()) => Ok(Standing::Root),
            Err(e) => Err((Standing::Ramdisk { root }, e)),
        }
    }
}

fn is_a_mount(folder: &Path) -> bool {
    match (
        std::fs::metadata(folder),
        std::fs::metadata(folder.join("..")),
    ) {
        (Ok(inside), Ok(above)) => inside.is_dir() && inside.dev() != above.dev(),
        _ => false,
    }
}

/// The furthest a lease's text is read: a deadline has at most 20 digits.
const LEASE_READ: u64 = 32;

/// The lease's two places. The host writes one path with whatever shell it has: over telnet that is the
/// ramdisk's file, over ssh the root's. The petter enters the root while the install still talks to the
/// ramdisk, so it keeps the ramdisk's folder by a handle and reads both until the ramdisk is gone.
pub struct LeaseFiles {
    path: PathBuf,
    ramdisk_folder: Option<File>,
}

impl LeaseFiles {
    /// Make the lease's folder and keep it: called once, in the ramdisk, before anything is entered.
    pub fn at(path: PathBuf) -> LeaseFiles {
        let ramdisk_folder = path.parent().and_then(|folder| {
            std::fs::create_dir_all(folder).ok()?;
            File::open(folder).ok()
        });
        LeaseFiles {
            path,
            ramdisk_folder,
        }
    }

    /// What each place says now, the ramdisk's first; none where it cannot be read.
    pub fn texts(&self) -> [Option<String>; 2] {
        let here = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.path)
            .ok();
        [
            self.in_the_ramdisk().and_then(bounded),
            here.and_then(bounded),
        ]
    }

    fn in_the_ramdisk(&self) -> Option<File> {
        let name = CString::new(self.path.file_name()?.as_bytes()).ok()?;
        let folder = self.ramdisk_folder.as_ref()?;
        // SAFETY: openat reads a valid C string and returns a new descriptor or -1; the folder's handle is open.
        let fd = unsafe {
            libc::openat(
                folder.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDONLY | libc::O_NONBLOCK | libc::O_CLOEXEC,
            )
        };
        // SAFETY: a descriptor openat just returned is owned by no one else.
        (fd >= 0).then(|| unsafe { File::from_raw_fd(fd) })
    }
}

fn bounded(file: File) -> Option<String> {
    let mut text = Vec::new();
    file.take(LEASE_READ).read_to_end(&mut text).ok()?;
    Some(String::from_utf8_lossy(&text).into_owned())
}
