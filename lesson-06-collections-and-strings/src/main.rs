use std::collections::HashMap;

fn main() {
    println!("(1) Vec の所有と走査");
    let mut words = Vec::new();
    for text in ["Rust", "日本", "Rust"] {
        let word = String::from(text);
        words.push(word);
    }
    let total: usize = words.iter().map(String::len).sum();
    println!("合計 = {total} バイト");
    println!("集計後 = {words:?}");
    println!("get(3) = {:?}", words.get(3));

    println!("(2) HashMap とエントリ API");
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in words {
        *counts.entry(word).or_insert(0) += 1;
    }
    for key in ["Rust", "日本"] {
        if let Some(count) = counts.get(key) {
            println!("{key} = {count} 回");
        }
    }

    println!("(3) String と &str");
    let mut name = String::from("Rust");
    let message = greeting(&name);
    name.push_str(" 入門");
    println!("挨拶 = {message}");
    println!("追記後 = {name}");

    println!("(4) UTF-8 と文字境界");
    let text = "A日本";
    println!("バイト数 = {}", text.len());
    println!("文字数 = {}", text.chars().count());
    for ch in text.chars() {
        println!("文字 = {ch}");
    }
    for (offset, ch) in text.char_indices() {
        println!("バイト位置 {offset} = {ch}");
    }
    println!("範囲 1..4 = {}", &text[1..4]);
}

fn greeting(name: &str) -> String {
    let mut message = String::from("こんにちは、");
    message.push_str(name);
    message
}
