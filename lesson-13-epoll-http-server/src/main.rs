use std::collections::HashMap;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};

const ADDR: &str = "127.0.0.1:18213";
const TIMEOUT_MS: i32 = 3000;
const READ: i32 = libc::EPOLLIN | libc::EPOLLET;

struct Epoll(OwnedFd);

impl Epoll {
    fn new() -> io::Result<Self> {
        // SAFETY: 許されたフラグだけを渡す。呼び出しにポインタは不要。
        let fd = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: 成功時に得た新しい fd の所有権を一度だけ引き取る。
        Ok(Self(unsafe { OwnedFd::from_raw_fd(fd) }))
    }

    fn ctl(&self, op: i32, target: BorrowedFd<'_>, flags: i32) -> io::Result<()> {
        let fd = target.as_raw_fd();
        let mut event = libc::epoll_event {
            events: flags as u32,
            u64: fd as u64,
        };
        // SAFETY: 両 fd は借用中で有効。カーネルは呼び出し中だけ event を参照し、
        // 登録時には内容をコピーする。DEL では event は無視される。
        let rc = unsafe { libc::epoll_ctl(self.0.as_raw_fd(), op, fd, &mut event) };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn wait<'a>(
        &self,
        events: &'a mut [libc::epoll_event; 64],
    ) -> io::Result<&'a [libc::epoll_event]> {
        loop {
            // SAFETY: epoll の fd は有効。排他的に借りた配列の要素数は i32 に収まり、
            // カーネルが書き込むのは呼び出し中に先頭から最大 64 要素まで。
            let n = unsafe {
                libc::epoll_wait(
                    self.0.as_raw_fd(),
                    events.as_mut_ptr(),
                    events.len() as i32,
                    TIMEOUT_MS,
                )
            };
            if n >= 0 {
                return Ok(&events[..n as usize]);
            }
            let err = io::Error::last_os_error();
            if err.kind() != ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }
}

struct Connection {
    stream: TcpStream,
    input: Vec<u8>,
    output: Vec<u8>,
    written: usize,
    close_after_write: bool,
}

impl Connection {
    fn read_request(&mut self) -> io::Result<()> {
        let mut buf = [0; 4096];
        loop {
            match self.stream.read(&mut buf) {
                Ok(0) => {
                    self.close_after_write = true;
                    return Ok(());
                }
                Ok(n) => {
                    if !self.close_after_write {
                        let start = self.input.len().saturating_sub(3);
                        self.input.extend_from_slice(&buf[..n]);
                        if self.input[start..].windows(4).any(|w| w == b"\r\n\r\n") {
                            self.prepare_response()?;
                        }
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
    }

    fn prepare_response(&mut self) -> io::Result<()> {
        let line = self.input.split(|&b| b == b'\n').next().unwrap();
        let mut fields = std::str::from_utf8(line)
            .map_err(|_| ErrorKind::InvalidData)?
            .split_ascii_whitespace();
        let method = fields.next().ok_or(ErrorKind::InvalidData)?;
        let path = fields.next().ok_or(ErrorKind::InvalidData)?;
        let (code, reason, body) = match (method, path) {
            ("GET", "/") => (200, "OK", "Hello, epoll!\n"),
            _ => (404, "Not Found", "Not Found\n"),
        };
        println!("{method} {path} -> {code}");
        self.output = format!(
            "HTTP/1.1 {code} {reason}\r\nContent-Length: {}\r\n\
             Content-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .into_bytes();
        self.close_after_write = true;
        Ok(())
    }

    fn pending(&self) -> bool {
        self.written < self.output.len()
    }

    fn write_response(&mut self) -> io::Result<()> {
        while self.pending() {
            match self.stream.write(&self.output[self.written..]) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => self.written += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn advance(&mut self, flags: i32) -> io::Result<()> {
        let was_pending = self.pending();
        if flags & (libc::EPOLLIN | libc::EPOLLHUP | libc::EPOLLERR) != 0 {
            self.read_request()?;
        }
        if self.pending() && (!was_pending || flags & libc::EPOLLOUT != 0) {
            self.write_response()?;
        }
        Ok(())
    }
}

fn accept_all(
    listener: &TcpListener,
    epoll: &Epoll,
    conns: &mut HashMap<RawFd, Connection>,
) -> io::Result<()> {
    loop {
        let stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
            Err(e) if matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::ConnectionAborted) => {
                continue;
            }
            Err(e) => return Err(e),
        };
        stream.set_nonblocking(true)?;
        epoll.ctl(libc::EPOLL_CTL_ADD, stream.as_fd(), READ)?;
        conns.insert(
            stream.as_raw_fd(),
            Connection {
                stream,
                input: Vec::new(),
                output: Vec::new(),
                written: 0,
                close_after_write: false,
            },
        );
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(ADDR)?;
    listener.set_nonblocking(true)?;
    let epoll = Epoll::new()?;
    epoll.ctl(libc::EPOLL_CTL_ADD, listener.as_fd(), READ)?;
    let mut conns = HashMap::new();
    let mut events = [libc::epoll_event { events: 0, u64: 0 }; 64];
    println!("listening on {ADDR}");

    loop {
        let ready = epoll.wait(&mut events)?;
        if ready.is_empty() && conns.is_empty() {
            println!("idle timeout: shutting down");
            return Ok(());
        }

        let mut finished = Vec::new();
        for event in ready {
            let fd = event.u64 as RawFd;
            let flags = event.events as i32;
            if fd == listener.as_raw_fd() {
                accept_all(&listener, &epoll, &mut conns)?;
            } else if let Some(conn) = conns.get_mut(&fd) {
                let was_pending = conn.pending();
                if conn.advance(flags).is_err() || flags & (libc::EPOLLERR | libc::EPOLLHUP) != 0 {
                    finished.push(fd);
                    continue;
                }
                if conn.pending() != was_pending {
                    let mask = if conn.pending() {
                        READ | libc::EPOLLOUT
                    } else {
                        READ
                    };
                    epoll.ctl(libc::EPOLL_CTL_MOD, conn.stream.as_fd(), mask)?;
                }
                if conn.close_after_write && !conn.pending() {
                    finished.push(fd);
                }
            }
        }
        for fd in finished {
            if let Some(conn) = conns.remove(&fd) {
                epoll.ctl(libc::EPOLL_CTL_DEL, conn.stream.as_fd(), 0)?;
            }
        }
    }
}
