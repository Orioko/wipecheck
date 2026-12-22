pub fn plural(count: u64, one: &str) -> String {
    plural_as(count, one, &format!("{one}s"))
}

pub fn plural_as(count: u64, one: &str, many: &str) -> String {
    format!("{} {}", group_digits(count), if count == 1 { one } else { many })
}

fn group_digits(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_naturally() {
        assert_eq!(plural(1, "file"), "1 file");
        assert_eq!(plural(97_006, "file"), "97,006 files");
        assert_eq!(plural_as(2, "stash", "stashes"), "2 stashes");
        assert_eq!(plural(1_000_000, "file"), "1,000,000 files");
    }
}
