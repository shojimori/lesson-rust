use std::future::{poll_fn, Future};
use std::pin::{pin, Pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

fn main() {
    println!("(1) async fn と block_on");
    let text = String::from("Rust");
    let future = byte_len(text);
    let len = block_on(future);
    println!("長さ = {len} バイト");

    println!("(2) 二つの Future の並行実行");
    let left = delayed_value(20, 10);
    let right = delayed_value(10, 32);
    let (a, b) = block_on(join(left, right));
    println!("左 = {a}, 右 = {b}");
    println!("合計 = {}", a + b);

    println!("(3) await を跨ぐ借用");
    let mut text = String::from("Rust と 非同期");
    let count = block_on(word_count(&text));
    text.push('!');
    println!("単語数 = {count}");
    println!("追記後 = {text}");
}

async fn byte_len(text: String) -> usize {
    text.len()
}

struct ThreadWake(thread::Thread);

impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

struct Delay {
    state: Arc<Mutex<State>>,
}

struct State {
    done: bool,
    waker: Option<Waker>,
}

impl Delay {
    fn new(millis: u64) -> Self {
        let state = Arc::new(Mutex::new(State {
            done: false,
            waker: None,
        }));
        let shared = Arc::clone(&state);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(millis));
            let waker = {
                let mut state = shared.lock().unwrap();
                state.done = true;
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        Self { state }
    }
}

impl Future for Delay {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.state.lock().unwrap();
        if state.done {
            Poll::Ready(())
        } else {
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

async fn delayed_value(millis: u64, value: i32) -> i32 {
    Delay::new(millis).await;
    value
}

async fn join(left: impl Future<Output = i32>, right: impl Future<Output = i32>) -> (i32, i32) {
    let mut left = pin!(left);
    let mut right = pin!(right);
    let mut a = None;
    let mut b = None;
    poll_fn(|cx| {
        if a.is_none() {
            if let Poll::Ready(value) = left.as_mut().poll(cx) {
                a = Some(value);
            }
        }
        if b.is_none() {
            if let Poll::Ready(value) = right.as_mut().poll(cx) {
                b = Some(value);
            }
        }
        match (a, b) {
            (Some(x), Some(y)) => Poll::Ready((x, y)),
            _ => Poll::Pending,
        }
    })
    .await
}

async fn word_count(text: &str) -> usize {
    Delay::new(10).await;
    text.split_whitespace().count()
}
