use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::windows::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PAUSE: Duration = Duration::from_millis(100);

/// A console program that opens no console window and waits for no input.
pub fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    command
}

fn read_all(pipe: Option<impl Read>) -> Vec<u8> {
    let mut content = Vec::new();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_end(&mut content);
    }
    content
}

/// Ends the program early when `is_over` says so. It must not go on when nobody waits for it.
pub fn run_until(command: &mut Command, is_over: &dyn Fn() -> bool) -> io::Result<Output> {
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    thread::scope(|scope| {
        /* A full pipe would stop the program for ever. */
        let stdout = scope.spawn(|| read_all(stdout));
        let stderr = scope.spawn(|| read_all(stderr));
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if is_over() {
                child.kill()?;
                break child.wait()?;
            }
            thread::sleep(PAUSE);
        };
        Ok(Output { status, stdout: stdout.join().unwrap_or_default(), stderr: stderr.join().unwrap_or_default() })
    })
}
