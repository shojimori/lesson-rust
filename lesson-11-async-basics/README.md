# Lesson 11: 非同期入門

## この課の狙い

前課では `thread::spawn(move || text.len())` で文字列を別のスレッドへ移し、`join` でバイト数を受け取った。今度は `let future = byte_len(text);` と書く。この文の直後には、既に `text` から所有権が移っているが、まだ長さを求めていない。遅延した計算を一つの値として所有するとはどういうことか。計算を中断したときにその値の中に何が残るかを追い、どこまで借用が必要か、別のスレッドで再開できるかを判断する。

## 非同期処理

### Future と poll

`std::future::Future` の定義から、実装側が与える関連型とメソッドを抜き出す。

```rust
trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

`Output` は計算が完了したときに取り出す値の型である。`poll` は Future 自身を排他的に借り、今進められるところまで計算を進める。呼び出し側は Future の所有権を保持したまま、戻り値で次の処理を決める。

- `Poll::Ready(value)` なら計算が完了し、結果が呼び出し側に渡る。完了した Future を再び `poll` するとパニックになることもある。
- `Poll::Pending` なら今回は結果を渡せない。Future は再び進めるようになったときに呼び出し側へ通知が届くようにしてから戻る。呼び出し側は同じ Future を後で再び `poll` する。

`Context` はこの呼び出しで使うタスクの情報を渡す。`cx.waker()` で得る `&Waker` を複製すれば、`poll` から戻った後にも `wake()` を呼べる。通知が要求するのは、そのタスクをもう一度 `poll` する機会である。一度の通知で結果が得られる保証はなく、複数の通知が一度の `poll` にまとまることもある。通知先を保存する実装では、次の呼び出しで別の `Waker` が渡される可能性があるため、最新のものに更新する。

### async と await

`async fn byte_len(text: String) -> usize` の呼び出しで何を受け取るかは、次の形で考えられる。

```rust
fn byte_len(text: String) -> impl Future<Output = usize> {
    async move { text.len() }
}
```

`async fn` も `async` ブロックも、それぞれ固有の匿名の Future 型を生成する。関数の呼び出し時に引数の評価と受け渡しが済み、関数本体の実行は最初の `poll` で始まる。一度も `poll` せずにこの Future をドロップすれば、所有している `String` はドロップされ、`len` は一度も呼ばれない。`async` ブロックの捕捉方法は Lesson 07 のクロージャと同様に本体での使い方から決まり、`async move` なら値で捕捉する。

コンパイラは非同期の本体を状態機械に変換する。`child.await` で子の Future を `poll` し、`Ready(value)` なら `value` を式の値として同じ呼び出しの中で先へ進む。`Pending` なら親も `Pending` を返す。次に親が `poll` されると、待っていた同じ子の `poll` から再開する。

`src/main.rs` の `delayed_value` を Lesson 03 の列挙型になぞらえると、各状態で必要なフィールドは次のようになる。

| 状態 | 保持する値 | 次の操作 |
| --- | --- | --- |
| 未実行 | 引数の `millis` と `value` | `Delay` を作り、最初の `poll` を呼ぶ。 |
| `Delay` の完了待ち | 作成済みの `Delay` と `value` | 同じ `Delay` を再び `poll` する。 |
| 完了 | `value` は呼び出し側に渡した後 | Future をドロップできる。 |

待ち時間を指定する `millis` は `Delay` を作れば用が済む。一方、`value` は待ち終えた後で返すため、中断中も必要になる。このように各 `.await` の時点で生きている値が状態機械のフィールドになる。再開後に読む値のほか、後でドロップする責任が残っている値も含む。表は必要な情報を示したもので、実際のメモリ配置は固定されていない。

前課の OS スレッドでは、実行中の処理が自ら制御を返さなくても OS が別のスレッドに切り替えられる（プリエンプティブなスケジューリング）。一つのスレッドで複数の Future を進める場合、切り替えは協調的である。`async fn` の本体が途中で制御を譲るのは `.await` で待ちが生じたときだけである。すぐに完了する処理をループで何度 `.await` しても、その間に同じスレッドで別のタスクを実行できるとは限らない。

### block_on の実装

`block_on<F: Future>(future: F) -> F::Output` は一つの Future を所有し、完了まで駆動する最小のエグゼキュータである。

1. `ThreadWake` は呼び出し元のスレッドのハンドルを持つ。`std::task::Wake` の `wake(self: Arc<Self>)` でそのスレッドに `unpark()` を呼ぶ。`Waker::from` でこの実装を使う `Waker` を作り、`Context::from_waker` に貸す。
2. `pin!(future)` でローカルに Future を固定する。ループの各回で `as_mut()` からその回の `poll` に渡す可変参照を固定した形で借り直す。
3. `Ready(value)` なら結果を返す。`Pending` なら `thread::park()` で現在のスレッドを待機させ、戻ったら同じ Future を調べ直す。

`Pending` を受け取ってから `park` に入るまでに通知が来たらどうなるか。`unpark` は対象スレッドに一つ分のトークンを残せる。先に届いていれば `park` はそれを消費してすぐに戻る。逆に通知なしで `park` が戻ることもあるので、完了を判断するのは毎回の `poll` である。この例では同じスレッドのトークンを他の待機処理と共用しない。

### Pin と Unpin

`async` ブロックの中でローカルの配列を作り、その一部を借りて待ちの後にも使う場合を考える。

```rust
let future = async {
    let bytes = [1_u8, 2, 3];
    let tail = &bytes[1..];
    Delay::new(10).await;
    tail[0]
};
```

中断中の状態機械が配列とその配列を指すスライスをともに持てば、自己参照になる。ここで状態機械全体を別の場所へムーブすると、配列の位置が変わり、スライス内のポインタが古い位置を指したままになる。

`Pin<&mut T>` は指し先を固定して排他的に借りる。固定を必要とする `T` については、固定してからドロップされるまでその場所から値を移さないという保証を、個々の `poll` の借用が終わった後も維持する。`Pin` で包んだポインタ自体は移せる。`poll` がこの形のレシーバを要求するので、初回の `poll` で内部に参照が生じても、次回まで同じ位置を保てる。

`T: Unpin` は、型の安全性がこの固定に依存しないことを表す。この場合は `Pin<&mut T>` から安全に `&mut T` を取り出せる。`block_on` が要求するのは `F: Future` だけで、`Unpin` を実装しない匿名の Future も受け取れる。

### ランタイムの役割

標準ライブラリは `Future` と通知の共通のインターフェースを提供する。スレッドを何本使うか、どの OS の I/O 通知機構を使うかは実行環境によって異なる。こうした方針を一つに固定せずに済むよう、汎用の非同期ランタイムは標準ライブラリに含まれていない。

- エグゼキュータは実行可能なタスクを選び、その Future を `poll` する。
- リアクタはソケットが読み取り可能になったことなどを OS から受け取り、待っているタスクの `Waker` に通知する。
- タイマは期限を管理し、時刻が来たら対応するタスクに通知する。

[Tokio の `#[tokio::main]`](https://tokio.rs/tokio/tutorial/hello-tokio) は概念的には、同期の `main` でランタイムを構築し、本体を包んだ Future をそのランタイムの `block_on` に渡す。この課の `block_on` には複数のタスクを公平に選ぶ仕組みも I/O リアクタもない。タイマの代わりに `Delay` ごとにスレッドを一本使う。待ちの数に応じてスレッドも増えるため、多数の待ちをまとめて管理する用途には向かない。

