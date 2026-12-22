//! Counts rows in a database of another program with the SQLite that is a part of Windows.

use std::ffi::{CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr;

const OK: c_int = 0;
const ROW: c_int = 100;
const READ_ONLY: c_int = 0x1;
const NAME_IS_ADDRESS: c_int = 0x40;

#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "system" {
    fn sqlite3_open_v2(name: *const c_char, database: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(database: *mut c_void) -> c_int;
    fn sqlite3_prepare_v2(
        database: *mut c_void,
        query: *const c_char,
        length: c_int,
        statement: *mut *mut c_void,
        rest: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_step(statement: *mut c_void) -> c_int;
    fn sqlite3_column_int64(statement: *mut c_void, column: c_int) -> i64;
    fn sqlite3_finalize(statement: *mut c_void) -> c_int;
}

struct Database(*mut c_void);

impl Database {
    fn open(name: &str, flags: c_int) -> Option<Self> {
        let name = CString::new(name).ok()?;
        let mut handle = ptr::null_mut();
        // SAFETY: `name` ends with a zero and `handle` outlives the call. A failed call also gives a handle to close.
        let code = unsafe { sqlite3_open_v2(name.as_ptr(), &mut handle, flags, ptr::null()) };
        let database = Self(handle);
        (code == OK).then_some(database)
    }

    /// The first number of the first row.
    fn read_number(&self, query: &str) -> Option<i64> {
        let query = CString::new(query).ok()?;
        let mut statement = ptr::null_mut();
        // SAFETY: the database is open, `query` ends with a zero, and the statement is released before the database.
        unsafe {
            sqlite3_prepare_v2(self.0, query.as_ptr(), -1, &mut statement, ptr::null_mut());
            let number = (sqlite3_step(statement) == ROW).then(|| sqlite3_column_int64(statement, 0));
            sqlite3_finalize(statement);
            number
        }
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        // SAFETY: the handle comes from `sqlite3_open_v2`, and closing a null handle does nothing.
        unsafe { sqlite3_close(self.0) };
    }
}

/// `immutable` reads the file as it is, so a program that has it open is not disturbed and nothing is written.
fn address_of(file: &Path) -> String {
    let path = file.to_string_lossy().replace('%', "%25").replace('?', "%3f").replace('#', "%23").replace('\\', "/");
    format!("file:///{path}?immutable=1")
}

/// Runs a query such as `SELECT count(*) FROM ...`. There is no answer if the file is not a database that it fits.
pub fn count_rows(file: &Path, query: &str) -> Option<u64> {
    let database = Database::open(&address_of(file), READ_ONLY | NAME_IS_ADDRESS)?;
    database.read_number(query)?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    const CREATE: c_int = 0x2 | 0x4;
    const QUERY: &str = "SELECT count(*) FROM logins WHERE never = 0";

    #[test]
    fn rows_are_counted_without_changing_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("50% #1.db");
        let database = Database::open(&file.to_string_lossy(), CREATE).unwrap();
        database.read_number("CREATE TABLE logins (never INTEGER)");
        database.read_number("INSERT INTO logins VALUES (0), (0), (1)");
        drop(database);
        assert_eq!(count_rows(&file, QUERY), Some(2));
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_file_that_is_no_database_has_no_answer() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Login Data");
        fs::write(&file, "not a database, but long enough to look like one").unwrap();
        assert_eq!(count_rows(&file, QUERY), None);
        assert_eq!(count_rows(&folder.path().join("missing"), QUERY), None);
    }
}
