//! The player's end of a connection, which hears the server out.
//!
//! A server says why it hangs up, and hangs up. If we were busy and still have something to say, like the answer to an earlier
//! ping, that finds a closed door. The WebSocket library then gives up at once, before it has read what the server has left for us,
//! and Windows throws away whatever the program has not taken yet. So here everything that has arrived is taken before anything is
//! said, and words that reach nobody are no reason to stop listening. When there is nothing more to hear, reading says so.

use std::{
    io,
    pin::Pin,
    task::{Context, Poll, ready},
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// So that a server which never stops talking does not fill our memory. More than ours has under way for one client.
const AHEAD: usize = 4 * 1024 * 1024;
const PART: usize = 16 * 1024;

pub struct Patient<S> {
    line: S,
    /// Read, but not asked for yet, from `taken` on.
    ahead: Vec<u8>,
    taken: usize,
    /// How it ended, while there is still something ahead.
    end: Option<io::Result<()>>,
    /// Nobody hears us any more.
    unheard: bool,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Patient<S> {
    pub fn new(line: S) -> Self {
        Self {
            line,
            ahead: Vec::new(),
            taken: 0,
            end: None,
            unheard: false,
        }
    }

    fn take_all(&mut self, cx: &mut Context<'_>) {
        let mut part = [0; PART];
        let mut some = false;
        while self.end.is_none() && self.ahead.len() - self.taken < AHEAD {
            let mut buf = ReadBuf::new(&mut part);
            match Pin::new(&mut self.line).poll_read(cx, &mut buf) {
                Poll::Pending => break,
                Poll::Ready(Ok(())) if !buf.filled().is_empty() => self.ahead.extend_from_slice(buf.filled()),
                Poll::Ready(end) => self.end = Some(end),
            }
            some = true;
        }
        if some {
            // Whoever waits for something to read would not hear of it from the line.
            cx.waker().wake_by_ref();
        }
    }

    fn even_unheard<T>(&mut self, r: io::Result<T>, otherwise: T) -> io::Result<T> {
        Ok(r.unwrap_or_else(|_| {
            self.unheard = true;
            otherwise
        }))
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for Patient<S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let me = &mut *self;
        let left = &me.ahead[me.taken..];
        if !left.is_empty() {
            let n = left.len().min(buf.remaining());
            buf.put_slice(&left[..n]);
            me.taken += n;
            if me.taken == me.ahead.len() {
                (me.ahead, me.taken) = (Vec::new(), 0);
            }
            return Poll::Ready(Ok(()));
        }
        match me.end.take() {
            Some(end) => {
                me.end = Some(Ok(()));
                Poll::Ready(end)
            }
            None => Pin::new(&mut me.line).poll_read(cx, buf),
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for Patient<S> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, bytes: &[u8]) -> Poll<io::Result<usize>> {
        let me = &mut *self;
        if me.unheard {
            return Poll::Ready(Ok(bytes.len()));
        }
        me.take_all(cx);
        let r = ready!(Pin::new(&mut me.line).poll_write(cx, bytes));
        Poll::Ready(me.even_unheard(r, bytes.len()))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.unheard {
            return Poll::Ready(Ok(()));
        }
        let r = ready!(Pin::new(&mut self.line).poll_flush(cx));
        Poll::Ready(self.even_unheard(r, ()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.unheard {
            return Poll::Ready(Ok(()));
        }
        let r = ready!(Pin::new(&mut self.line).poll_shutdown(cx));
        Poll::Ready(self.even_unheard(r, ()))
    }
}
