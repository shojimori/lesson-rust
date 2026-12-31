use std::error::Error;
use std::fmt;
use std::io::{self, Read};
use std::num::ParseIntError;

fn main() {
    println!("(1) Result と match");
    for text in ["42", "abc"] {
        match text.parse::<u16>() {
            Ok(value) => println!("{text} の変換結果 = {value}"),
            Err(error) => println!("{text} の変換に失敗 = {error}"),
        }
    }

    println!("(2) ? による伝播");
    match sum("12", "30") {
        Ok(value) => println!("合計 = {value}"),
        Err(error) => println!("変換に失敗 = {error}"),
    }

    println!("(3) 自前エラー型と From");
    for input in [b"\xff".as_slice(), b"abc".as_slice()] {
        match read_number(input) {
            Ok(value) => println!("値 = {value}"),
            Err(InputError::Io(error)) => println!("読み込みに失敗 = {:?}", error.kind()),
            Err(InputError::Parse(error)) => println!("変換に失敗 = {error}"),
        }
    }

    println!("(4) 回復と末端処理");
    let retries = read_number(b"abc".as_slice()).unwrap_or(3);
    println!("再試行回数 = {retries}");
    match read_number(b"abc".as_slice()) {
        Ok(port) => println!("ポート番号 = {port}"),
        Err(error) => println!("ポート番号の指定に失敗 = {error}"),
    }
}

fn sum(left: &str, right: &str) -> Result<u32, ParseIntError> {
    let a = left.parse::<u16>()?;
    let b = right.parse::<u16>()?;
    Ok(u32::from(a) + u32::from(b))
}

fn read_number(mut input: impl Read) -> Result<u16, InputError> {
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    Ok(text.trim().parse()?)
}

#[derive(Debug)]
enum InputError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for InputError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ParseIntError> for InputError {
    fn from(error: ParseIntError) -> Self {
        Self::Parse(error)
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "読み込みに失敗 ({error})"),
            Self::Parse(error) => write!(f, "整数への変換に失敗 ({error})"),
        }
    }
}

impl Error for InputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Parse(error) => Some(error),
        }
    }
}
