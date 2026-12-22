use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::probe::list_files;
use crate::finding::Finding;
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
    let title = match files.iter().filter(|file| is_private_key(file)).count() {
        0 => return Vec::new(),
        1 => "SSH key".to_owned(),
        count => format!("{count} SSH keys"),
    };
    let reason = "Servers and Git hosts that trust this key will lock you out";
    vec![
        Finding::new(Category::Secrets, title, &folder, Fate::Lost, reason)
            .size(measure_folder(&folder, &[]).ok().map(|size| size.bytes))
            .sensitive(true)
            .copy_folder(&folder, Vec::new()),
    ]
}
