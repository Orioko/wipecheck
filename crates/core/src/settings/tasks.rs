use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;

use windows::Win32::Foundation::E_ACCESSDENIED;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::TaskScheduler::{
    IRegisteredTask, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Result};

use super::document::ReadSettings;
use crate::files::probe::list_files;

/// Tasks of Windows itself. A new Windows has them again.
const OF_WINDOWS: &str = r"\Microsoft";
const BYTE_ORDER_MARK: [u8; 2] = [0xff, 0xfe];

/// Where the scheduled tasks are.
#[derive(Clone, Debug)]
pub enum Tasks {
    Windows,
    /// One file for every task, for tests and demos.
    Folder(PathBuf),
}

/// Tasks of the user by their paths. The content is nothing if it could not be read.
type Found = BTreeMap<String, io::Result<Vec<u8>>>;

/// The scheduler writes who has made a task, as `PC\user` or `DOMAIN\user`, and the PC can have got another name since.
/// Programs leave their own name or none.
fn is_own(author: &str, user: &str) -> bool {
    let name = author.rsplit('\\').next().unwrap_or_default();
    !user.is_empty() && name.to_lowercase() == user.to_lowercase()
}

/// A task that not even Windows can read tells no author, so it does not count as one of the user.
fn is_own_task(task: &IRegisteredTask, user: &str) -> bool {
    let mut author = BSTR::new();
    // SAFETY: COM is ready on this thread, and the pointer outlives the call.
    let read = unsafe {
        task.Definition().and_then(|definition| definition.RegistrationInfo()).and_then(|info| info.Author(&mut author))
    };
    read.is_ok() && is_own(&author.to_string(), user)
}

/// In the form that the scheduler takes back.
fn read_task(task: &IRegisteredTask) -> io::Result<Vec<u8>> {
    // SAFETY: COM is ready on this thread.
    let text = unsafe { task.Xml()? };
    Ok(BYTE_ORDER_MARK.into_iter().chain(text.iter().flat_map(|unit| unit.to_le_bytes())).collect())
}

fn read_folder(folder: &ITaskFolder, user: &str, found: &mut Found) -> Result<()> {
    // SAFETY: COM is ready on this thread. The collections count from one.
    unsafe {
        let tasks = folder.GetTasks(TASK_ENUM_HIDDEN.0)?;
        for index in 1..=tasks.Count()? {
            let task = tasks.get_Item(&VARIANT::from(index))?;
            if is_own_task(&task, user) {
                found.insert(task.Path()?.to_string(), read_task(&task));
            }
        }
        let folders = folder.GetFolders(0)?;
        for index in 1..=folders.Count()? {
            let inner = folders.get_Item(&VARIANT::from(index))?;
            let path = inner.Path()?;
            if path == OF_WINDOWS {
                continue;
            }
            match read_folder(&inner, user, found) {
                /* A folder that only the administrator can open holds no tasks of the user. */
                Err(error) if error.code() != E_ACCESSDENIED => {
                    found.insert(path.to_string(), Err(error.into()));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn read_scheduler() -> Result<Found> {
    let user = env::var("USERNAME").unwrap_or_default();
    let mut found = Found::new();
    // SAFETY: every successful start of COM is paired with an end on the same thread, after the last object is gone.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let mut read = || {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let nobody = VARIANT::default();
            service.Connect(&nobody, &nobody, &nobody, &nobody)?;
            read_folder(&service.GetFolder(&BSTR::from("\\"))?, &user, &mut found)
        };
        let result = read();
        CoUninitialize();
        result?;
    }
    Ok(found)
}

fn read_files(folder: &Path) -> Found {
    let read = |file: PathBuf| Some((file.file_stem()?.to_string_lossy().into_owned(), fs::read(&file)));
    list_files(folder).into_iter().filter_map(read).collect()
}

impl Tasks {
    pub fn read(&self) -> io::Result<ReadSettings> {
        let found = match self {
            /* COM wants a thread with its own settings, so it does not get one of the callers. */
            Self::Windows => thread::spawn(read_scheduler).join().map_err(|_| io::ErrorKind::Other)??,
            Self::Folder(folder) => read_files(folder),
        };
        let mut tasks = ReadSettings::default();
        for (path, content) in found {
            tasks.add(&path.replace('\\', " "), content);
        }
        Ok(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scheduler_answers() {
        let tasks = Tasks::Windows.read().unwrap();
        assert!(tasks.documents.iter().all(|task| task.content.starts_with(&BYTE_ORDER_MARK)));
    }

    #[test]
    fn own_tasks_have_the_user_as_their_author() {
        for author in ["Anna", r"PC\anna", r"DOMAIN\Anna"] {
            assert!(is_own(author, "anna"), "{author}");
        }
        for (author, user) in [("Microsoft Corporation", "anna"), ("", "anna"), ("", ""), (r"anna\updater", "anna")] {
            assert!(!is_own(author, user), "{author}");
        }
    }
}
