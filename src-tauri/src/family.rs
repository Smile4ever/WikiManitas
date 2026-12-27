//! A program that the app starts, together with everything that program starts itself.
//! `kill_on_drop` only ends the first one: behind a script such as `claude.cmd` the real program would go on and use up your limit.
use std::io::Result;
use tokio::process::{Child, Command};

/// Ends all of them when it disappears, unless the program was ready by itself.
pub(crate) struct Family {
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
    #[cfg(unix)]
    group: Option<i32>,
}

/// Starts the program. Keep the family until the program is ready, and then call `ready`.
pub(crate) fn start(c: &mut Command) -> Result<(Child, Family)> {
    c.kill_on_drop(true);
    #[cfg(unix)]
    c.process_group(0);
    let child = c.spawn()?;
    let family = Family::of(&child);
    Ok((child, family))
}

#[cfg(windows)]
impl Family {
    /// Without a job, for example because the system refuses it, `kill_on_drop` still ends the program itself.
    fn of(child: &Child) -> Self {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows::Win32::{Foundation::HANDLE, System::JobObjects as jobs};
        let job = unsafe { jobs::CreateJobObjectW(None, windows::core::PCWSTR::null()) }
            .ok()
            // The job is ours alone, so this closes it once.
            .map(|h| unsafe { OwnedHandle::from_raw_handle(h.0) })
            .filter(|job| {
                let Some(program) = child.raw_handle() else {
                    return false;
                };
                limit(job, jobs::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)
                    && unsafe {
                        jobs::AssignProcessToJobObject(HANDLE(job.as_raw_handle()), HANDLE(program))
                    }
                    .is_ok()
            });
        Self { job }
    }
    /// What the program left running on purpose may stay.
    pub fn ready(self) {
        if let Some(job) = &self.job {
            limit(job, Default::default());
        }
    }
}
#[cfg(windows)]
fn limit(
    job: &std::os::windows::io::OwnedHandle,
    flags: windows::Win32::System::JobObjects::JOB_OBJECT_LIMIT,
) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::{Foundation::HANDLE, System::JobObjects as jobs};
    let mut all = jobs::JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    all.BasicLimitInformation.LimitFlags = flags;
    unsafe {
        jobs::SetInformationJobObject(
            HANDLE(job.as_raw_handle()),
            jobs::JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&all).cast(),
            std::mem::size_of_val(&all) as u32,
        )
    }
    .is_ok()
}

#[cfg(unix)]
impl Family {
    fn of(child: &Child) -> Self {
        Self {
            group: child.id().and_then(|id| i32::try_from(id).ok()),
        }
    }
    /// What the program left running on purpose may stay.
    pub fn ready(mut self) {
        self.group = None;
    }
}
#[cfg(unix)]
impl Drop for Family {
    fn drop(&mut self) {
        if let Some(group) = self.group {
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
    }
}

#[cfg(all(test, desktop))]
mod tests {
    use std::{process::Stdio, time::Duration};
    use tokio::{io::AsyncReadExt, process::Command};

    /// A shell that starts another program, which keeps the output open as long as it lives.
    fn shell(windows: &str, unix: &str) -> Command {
        #[cfg(windows)]
        let c = {
            let _ = unix;
            let mut c = Command::new("cmd.exe");
            c.raw_arg(format!("/d /c {windows}"));
            c.creation_flags(0x0800_0000);
            c
        };
        #[cfg(not(windows))]
        let c = {
            let _ = windows;
            let mut c = Command::new("sh");
            c.args(["-c", unix]);
            c
        };
        let mut c = c;
        c.stdin(Stdio::null()).stdout(Stdio::piped());
        c
    }

    #[tokio::test]
    async fn ends_what_the_program_started() {
        let mut c = shell("ping -n 60 127.0.0.1", "echo on; sleep 60; echo off");
        let (mut child, family) = super::start(&mut c).unwrap();
        let mut out = child.stdout.take().unwrap();
        // Once there is output, the second program runs.
        assert!(out.read(&mut [0; 1]).await.unwrap() > 0);
        drop((child, family));
        let mut rest = vec![];
        let rest = tokio::time::timeout(Duration::from_secs(10), out.read_to_end(&mut rest));
        assert!(rest.await.is_ok(), "the second program still runs");
    }
    #[tokio::test]
    async fn leaves_what_stays_on_purpose() {
        let mut c = shell(
            "start /b cmd /d /c \"ping -n 3 127.0.0.1 >nul & echo late\"",
            "(sleep 2; echo late) &",
        );
        let (mut child, family) = super::start(&mut c).unwrap();
        let mut out = child.stdout.take().unwrap();
        child.wait().await.unwrap();
        family.ready();
        drop(child);
        let mut said = String::new();
        out.read_to_string(&mut said).await.unwrap();
        assert!(said.contains("late"), "{said:?}");
    }
}
