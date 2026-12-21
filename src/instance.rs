use crate::native;
use crossbeam_channel::Sender;
use eframe::egui::Context;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

const ADDR: &str = "127.0.0.1:47653";

pub enum Signal {
    Show,
    Quit,
}

pub enum Launch {
    Primary(Option<TcpListener>),
    Forwarded,
}

fn ping(message: &str) -> bool {
    let Ok(addr) = ADDR.parse::<SocketAddr>() else { return false };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(600)));
    if stream.write_all(message.as_bytes()).is_err() {
        return false;
    }
    let mut reply = [0u8; 2];
    stream.read_exact(&mut reply).is_ok() && &reply == b"OK"
}

pub fn acquire(takeover: bool) -> Launch {
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut sent = false;
    loop {
        match TcpListener::bind(ADDR) {
            Ok(listener) => return Launch::Primary(Some(listener)),
            Err(_) => {
                if !sent {
                    if !ping(if takeover { "QUIT" } else { "SHOW" }) {
                        return Launch::Primary(None);
                    }
                    if !takeover {
                        return Launch::Forwarded;
                    }
                    sent = true;
                }
                if Instant::now() >= deadline {
                    return Launch::Primary(None);
                }
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

pub fn listen(listener: TcpListener, tx: Sender<Signal>, ctx: Context) {
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
            let mut buf = [0u8; 16];
            let n = stream.read(&mut buf).unwrap_or(0);
            let text = String::from_utf8_lossy(&buf[..n]).into_owned();
            let signal = if text.starts_with("SHOW") {
                Some(Signal::Show)
            } else if text.starts_with("QUIT") {
                Some(Signal::Quit)
            } else {
                None
            };
            if let Some(signal) = signal {
                let _ = stream.write_all(b"OK");
                match signal {
                    Signal::Show => native::show_window(),
                    Signal::Quit if native::should_exit_directly() => std::process::exit(0),
                    Signal::Quit => {}
                }
                let _ = tx.send(signal);
                ctx.request_repaint();
            }
        }
    });
}
