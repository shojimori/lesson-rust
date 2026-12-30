fn main() {
    println!("(1) Copy、ムーブ、clone");
    let x = 42_i32;
    let y = x;
    println!("x = {x}, y = {y}");
    let original = String::from("Rust");
    let moved = original;
    let cloned = moved.clone();
    println!("moved = {moved}, cloned = {cloned}");

    println!("(2) 関数を跨ぐ所有権の移動");
    let message = String::from("所有権");
    let returned = return_string(message);
    println!("returned = {returned}");

    println!("(3) 不変借用");
    let mut text = String::from("Rust");
    println!("長さ = {} バイト", byte_len(&text));

    println!("(4) 可変借用");
    let shared = &text;
    println!("追記前 = {shared}");
    append_suffix(&mut text);
    println!("追記後 = {text}");

    println!("(5) スライス");
    println!("最初の単語 = {}", first_word(&text));
    let numbers = [10, 20, 30, 40];
    let middle = &numbers[1..3];
    println!("部分配列の合計 = {}", middle.iter().sum::<i32>());
}

fn return_string(value: String) -> String {
    value
}

fn byte_len(value: &String) -> usize {
    value.len()
}

fn append_suffix(value: &mut String) {
    value.push_str(" language");
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
