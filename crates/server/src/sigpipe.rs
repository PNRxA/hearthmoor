//! Keeps a connection that is gone from ending the game.
//!
//! Whoever writes to one gets the signal SIGPIPE, unless the write asks for none, and without a handler that ends the whole
//! program without a word. Rust programs ignore the signal, like our server, but Godot does not, and the game is only a library in it.
//! A plain `write` to a socket asks, `write_vectored` cannot, and neither does a message to a terminal that has been closed.

/// Blocks the signal for this thread and all that it starts. Every thread of ours that has to do with sockets begins with this.
/// Those of Godot are left alone. macOS gives us sockets that never send it, see mio, and Windows does not know it.
#[cfg(unix)]
pub fn block() {
    // SAFETY: `sigemptyset` initializes the set before anything reads it.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGPIPE);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

#[cfg(not(unix))]
pub fn block() {}
