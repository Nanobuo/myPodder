//! Server locale (solo 127.0.0.1) che serve gli episodi scaricati al player, con supporto alle
//! richieste parziali (Range) necessarie per spostarsi nell'audio. Il protocollo "asset" di Tauri
//! non è riproducibile dal player di WebKit su Linux e macOS, un indirizzo http sì.
//! Ogni avvio usa una porta e un token casuali: senza token il server non risponde.
//!
//! Fa anche da ripetitore per gli episodi in streaming ("proxy?url=..."): il potenziamento della
//! voce passa da Web Audio, che con l'audio di altri siti senza il permesso CORS riproduce silenzio.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;

static BASE: OnceLock<String> = OnceLock::new();

fn token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    for _ in 0..2 {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

/// Indirizzo base del server (es. http://127.0.0.1:43210/abcd…/); lo avvia alla prima chiamata.
#[tauri::command]
pub fn media_base_url() -> Result<String, String> {
    if let Some(b) = BASE.get() {
        return Ok(b.clone());
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let secret = token();
    let base = format!("http://127.0.0.1:{port}/{secret}/");
    let prefix = format!("/{secret}/");
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let prefix = prefix.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, &prefix);
            });
        }
    });
    Ok(BASE.get_or_init(|| base).clone())
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn content_type(path: &str) -> &'static str {
    let lower = path.to_lowercase();
    if lower.ends_with(".m4a") || lower.ends_with(".mp4") || lower.ends_with(".aac") {
        "audio/mp4"
    } else if lower.ends_with(".ogg") || lower.ends_with(".opus") {
        "audio/ogg"
    } else if lower.ends_with(".wav") {
        "audio/wav"
    } else {
        "audio/mpeg"
    }
}

fn serve(stream: TcpStream, prefix: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut out = stream;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let mut parts = line.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let target = parts.next().unwrap_or("").to_string();
        let mut range: Option<(u64, Option<u64>)> = None;
        let mut raw_range: Option<String> = None;
        let mut keep_alive = true;
        loop {
            let mut h = String::new();
            if reader.read_line(&mut h)? == 0 || h == "\r\n" || h == "\n" {
                break;
            }
            let lower = h.to_lowercase();
            if let Some(v) = lower.strip_prefix("range:") {
                raw_range = Some(v.trim().to_string());
                if let Some(spec) = v.trim().strip_prefix("bytes=") {
                    let mut it = spec.split(',').next().unwrap_or("").splitn(2, '-');
                    let start = it.next().unwrap_or("").trim().parse::<u64>().ok();
                    let end = it.next().unwrap_or("").trim().parse::<u64>().ok();
                    range = start.map(|s| (s, end));
                }
            } else if lower.starts_with("connection:") && lower.contains("close") {
                keep_alive = false;
            }
        }

        let Some(rest) = target.strip_prefix(prefix) else {
            write!(out, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")?;
            return Ok(());
        };
        if let Some(query) = rest.strip_prefix("proxy?url=") {
            let url = percent_decode(query.split('&').next().unwrap_or(""));
            return proxy(&mut out, &method, &url, raw_range.as_deref());
        }
        let path = percent_decode(rest.split('?').next().unwrap_or(""));
        let mut file = match File::open(&path) {
            Ok(f) => f,
            Err(_) => {
                write!(out, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")?;
                return Ok(());
            }
        };
        let size = file.metadata()?.len();
        let (start, end, status) = match range {
            Some((s, e)) if s < size => (s, e.unwrap_or(size - 1).min(size - 1), "206 Partial Content"),
            Some(_) => {
                write!(out, "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{size}\r\nContent-Length: 0\r\n\r\n")?;
                continue;
            }
            None => (0, size.saturating_sub(1), "200 OK"),
        };
        let len = if size == 0 { 0 } else { end - start + 1 };
        let mut headers = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {}\r\nAccept-Ranges: bytes\r\nContent-Length: {len}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\n",
            content_type(&path)
        );
        if status.starts_with("206") {
            headers.push_str(&format!("Content-Range: bytes {start}-{end}/{size}\r\n"));
        }
        headers.push_str(if keep_alive { "Connection: keep-alive\r\n\r\n" } else { "Connection: close\r\n\r\n" });
        out.write_all(headers.as_bytes())?;
        if method != "HEAD" && len > 0 {
            file.seek(SeekFrom::Start(start))?;
            let mut remaining = len;
            const CHUNK: usize = 64 * 1024;
            let mut buf = vec![0u8; CHUNK];
            while remaining > 0 {
                let want = remaining.min(CHUNK as u64) as usize;
                let n = file.read(&mut buf[..want])?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                remaining -= n as u64;
            }
        }
        out.flush()?;
        if !keep_alive {
            return Ok(());
        }
    }
}

