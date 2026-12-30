fn main() {
    println!("(1) 明示的なライフタイム注釈");
    let x = String::from("Rust");
    let y = String::from("borrow checker");
    println!("長い方 = {}", longest(&x, &y));

    println!("(2) ライフタイムの省略");
    let text = String::from("Rust\nLifetimes");
    println!("最初の行 = {}", first_line(&text));

    println!("(3) 参照を持つ構造体");
    let excerpt = Excerpt {
        text: first_line(&text),
    };
    println!("抜粋 = {}", excerpt.text());

    println!("(4) 'static");
    let literal: &'static str = "Rust";
    let limit: &'static u32 = &LIMIT;
    println!("文字列リテラル = {literal}");
    println!("static 変数の値 = {limit}");
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn text(&self) -> &str {
        self.text
    }
}

static LIMIT: u32 = 100;
