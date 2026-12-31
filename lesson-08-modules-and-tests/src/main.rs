use lesson_08_modules_and_tests::{word_count, Rectangle};

fn main() {
    println!("(1) 長方形の面積と周長");
    let rect = Rectangle::new(8, 6);
    println!("面積 = {}", rect.area());
    println!("周長 = {}", rect.perimeter());

    println!("(2) 空白で区切った単語の計数");
    let text = "Rust  と\nテスト";
    println!("単語数 = {}", word_count(text));
}