### Send と async

あるスレッドが `Pending` を受け取った後、別のスレッドが同じタスクを引き受けて再開するなら、中断中の状態を含む Future に `Send` が必要になる。たとえばヒープに固定した Future なら、格納位置を保ったまま所有ハンドルを別のスレッドへ渡せる。位置を保つという `Pin` の保証と、移譲先のスレッドで使えるという `Send` の保証は独立である。

コンパイラは未実行の状態に入る引数や捕捉値と、各 `.await` を跨いで保持し得る値の型を調べる。待っている子の Future も対象になる。`&T` を保持するなら前課の `T: Sync` が必要で、`Rc<T>` が一か所でも残れば Future は `Send` を満たさない。逆に、本体の中で作った `Rc<T>` が一回の `poll` の中だけで生まれて破棄されれば、その値をスレッド間で渡す機会はない。

この課の `block_on` は呼び出し元だけで `poll` するため、`F: Send` も `F: 'static` も要求しない。別スレッドから通知できることと、別スレッドで計算の続きを実行できることは別の条件である。

## コードの読み解き

`src/main.rs` は一つの `main` から三つの例を順に実行する。`println!` はすべて `main` で呼ぶ。

1. `byte_len(text)` が返した Future を `block_on` にムーブする。本体に待ちがないため、最初の `poll` で所有している文字列を借りて長さを求め、`Ready(4)` を返す。前課の `JoinHandle` を手放しても起動済みのスレッドは動き続けるが、この `future` を `block_on` に渡す前に手放せば計算は始まらない。
2. `join(left, right)` は二つの Future を所有する。外側の `block_on` が駆動するのはこの `join` 一つである。`poll_fn` はクロージャを `poll` のたびに呼ぶ Future を作る。クロージャは左、右の順で未完了の子を一度ずつ `poll` する。左が `Pending` でも同じ回に右を進めるので、二つの待ちが重なり得る。`left.await` の後に `right.await` と書いた場合は、左の完了まで右のタイマさえ作られない。
3. `word_count(&text)` の Future が受け取るのは `&str` で、`String` は `main` が所有する。`Delay` を待った後で単語に分けるため、待ちの間も入力の借用が必要になる。結果の `usize` には参照が残らず、`block_on` が戻った後は同じ文字列を可変借用して追記できる。待機用のスレッドにはこの文字列への参照は渡らない。

