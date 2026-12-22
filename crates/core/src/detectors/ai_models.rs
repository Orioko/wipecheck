use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::finding::Finding;
use crate::model::{Category, Fate};

const CACHES: [(&str, &str); 3] = [
    ("Ollama models", r".ollama\models"),
    ("LM Studio models", r".lmstudio\models"),
    ("Hugging Face cache", r".cache\huggingface"),
];

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let to_finding = |(title, folder): &(&str, &str)| {
        let folder = context.system.home.join(folder);
        let size = measure_folder(&folder, &[]).ok().filter(|size| size.files > 0)?;
        let reason = "Public models can be downloaded again";
        Some(
            Finding::new(Category::Models, *title, &folder, Fate::Redownload, reason)
                .size(Some(size.bytes - size.linked_bytes)),
        )
    };
    CACHES.iter().filter_map(to_finding).collect()
}
