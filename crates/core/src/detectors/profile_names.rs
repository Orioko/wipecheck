use crate::files::paths::base_name;
use crate::finding::Finding;

/// One profile needs no name. Several get theirs, and profiles with the same name also get the name of their folder.
pub fn name_profiles(app: &str, profiles: Vec<(String, Finding)>) -> Vec<Finding> {
    if profiles.len() == 1 {
        return profiles.into_iter().map(|(_, finding)| finding).collect();
    }
    let names: Vec<_> = profiles.iter().map(|(name, _)| name.clone()).collect();
    let to_titled = |(name, finding): (String, Finding)| {
        let is_unique = names.iter().filter(|other| **other == name).count() == 1;
        let folder = base_name(finding.item.path.as_ref());
        let title = if is_unique { format!("{app} ({name})") } else { format!("{app} ({name}, {folder})") };
        finding.title(title).private_title()
    };
    profiles.into_iter().map(to_titled).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::message::Message;
    use crate::model::{Category, Fate};

    fn titles(names: &[&str]) -> Vec<String> {
        let to_profile = |(index, name): (usize, &&str)| {
            let folder = format!("Profile {index}");
            let reason = Message::BrowserSignedIn;
            (
                (*name).to_owned(),
                Finding::new(Category::Browsers, "Chrome".to_owned(), Path::new(&folder), Fate::Cloud, reason),
            )
        };
        let findings = name_profiles("Chrome", names.iter().enumerate().map(to_profile).collect());
        findings.iter().map(|finding| finding.item.title.to_string()).collect()
    }

    #[test]
    fn only_several_profiles_need_names() {
        assert_eq!(titles(&["Work"]), ["Chrome"]);
        assert_eq!(titles(&["Work", "Home"]), ["Chrome (Work)", "Chrome (Home)"]);
        assert_eq!(titles(&["Work", "Work"]), ["Chrome (Work, Profile 0)", "Chrome (Work, Profile 1)"]);
    }
}