二つ目の例で右が先に完了した場合を追う。右の `Delay` が `Ready(())` を返すと、`delayed_value` が保持していた 32 が `b` に `Some(32)` として入る。左が未完了なら `join` はこの 32 を保持して中断する。次回は右を `poll` せず、左から 10 が得られれば `(10, 32)` を返す。左が先でも、同じ回で両方の完了を観測しても、組の各位置は引数の順で決まる。

二つ目と三つ目の例で、`Delay::new` は通常の関数なので、呼ばれた時点で待機用のスレッドを起動する。`Delay` とスレッドは `Arc<Mutex<State>>` で完了フラグと通知先を共有する。ここで `done` の検査と `waker` の登録を同じロックの下で行う理由は、次の二通りを考えると分かる。

- `poll` が先にロックを取れば、未完了のときに通知先を登録してからロックを解放する。待機用のスレッドは `done` を更新し、`take()` で通知先を取り出し、ロックを解放してから `wake()` を呼ぶ。
- 待機用のスレッドが先に完了を記録すれば、登録された通知先がなくても、次の `poll` が `done` を読んで直ちに `Ready(())` を返す。

検査と登録の間にロックを解放すると、未完了と読んだ直後に相手が完了し、通知先がないまま終了できてしまう。その後で通知先を登録して `Pending` を返しても、もう起こす者がいない。前課で扱った、個々の読み書きは排他的でも処理の順序によって結果が変わる例である。

## コンパイルエラーの読み解き

### E0597 — ローカル変数を借りた Future の持ち出し

```rust
fn main() {
    let future = {
        let text = String::from("Rust");
        async { text.len() }
    };
    let len = block_on(future);
    println!("{len}");
}
```

