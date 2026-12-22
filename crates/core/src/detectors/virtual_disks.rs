use crate::context::ScanContext;
use crate::files::probe::file_size;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::system::NamedPath;

fn wsl_finding(distro: &NamedPath) -> Finding {
    let disk = distro.path.join("ext4.vhdx");
    Finding::new(Category::Virtual, format!("WSL: {}", distro.name), &disk, Fate::Lost, Message::WslDisk)
        .manual_step(Some(Message::WslExportHint { name: distro.name.clone() }))
        .size(Some(file_size(&disk)))
}

fn docker_finding(context: &ScanContext) -> Option<Finding> {
    let disk = context.system.local.join(r"Docker\wsl\disk\docker_data.vhdx");
    let bytes = file_size(&disk);
    (bytes > 0).then(|| {
        Finding::new(Category::Virtual, Message::DockerVolumes, &disk, Fate::Lost, Message::DockerDisk)
            .manual_step(Some(Message::DockerExportHint))
            .size(Some(bytes))
    })
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let is_linux = |distro: &&NamedPath| !distro.name.to_lowercase().starts_with("docker-desktop");
    let distros = context.system.wsl_distros.iter().filter(is_linux).map(wsl_finding);
    distros.chain(docker_finding(context)).collect()
}
