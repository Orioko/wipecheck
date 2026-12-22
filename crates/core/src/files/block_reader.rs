use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, ErrorKind, Read};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER;
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_NO_BUFFERING;

use crate::wide::to_verbatim;

pub const CHUNK: usize = 1 << 20;
/// Without the memory of Windows in between, a drive takes only whole blocks at addresses that fit them.
pub const BLOCK: usize = 4096;

/// Reads a file in whole blocks. A file that grows in the meantime is read to its old end.
pub struct BlockReader {
    file: File,
    memory: Vec<u8>,
    /// Where the blocks start in the memory.
    start: usize,
    size: usize,
    /// The part of the blocks that nobody has taken yet.
    taken: usize,
    filled: usize,
    left: u64,
}

impl BlockReader {
    pub fn new(file: File) -> io::Result<Self> {
        let left = file.metadata()?.len();
        let size = (left.clamp(1, CHUNK as u64) as usize).next_multiple_of(BLOCK);
        let memory = vec![0; size + BLOCK];
        let start = memory.as_ptr().align_offset(BLOCK);
        Ok(Self { file, memory, start, size, taken: 0, filled: 0, left })
    }
}

impl BufRead for BlockReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.taken == self.filled && self.left > 0 {
            let count = self.file.read(&mut self.memory[self.start..self.start + self.size])?;
            if count == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            (self.taken, self.filled) = (0, count);
            self.left = self.left.saturating_sub(count as u64);
        }
        Ok(&self.memory[self.start + self.taken..self.start + self.filled])
    }

    fn consume(&mut self, count: usize) {
        self.taken = (self.taken + count).min(self.filled);
    }
}

impl Read for BlockReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.fill_buf()?.read(buffer)?;
        self.consume(count);
        Ok(count)
    }
}

/// Reads what the drive has, not what Windows still remembers from writing it.
pub fn open_on_drive(file: &Path) -> io::Result<BlockReader> {
    let path = to_verbatim(file);
    let open = |flags| {
        let mut reader = BlockReader::new(OpenOptions::new().read(true).custom_flags(flags).open(&path)?)?;
        reader.fill_buf()?;
        Ok(reader)
    };
    open(FILE_FLAG_NO_BUFFERING).or_else(|error: io::Error| {
        /* Some network and virtual drives cannot do without the memory. */
        let is_unsupported = error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32);
        if is_unsupported { open(0) } else { Err(error) }
    })
}
