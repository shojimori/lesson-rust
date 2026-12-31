fn main() {
    println!("(1) トレイトの定義と実装");
    let article = Article {
        title: String::from("所有権と借用"),
    };
    let note = Note {
        text: String::from("会議は午後"),
    };
    println!("{}", article.summarize());
    println!("{}", note.summarize());

    println!("(2) ジェネリック関数とトレイト境界");
    let numbers = [34, 50, 25, 100, 65];
    let letters = ['y', 'm', 'a', 'q'];
    if let Some(value) = largest(&numbers) {
        println!("整数の最大値 = {value}");
    }
    if let Some(value) = largest(&letters) {
        println!("文字の最大値 = {value}");
    }

    println!("(3) derive と標準トレイト");
    let cloned = article.clone();
    println!("元の記事 = {article:?}");
    println!("複製した記事 = {cloned:?}");
    println!("等しい = {}", article == cloned);

    println!("(4) impl Trait と dyn Trait");
    let item = make_summary();
    println!("{}", item.summarize());
    print_summary(&article);
    print_summary(&note);
}

trait Summary {
    fn title(&self) -> &str;

    fn summarize(&self) -> String {
        format!("「{}」", self.title())
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Article {
    title: String,
}

impl Summary for Article {
    fn title(&self) -> &str {
        &self.title
    }
}

struct Note {
    text: String,
}

impl Summary for Note {
    fn title(&self) -> &str {
        &self.text
    }

    fn summarize(&self) -> String {
        format!("メモ = {}", self.title())
    }
}

fn largest<T: PartialOrd>(values: &[T]) -> Option<&T> {
    let (mut best, rest) = values.split_first()?;
    for value in rest {
        if value > best {
            best = value;
        }
    }
    Some(best)
}

fn make_summary() -> impl Summary {
    Article {
        title: String::from("ライフタイム"),
    }
}

fn print_summary(item: &dyn Summary) {
    println!("{}", item.summarize());
}
