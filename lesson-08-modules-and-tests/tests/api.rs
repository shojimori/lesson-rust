use lesson_08_modules_and_tests::{word_count, Rectangle};

#[test]
fn measurements_are_independent_of_side_order() {
    for rect in [Rectangle::new(8, 6), Rectangle::new(6, 8)] {
        assert_eq!(rect.area(), 48);
        assert_eq!(rect.perimeter(), 28);
    }
}

#[test]
fn counts_words_separated_by_unicode_whitespace() {
    assert_eq!(word_count("  Rust\u{3000}言語\t\n入門 "), 3);
}
