use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    println!("(1) Box による再帰型");
    let tail = Box::new(List::Cons(2, Box::new(List::Nil)));
    let list = List::Cons(1, tail);
    let mut current = &list;
    while let List::Cons(value, next) = current {
        println!("要素 = {value}");
        current = next;
    }

    println!("(2) Rc による共有所有");
    let label = Rc::new(String::from("Rust"));
    println!("strong count = {}", Rc::strong_count(&label));
    {
        let other = Rc::clone(&label);
        println!("strong count = {}", Rc::strong_count(&label));
        println!("共有した文字列 = {}", other.as_str());
    }
    println!("strong count = {}", Rc::strong_count(&label));

    println!("(3) Rc と RefCell による共有と変更");
    let count = Rc::new(RefCell::new(10));
    let writer = Rc::clone(&count);
    println!("変更前 = {}", *count.borrow());
    let mut value = writer.borrow_mut();
    *value += 5;
    std::mem::drop(value);
    println!("変更後 = {}", *count.borrow());

    println!("(4) Deref と Drop");
    let text = Box::new(String::from("Rust"));
    println!("先頭が R = {}", text.starts_with('R'));
    print_text(&text);

    {
        let _first = DropLog("first");
        let early = DropLog("early");
        let _last = DropLog("last");
        std::mem::drop(early);
        println!("ブロックを抜ける");
    }
}

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn print_text(text: &str) {
    println!("借りた文字列 = {text}");
}

struct DropLog(&'static str);

impl Drop for DropLog {
    fn drop(&mut self) {
        println!("drop: {}", self.0);
    }
}
