/// Unicode の空白で区切った空でない部分を単語として数える。
///
/// ```
/// use lesson_08_modules_and_tests::word_count;
///
/// assert_eq!(word_count("Rust  と\nテスト"), 3);
/// ```
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::word_count;

    #[test]
    fn no_words_in_empty_or_blank_text() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count(" \t\n"), 0);
    }
}
