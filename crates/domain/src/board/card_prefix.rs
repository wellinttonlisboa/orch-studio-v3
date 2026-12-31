//! Project prefix of short card ids.

/// Two letters of the project name, or two letters of one word, in uppercase.
#[must_use]
pub fn card_prefix_of(project_name: &str) -> String {
    let words: Vec<&str> = project_name
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let letters: String = match words.as_slice() {
        [] => "CS".to_owned(),
        [one] => one.chars().filter(char::is_ascii_alphabetic).take(2).collect(),
        [first, second, ..] => first
            .chars()
            .filter(char::is_ascii_alphabetic)
            .take(1)
            .chain(second.chars().filter(char::is_ascii_alphabetic).take(1))
            .collect(),
    };
    let upper = letters.to_ascii_uppercase();
    if upper.is_empty() { "CS".to_owned() } else { upper }
}

#[cfg(test)]
mod tests {
    use super::card_prefix_of;

    #[test]
    fn takes_initials_of_two_words() {
        assert_eq!(card_prefix_of("sansys-pay"), "SP");
        assert_eq!(card_prefix_of("Demo"), "DE");
        assert_eq!(card_prefix_of(""), "CS");
    }
}
