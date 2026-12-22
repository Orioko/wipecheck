use std::path::Path;

use crate::finding::Finding;
use crate::git::trust;
use crate::message::Message;

/// Git refuses to read a repository that another Windows account created. The next scan reads it.
pub fn trust_repo(finding: &Finding) {
    if finding.item.manual_step == Some(Message::TrustRepoHint) {
        trust(Path::new(&finding.item.path));
    }
}