```text
error[E0597]: `text` does not live long enough
```

この例は `src/main.rs` と同じ `block_on` を使う。`len` の呼び出しには不変借用で足りるため、内側のブロックの末尾式が返す Future は `text` を借りる。借用チェッカは、外側でその Future を使う前に `text` がドロップされることを検出する。結果の型が `usize` でも、それを求める時点まで文字列が必要である。`async move { text.len() }` とすれば、作成時に `String` の所有権が Future へ移り、外側で駆動できる。

### E0277 — Rc を保持する Future のスレッド間移譲

```rust
use std::future::{poll_fn, Future};
use std::rc::Rc;

fn require_send<F: Future + Send>(_: F) {}

fn main() {
    let text = Rc::new(String::from("Rust"));
    let mut wait = Box::pin(async { Delay::new(10).await });
    let future = poll_fn(move |cx| {
        wait.as_mut().poll(cx).map(|()| text.len())
    });
    require_send(future);
}
```

```text
error[E0277]: `Rc<String>` cannot be sent between threads safely
```

この例の `Delay` は `src/main.rs` と同じものである。`poll_fn` が所有するクロージャは、待ちを行う子の Future と `Rc<String>` を値で捕捉する。`Poll::map` は `Pending` なら何も変換せず、`Ready(())` のときだけ長さを求める。子が `.await` で中断している間も、親の Future は次の呼び出しに使うハンドルを保持する。前課の `thread::spawn` と同じく、非アトミックな参照カウントを持つ `Rc<String>` がクロージャに含まれるため、それを所有する Future も `Send` を満たせない。

同じ制約は、次のように本体の中で初めて `Rc` を作る場合にも効く。`require_send` に渡す時点ではまだハンドルが一つも存在しない。それでもコンパイラは中断時に取り得る状態まで検査する。

```rust
require_send(async {
    let text = Rc::new(String::from("Rust"));
    Delay::new(10).await;
    text.len()
});
```

このように直接 `async` ブロックを渡す形では、[Tokio の診断例](https://tokio.rs/tokio/tutorial/spawning) のように、見出しが番号を伴わない `error: future cannot be sent between threads safely` になることもある。

## 実行方法

`make` と Rust ツールチェーンが使える環境で、このディレクトリから実行する。

| コマンド | 呼び出すコマンド | 動作 |
| --- | --- | --- |
| `make` または `make run` | `cargo run` | 必要に応じてビルドし、実行ファイルを起動する。既定のターゲットは `run`。 |
| `make build` | `cargo build` | ビルド成果物を生成する。 |
| `make clean` | `cargo clean` | 既定では `target/` に置かれたビルド成果物を削除する。 |

3 つのターゲットは `.PHONY` に登録されているため、同名のファイルがあってもレシピは実行される。

コードから期待されるプログラムの標準出力は次のとおり。

```text
(1) async fn と block_on
長さ = 4 バイト
(2) 二つの Future の並行実行
左 = 10, 右 = 32
合計 = 42
(3) await を跨ぐ借用
単語数 = 3
追記後 = Rust と 非同期!
```

## 確認課題

1. `delayed_value` で三つの Future を作り、自作の `block_on` で一つずつ順に駆動して合計を求める。各待ちが始まる時点を、二つ目の例の `join` と比較する。
2. `let future = word_count(&text);` と `let count = block_on(future);` の間に `text.push('!');` を置く場合と、`word_count` の本体で `.await` の前に `let words = text.split_whitespace();` を置き、後で `words.count()` を返す場合を別々に考える。どちらの借用が許されるか、参照先と最後の使用箇所を挙げて説明する。
3. 最後の `require_send(async { ... })` の例で、待ちの前に同じ文字列を二つの `Rc` で共有し、待ちの後にはバイト数だけを返したい。`Rc` を使う処理を残したまま Future が `Send` を満たすように書き換え、中断時に保持する値を挙げる。
