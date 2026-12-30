fn main() {
    println!("(1) struct とメソッド");
    let outer = Rectangle::new(8, 6);
    let inner = Rectangle::new(4, 3);
    println!("面積 = {}", outer.area());
    println!("内包できる = {}", outer.can_hold(&inner));

    println!("(2) enum と match");
    let messages = [Message::Quit, Message::Write(String::from("Rust"))];
    for message in messages {
        let label = match &message {
            Message::Quit => "終了",
            Message::Write(text) => text.as_str(),
        };
        println!("{label}");
    }

    println!("(3) Option<T>");
    let values = [10, 20, 30];
    for index in [1, 3] {
        match values.get(index) {
            Some(value) => println!("添字 {index} の値 = {value}"),
            None => println!("添字 {index} に値はない"),
        }
    }

    println!("(4) while let");
    let mut stack = vec![1, 2, 3];
    while let Some(value) = stack.pop() {
        println!("取り出した値 = {value}");
    }
}

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    fn can_hold(&self, other: &Self) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

enum Message {
    Quit,
    Write(String),
}