/// Ripete un audio remoto aggiungendo il permesso CORS; passa la richiesta parziale (Range) così
/// ci si può spostare nell'episodio. La connessione si chiude alla fine della risposta.
fn proxy(out: &mut TcpStream, method: &str, url: &str, range: Option<&str>) -> std::io::Result<()> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        write!(out, "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
        return Ok(());
    }
    static CLIENT: OnceLock<tauri_plugin_http::reqwest::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(|| {
        tauri_plugin_http::reqwest::Client::builder()
            .user_agent(concat!("myPodder/", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_default()
    });
    tauri::async_runtime::block_on(async {
        let mut request = if method == "HEAD" { client.head(url) } else { client.get(url) };
        if let Some(r) = range {
            request = request.header("Range", r);
        }
        let mut response = match request.send().await {
            Ok(r) => r,
            Err(_) => {
                write!(out, "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
                return Ok(());
            }
        };
        let status = response.status();
        let mut headers = format!(
            "HTTP/1.1 {} {}\r\nAccess-Control-Allow-Origin: *\r\nAccept-Ranges: bytes\r\nConnection: close\r\n",
            status.as_u16(),
            status.canonical_reason().unwrap_or("")
        );
        for name in ["content-type", "content-length", "content-range"] {
            if let Some(v) = response.headers().get(name).and_then(|v| v.to_str().ok()) {
                headers.push_str(&format!("{name}: {v}\r\n"));
            }
        }
        headers.push_str("\r\n");
        out.write_all(headers.as_bytes())?;
        if method != "HEAD" {
            while let Ok(Some(chunk)) = response.chunk().await {
                out.write_all(&chunk)?;
            }
        }
        out.flush()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il ripetitore passa la richiesta parziale e aggiunge il permesso CORS.
    #[test]
    fn proxy_passes_range_and_adds_cors() {
        let origin = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = origin.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (s, _) = origin.accept().unwrap();
            let mut reader = BufReader::new(s.try_clone().unwrap());
            let mut range = String::new();
            loop {
                let mut h = String::new();
                reader.read_line(&mut h).unwrap();
                if h.to_lowercase().starts_with("range:") {
                    range = h.trim().to_string();
                }
                if h == "\r\n" {
                    break;
                }
            }
            assert!(range.contains("bytes=2-4"), "{range}");
            let mut s = s;
            write!(s, "HTTP/1.1 206 Partial Content\r\nContent-Type: audio/mpeg\r\nContent-Length: 3\r\nContent-Range: bytes 2-4/10\r\n\r\nabc").unwrap();
        });
        let base = media_base_url().unwrap();
        let rest = base.strip_prefix("http://").unwrap();
        let (host, path) = rest.split_once('/').unwrap();
        let mut s = TcpStream::connect(host).unwrap();
        write!(s, "GET /{path}proxy?url=http%3A%2F%2F127.0.0.1%3A{port}%2Fa.mp3 HTTP/1.1\r\nRange: bytes=2-4\r\n\r\n").unwrap();
        let mut body = String::new();
        s.read_to_string(&mut body).unwrap();
        assert!(body.starts_with("HTTP/1.1 206"), "{body}");
        assert!(body.contains("Access-Control-Allow-Origin: *"));
        assert!(body.contains("content-range: bytes 2-4/10"));
        assert!(body.ends_with("abc"));
    }
}
