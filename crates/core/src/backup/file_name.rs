const FORBIDDEN_CHARACTERS: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

pub fn to_file_name(title: &str) -> String {
    title.replace(FORBIDDEN_CHARACTERS, "").trim().to_owned()
}
