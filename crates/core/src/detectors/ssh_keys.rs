use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::probe::list_files;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

const HEADER_BYTES: u64 = 64;

fn is_private_key(file: &Path) -> bool {
    let mut header = Vec::new();
    let was_read = File::open(file).and_then(|file| file.take(HEADER_BYTES).read_to_end(&mut header));
    was_read.is_ok() && String::from_utf8_lossy(&header).contains("PRIVATE KEY")
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let folder = context.system.home.join(".ssh");
    let files = list_files(&folder);
    let count = files.iter().filter(|file| is_private_key(file)).count() as u64;
    if count == 0 {
        return Vec::new();
    }
    vec![
        Finding::new(Category::Secrets, Message::SshKeys { count }, &folder, Fate::Lost, Message::SshKeysOpenServers)
            .size(measure_folder(&folder, &[]).ok().map(|size| size.bytes))
            .sensitive(true)
            .copy_folder(&folder, Vec::new()),
    ]
}
