use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

const CACHES: [(&str, &str); 3] =
    [("Ollama", r".ollama\models"), ("LM Studio", r".lmstudio\models"), ("Hugging Face", r".cache\huggingface")];

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let to_finding = |(app, folder): &(&'static str, &str)| {
        let folder = context.system.home.join(folder);
        let size = measure_folder(&folder, &[]).ok().filter(|size| size.files > 0)?;
        let title = Message::AppModels { app: (*app).into() };
        Some(
            Finding::new(Category::Models, title, &folder, Fate::Redownload, Message::PublicModels)
                .size(Some(size.bytes - size.linked_bytes)),
        )
    };
    CACHES.iter().filter_map(to_finding).collect()
}
