fn main() {
    println!("(1) iter と iter_mut による借用走査");
    let mut words = vec![String::from("Rust"), String::from("日本")];
    let total: usize = words.iter().map(String::len).sum();
    println!("合計 = {total} バイト");
    println!("集計後 = {words:?}");
    for word in words.iter_mut() {
        word.push('!');
    }
    println!("更新後 = {words:?}");

    println!("(2) into_iter と所有権の移動");
    let mut iter = words.into_iter();
    let first = iter.next();
    let rest: Vec<String> = iter.collect();
    if let Some(word) = first {
        println!("先頭 = {word}");
    }
    println!("残り = {rest:?}");

    println!("(3) アダプタとコンシューマ");
    let squares = (1..=4).filter(|&n| n % 2 == 0).map(|n| {
        println!("二乗する値 = {n}");
        n * n
    });
    println!("チェーンを構築した");
    let result: Vec<i32> = squares.collect();
    println!("偶数の二乗 = {result:?}");

    println!("(4) クロージャの捕捉");
    let text = String::from("Rust");
    let byte_len = || text.len();
    println!("長さ = {} バイト", byte_len());

    let mut count = 0;
    let mut increment = || count += 1;
    increment();
    increment();
    println!("呼び出し回数 = {count}");

    let take_text = move || text;
    let owned = take_text();
    println!("取り出した文字列 = {owned}");
}
