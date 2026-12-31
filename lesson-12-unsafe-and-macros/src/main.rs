use std::slice;

fn replace(value: &mut i32, next: i32) -> i32 {
    let ptr = value as *mut i32;
    // SAFETY: 排他的に借りた初期化済みの値を、借用中にこのポインタだけで読み書きする。
    unsafe {
        let old = *ptr;
        *ptr = next;
        old
    }
}

fn split_mut<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();
    assert!(mid <= len);
    let ptr = values.as_mut_ptr();
    // SAFETY: 元の可変スライスの範囲を 0..mid と mid..len に分ける。
    // 両者は重ならず、どちらの借用も元の借用を越えない。
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

macro_rules! define_scales {
    ($($name:ident => $factor:expr),+ $(,)?) => {
        $(
            fn $name(value: i32) -> i32 {
                value * $factor
            }
        )+
    };
}

define_scales!(double => 2, triple => 3);

fn main() {
    println!("(1) 生ポインタを介した読み書き");
    let mut value = 10;
    let old = replace(&mut value, 42);
    println!("変更前 = {old}, 変更後 = {value}");

    println!("(2) 可変スライスの分割");
    let mut values = [1, 2, 3, 4];
    let (left, right) = split_mut(&mut values, 2);
    left[1] = 20;
    right[0] = 30;
    println!("左 = {left:?}, 右 = {right:?}");
    println!("更新後 = {values:?}");

    println!("(3) マクロによる関数の生成");
    println!("2 倍 = {}, 3 倍 = {}", double(7), triple(7));
}
