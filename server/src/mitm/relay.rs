//! Copies bytes between two connections, plain or TLS, and shows them to an observer on the way.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use wsbuilder::tls::TlsStream;

pub enum Stream {
    Plain(TcpStream),
    Tls(Box<TlsStream>),
}

impl Stream {
    pub fn socket(&self) -> &TcpStream {
        match self {
            Stream::Plain(socket) => socket,
            Stream::Tls(stream) => stream.get_ref(),
        }
    }

    pub fn try_clone(&self) -> io::Result<Stream> {
        Ok(match self {
            Stream::Plain(socket) => Stream::Plain(socket.try_clone()?),
            Stream::Tls(stream) => Stream::Tls(Box::new(stream.try_clone()?)),
        })
    }

    /// Tells the other end that nothing more follows.
    pub fn end(&self) {
        let _ = match self {
            Stream::Plain(socket) => socket.shutdown(Shutdown::Write),
            Stream::Tls(stream) => stream.shutdown(Shutdown::Write),
        };
    }

    pub fn close(&self) {
        let _ = self.socket().shutdown(Shutdown::Both);
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(socket) => socket.read(buf),
            Stream::Tls(stream) => stream.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(socket) => socket.write(buf),
            Stream::Tls(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn is_timeout(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Relays until both ends are done, one fails, or nothing moves for `idle` (a `TimedOut` error). `seen` gets the
/// bytes, with true for those of the client, before they are sent on; when it says false they are not, and it ends with
/// a `PermissionDenied` error.
pub fn relay(client: Stream, server: Stream, idle: Duration, seen: impl FnMut(bool, &[u8]) -> bool + Send) -> io::Result<()> {
    let started = Instant::now();
    let last = AtomicU64::new(0); // milliseconds since `started`
    let ended = AtomicBool::new(false);
    let failure = Mutex::new(None);
    let seen = Mutex::new(seen);
    let now = || started.elapsed().as_millis() as u64;
    for stream in [&client, &server] {
        stream.socket().set_read_timeout(Some(idle.min(Duration::from_secs(5))))?;
        stream.socket().set_write_timeout(Some(idle))?;
        let _ = stream.socket().set_nodelay(true);
    }
    let (client_again, server_again) = (client.try_clone()?, server.try_clone()?);
    let pump = |mut from: Stream, mut to: Stream, from_client: bool| {
        let mut buffer = vec![0u8; 32 * 1024];
        let error = loop {
            let size = match from.read(&mut buffer) {
                Ok(0) => {
                    ended.store(true, Ordering::Relaxed);
                    return to.end();
                }
                Ok(size) => size,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) if is_timeout(&error) => {
                    if now().saturating_sub(last.load(Ordering::Relaxed)) < idle.as_millis() as u64 {
                        continue;
                    }
                    break ErrorKind::TimedOut.into();
                }
                Err(error) => break error,
            };
            last.store(now(), Ordering::Relaxed);
            if !seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner())(from_client, &buffer[..size]) {
                break ErrorKind::PermissionDenied.into();
            }
            if let Err(error) = to.write_all(&buffer[..size]) {
                break error;
            }
        };
        // Once one side said it was done, how the other one hangs up does not matter.
        if !ended.swap(true, Ordering::Relaxed) {
            *failure.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(error);
        }
        from.close();
        to.close();
    };
    std::thread::scope(|scope| {
        scope.spawn(|| pump(server_again, client_again, false));
        pump(client, server, true);
    });
    failure.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner()).map_or(Ok(()), Err)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Two connected sockets.
    pub fn pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let one = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        (one, listener.accept().unwrap().0)
    }

    #[test]
    fn bytes_pass_both_ways_and_half_closed_connections_finish() {
        let ((mut client, near), (far, mut server)) = (pair(), pair());
        let big = vec![7u8; 3_000_000];
        let mut seen = (0, 0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                client.write_all(b"question").unwrap();
                client.shutdown(Shutdown::Write).unwrap();
                let mut answer = Vec::new();
                client.read_to_end(&mut answer).unwrap();
                assert!(answer == big);
            });
            scope.spawn(|| {
                let mut question = String::new();
                server.read_to_string(&mut question).unwrap();
                assert_eq!(question, "question");
                server.write_all(&big).unwrap();
                server.shutdown(Shutdown::Write).unwrap();
            });
            let count = |from_client: bool, data: &[u8]| {
                *(if from_client { &mut seen.0 } else { &mut seen.1 }) += data.len();
                true
            };
            relay(Stream::Plain(near), Stream::Plain(far), Duration::from_secs(10), count).unwrap();
        });
        assert_eq!(seen, (8, 3_000_000));
    }

    #[test]
    fn a_silent_connection_times_out() {
        let ((_client, near), (far, _server)) = (pair(), pair());
        let error = relay(Stream::Plain(near), Stream::Plain(far), Duration::from_millis(200), |_, _| true).unwrap_err();
        assert!(is_timeout(&error));
    }
}
