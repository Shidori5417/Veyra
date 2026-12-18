//! Loopback CONNECT transport. No certificate installation or TLS interception.
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::Sender,
    },
    thread,
    time::{Duration, Instant},
};
pub enum Event {
    Verified(u64),
    Retry,
    Failed,
}
type Stop = Arc<AtomicBool>;
const TIMEOUT: Duration = Duration::from_secs(5);
fn allowed(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && [
            "discord.com",
            "discord.gg",
            "discordapp.com",
            "discordapp.net",
            "discord.media",
            "discordcdn.com",
            "discordstatus.com",
        ]
        .iter()
        .any(|s| {
            host == *s
                || host
                    .strip_suffix(s)
                    .is_some_and(|prefix| prefix.ends_with('.'))
        })
}
fn dial(host: &str) -> io::Result<TcpStream> {
    let addr = (host, 443)
        .to_socket_addrs()?
        .find(|a| match a.ip() {
            std::net::IpAddr::V4(ip) => {
                !ip.is_private()
                    && !ip.is_loopback()
                    && !ip.is_link_local()
                    && !ip.is_unspecified()
                    && !ip.is_multicast()
                    && !ip.is_broadcast()
                    && ip.octets()[0] != 0
            }
            _ => false,
        })
        .ok_or(io::ErrorKind::AddrNotAvailable)?;
    let s = TcpStream::connect_timeout(&addr, TIMEOUT)?;
    s.set_nodelay(true)?;
    s.set_read_timeout(Some(TIMEOUT))?;
    s.set_write_timeout(Some(TIMEOUT))?;
    Ok(s)
}
// Split the initial TLS handshake across two valid records without changing its payload.
fn first_record(out: &mut impl Write, header: [u8; 5], data: &[u8], host: &str) -> io::Result<()> {
    let cut = data
        .windows(host.len())
        .position(|p| p.eq_ignore_ascii_case(host.as_bytes()))
        .map(|i| i + host.len() / 2);
    if let Some(i) = cut.filter(|_| header[0] == 22 && data.first() == Some(&1)) {
        for part in [&data[..i], &data[i..]] {
            let mut h = header;
            h[3..].copy_from_slice(&(part.len() as u16).to_be_bytes());
            out.write_all(&h)?;
            out.write_all(part)?;
        }
    } else {
        out.write_all(&header)?;
        out.write_all(data)?
    }
    Ok(())
}
fn tunnel(mut local: TcpStream, split: bool, stop: Stop) -> io::Result<()> {
    local.set_read_timeout(Some(TIMEOUT))?;
    local.set_write_timeout(Some(TIMEOUT))?;
    let mut header = vec![];
    let mut input = BufReader::new(local.try_clone()?);
    for b in (&mut input).take(8192).bytes() {
        header.push(b?);
        if header.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let host = std::str::from_utf8(&header)
        .ok()
        .filter(|s| s.ends_with("\r\n\r\n"))
        .and_then(|s| s.lines().next())
        .and_then(|s| s.strip_prefix("CONNECT "))
        .and_then(|s| s.strip_suffix(":443 HTTP/1.1"))
        .filter(|h| allowed(h));
    let Some(host) = host else {
        return local.write_all(b"HTTP/1.1 403 Forbidden\r\n\r\n");
    };
    let mut remote = dial(host)?;
    local.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
    if split {
        let mut h = [0; 5];
        input.read_exact(&mut h)?;
        let len = u16::from_be_bytes([h[3], h[4]]) as usize;
        if len > 18432 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut data = vec![0; len];
        input.read_exact(&mut data)?;
        first_record(&mut remote, h, &data, host)?;
    }
    remote.write_all(input.buffer())?;
    drop(input);
    let copy = |mut a: TcpStream, mut b: TcpStream| {
        let mut buf = [0; 16384];
        while !stop.load(Ordering::Acquire) {
            match a.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if b.write_all(&buf[..n]).is_err() {
                        break;
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue;
                }
                Err(_) => break,
            }
        }
        let _ = b.shutdown(Shutdown::Both);
        let _ = a.shutdown(Shutdown::Both);
    };
    let up = local.try_clone()?;
    let down = remote.try_clone()?;
    thread::scope(|s| {
        s.spawn(|| copy(up, down));
        copy(remote, local)
    });
    Ok(())
}
fn probe(port: u16) -> io::Result<u64> {
    let start = Instant::now();
    let mut tcp = TcpStream::connect(("127.0.0.1", port))?;
    tcp.set_read_timeout(Some(Duration::from_secs(12)))?;
    tcp.write_all(b"CONNECT discord.com:443 HTTP/1.1\r\nHost: discord.com:443\r\n\r\n")?;
    let mut reply = [0; 39];
    tcp.read_exact(&mut reply)?;
    if !reply.starts_with(b"HTTP/1.1 200 ") {
        return Err(io::ErrorKind::NotConnected.into());
    }
    let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[allow(
        deprecated,
        reason = "Ring supports the GNU Windows cross-build. This probe carries no user data or credentials."
    )]
    let config =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_root_certificates(roots)
            .with_no_client_auth();
    let conn = ClientConnection::new(Arc::new(config), "discord.com".try_into().unwrap())
        .map_err(io::Error::other)?;
    let mut tls = StreamOwned::new(conn, tcp);
    tls.write_all(b"HEAD /app HTTP/1.1\r\nHost: discord.com\r\nConnection: close\r\n\r\n")?;
    let mut status = String::new();
    BufReader::new(tls).take(1024).read_line(&mut status)?;
    if !status.starts_with("HTTP/1.1 2") && !status.starts_with("HTTP/1.1 3") {
        return Err(io::ErrorKind::NotConnected.into());
    }
    Ok(start.elapsed().as_millis() as u64)
}
#[cfg(windows)]
fn launch(port: u16) -> io::Result<()> {
    let root =
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?)
            .join("Discord");
    let exe = std::fs::read_dir(root)?
        .flatten()
        .filter(|f| f.file_name().to_string_lossy().starts_with("app-"))
        .map(|f| f.path().join("Discord.exe"))
        .filter(|p| p.is_file())
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
        .ok_or(io::ErrorKind::NotFound)?;
    std::process::Command::new(exe)
        .arg(format!("--proxy-server=http://127.0.0.1:{port}"))
        .spawn()?;
    Ok(())
}
#[cfg(not(windows))]
fn launch(_: u16) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
fn session(profile: usize, stop: Stop, tx: &Sender<Event>) -> io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    listener.set_nonblocking(true)?;
    let split = Arc::new(AtomicBool::new(profile == 2));
    let mode = split.clone();
    let end = stop.clone();
    thread::spawn(move || {
        let active = Arc::new(AtomicUsize::new(0));
        while !end.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((s, _)) if active.load(Ordering::Relaxed) < 48 => {
                    let count = active.clone();
                    count.fetch_add(1, Ordering::Relaxed);
                    let flag = end.clone();
                    let chosen = mode.load(Ordering::Acquire);
                    thread::spawn(move || {
                        let _ = tunnel(s, chosen, flag);
                        count.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(25))
                }
                Err(_) => break,
            }
        }
    });
    let mut first = true;
    let mut retries = 0;
    while !stop.load(Ordering::Acquire) {
        let result = probe(port).or_else(|e| {
            if profile != 0 || stop.load(Ordering::Acquire) {
                return Err(e);
            }
            split.fetch_xor(true, Ordering::AcqRel);
            probe(port)
        });
        let ms = match result {
            Ok(ms) => {
                retries = 0;
                ms
            }
            Err(_) if !first && retries < 3 => {
                if tx.send(Event::Retry).is_err() {
                    break;
                }
                for _ in 0..(3 << retries) {
                    if stop.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    thread::sleep(Duration::from_secs(1));
                }
                retries += 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        if stop.load(Ordering::Acquire) {
            break;
        }
        if first {
            launch(port)?;
            first = false;
        }
        if tx.send(Event::Verified(ms)).is_err() {
            break;
        }
        for _ in 0..60 {
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            thread::sleep(Duration::from_secs(1));
        }
    }
    Ok(())
}
pub fn run(profile: usize, stop: Stop, tx: Sender<Event>) {
    if session(profile, stop.clone(), &tx).is_err() {
        stop.store(true, Ordering::Release);
        let _ = tx.send(Event::Failed);
    }
}
#[test]
fn scope() {
    assert!(allowed("cdn.discordapp.com"));
    for h in [
        "example.com",
        "evildiscord.com",
        "discord.com.evil",
        "127.0.0.1",
        "x..discord.com",
        "@discord.com",
    ] {
        assert!(!allowed(h))
    }
}
#[test]
fn records_preserve_handshake() {
    let mut out = vec![];
    let data = b"\x01abcdiscord.comxyz";
    first_record(
        &mut out,
        [22, 3, 1, 0, data.len() as u8],
        data,
        "discord.com",
    )
    .unwrap();
    let n = out[4] as usize;
    assert_eq!(out.len(), data.len() + 10);
    assert_eq!([&out[5..5 + n], &out[10 + n..]].concat(), data)
}

#[test]
fn rejects_non_discord_connect_on_loopback() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    client
        .write_all(b"CONNECT example.org:443 HTTP/1.1\r\n\r\n")
        .unwrap();
    tunnel(server, false, Arc::default()).unwrap();
    let mut buf = String::new();
    client.read_to_string(&mut buf).unwrap();
    assert!(buf.starts_with("HTTP/1.1 403"));
}
#[test]
fn unrelated_record_unchanged() {
    let mut out = vec![];
    first_record(&mut out, [23, 3, 3, 0, 3], b"abc", "discord.com").unwrap();
    assert_eq!(out, b"\x17\x03\x03\x00\x03abc");
}
