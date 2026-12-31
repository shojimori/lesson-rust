use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn main() {
    println!("(1) move と join");
    let text = String::from("Rust");
    let handle = thread::spawn(move || text.len());
    let len = handle.join().unwrap();
    println!("長さ = {len} バイト");

    println!("(2) チャネルによる集約");
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for word in ["Rust", "日本", "code"] {
        let sender = tx.clone();
        handles.push(thread::spawn(move || {
            let message = String::from(word);
            sender.send(message).unwrap();
        }));
    }
    drop(tx);
    let mut words: Vec<String> = rx.into_iter().collect();
    for handle in handles {
        handle.join().unwrap();
    }
    words.sort();
    let total: usize = words.iter().map(String::len).sum();
    println!("受信した単語 = {words:?}");
    println!("合計 = {total} バイト");

    println!("(3) Arc と Mutex による共有カウンタ");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut count = shared.lock().unwrap();
                *count += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let result = *counter.lock().unwrap();
    println!("最終値 = {result}");

    println!("(4) thread::scope と可変借用");
    let mut values = [1, 2, 3, 4];
    let (left, right) = values.split_at_mut(2);
    thread::scope(|s| {
        s.spawn(|| {
            for value in left {
                *value *= 2;
            }
        });
        s.spawn(|| {
            for value in right {
                *value *= 3;
            }
        });
    });
    println!("更新後 = {values:?}");
}
