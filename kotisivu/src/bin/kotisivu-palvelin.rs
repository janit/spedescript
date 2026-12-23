use std::borrow::Cow;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

const MAX_CONNECTIONS: usize = 128;
const MAX_REQUEST_BYTES: usize = 8 * 1024;
const PATIENCE: Duration = Duration::from_secs(10);
const DEFAULT_BIND: &str = "0.0.0.0:8098";

const SECURITY_HEADERS: &str = "X-Content-Type-Options: nosniff\r\n\
    Referrer-Policy: strict-origin-when-cross-origin\r\n\
    Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n";

struct File {
    path: &'static str,
    kind: &'static str,
    body: &'static [u8],
}

const FILES: &[File] = &[
    File {
        path: "/",
        kind: "text/html; charset=utf-8",
        body: include_bytes!("../../julkinen/index.html"),
    },
    File {
        path: "/nopeustesti/",
        kind: "text/html; charset=utf-8",
        body: include_bytes!("../../julkinen/vikkelyyskoe.html"),
    },
    File {
        path: "/jako.png",
        kind: "image/png",
        body: include_bytes!("../../julkinen/jako.png"),
    },
    File {
        path: "/jako-peli.png",
        kind: "image/png",
        body: include_bytes!("../../julkinen/jako-peli.png"),
    },
    File {
        path: "/kotisivu.js",
        kind: "text/javascript; charset=utf-8",
        body: include_bytes!("../../julkinen/kotisivu.js"),
    },
    File {
        path: "/tyyli.css",
        kind: "text/css; charset=utf-8",
        body: include_bytes!("../../julkinen/tyyli.css"),
    },
    File {
        path: "/favicon.svg",
        kind: "image/svg+xml",
        body: include_bytes!("../../julkinen/favicon.svg"),
    },
    File {
        path: "/kotisivu.wasm",
        kind: "application/wasm",
        body: include_bytes!("../../julkinen/kotisivu.wasm"),
    },
    File {
        path: "/robots.txt",
        kind: "text/plain; charset=utf-8",
        body: b"User-agent: *\nAllow: /\n",
    },
    File {
        path: "/terve",
        kind: "text/plain; charset=utf-8",
        body: b"eheheh\n",
    },
];

const NOT_FOUND: &[u8] =
    "<!doctype html><html lang=\"fi\"><meta charset=\"utf-8\"><title>Voe rähmä</title>\
    <h1>Voe rähmä</h1><p>Tätä ei oo olemassakaan. <a href=\"/\">Takasin etusivulle</a></p></html>"
        .as_bytes();

fn fingerprint(body: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in body {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("\"{hash:016x}\"")
}

const VERSIONED: [&str; 3] = ["/kotisivu.js", "/tyyli.css", "/kotisivu.wasm"];

fn version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| {
        let mut all = Vec::new();
        for file in FILES.iter().filter(|file| VERSIONED.contains(&file.path)) {
            all.extend_from_slice(file.body);
        }
        fingerprint(&all)[1..13].to_string()
    })
}

fn body(file: &File) -> Cow<'static, [u8]> {
    if !file.kind.starts_with("text/html") {
        return Cow::Borrowed(file.body);
    }
    let mut page = String::from_utf8_lossy(file.body).into_owned();
    for path in VERSIONED {
        page = page.replace(
            &format!("\"{path}\""),
            &format!("\"{path}?v={}\"", version()),
        );
    }
    Cow::Owned(page.into_bytes())
}

fn plain(status: &str, kind: &str, extra: &str, body: &[u8], with_body: bool) -> Vec<u8> {
    let mut response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n{SECURITY_HEADERS}{extra}\r\n",
        body.len()
    )
    .into_bytes();
    if with_body {
        response.extend_from_slice(body);
    }
    response
}

fn respond(request: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(request);
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(target), Some(protocol)) = (first.next(), first.next(), first.next())
    else {
        return plain(
            "400 Bad Request",
            "text/plain; charset=utf-8",
            "",
            b"Voe r\xc3\xa4hm\xc3\xa4\n",
            true,
        );
    };
    if !protocol.starts_with("HTTP/1.") || first.next().is_some() {
        return plain(
            "400 Bad Request",
            "text/plain; charset=utf-8",
            "",
            b"Voe r\xc3\xa4hm\xc3\xa4\n",
            true,
        );
    }
    let head = method == "HEAD";
    if method != "GET" && !head {
        return plain(
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            "Allow: GET, HEAD\r\n",
            b"Voe r\xc3\xa4hm\xc3\xa4\n",
            true,
        );
    }
    let path = target.split(['?', '#']).next().unwrap_or_default();
    let pinned = target
        .split_once('?')
        .is_some_and(|(_, query)| query == format!("v={}", version()));
    let path = if path == "/index.html" { "/" } else { path };
    if matches!(path, "/nopeustesti" | "/vikkelyyskoe" | "/vikkelyyskoe/") {
        return plain(
            "301 Moved Permanently",
            "text/plain; charset=utf-8",
            "Location: /nopeustesti/\r\n",
            b"/nopeustesti/\n",
            !head,
        );
    }
    let Some(file) = FILES.iter().find(|file| file.path == path) else {
        return plain(
            "404 Not Found",
            "text/html; charset=utf-8",
            "Cache-Control: no-store\r\n",
            NOT_FOUND,
            !head,
        );
    };
    let body = body(file);
    let tag = fingerprint(&body);
    let lifetime = if pinned && VERSIONED.contains(&file.path) {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let caching = format!("Cache-Control: {lifetime}\r\nETag: {tag}\r\n");
    let known = lines
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("if-none-match"))
        .any(|(_, value)| value.split(',').any(|candidate| candidate.trim() == tag));
    if known {
        return plain("304 Not Modified", file.kind, &caching, &[], false);
    }
    plain("200 OK", file.kind, &caching, &body, !head)
}

fn read_request(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        request.extend_from_slice(&chunk[..read]);
        if request.windows(4).any(|window| window == b"\r\n\r\n") {
            return Some(request);
        }
        if request.len() > MAX_REQUEST_BYTES {
            return None;
        }
    }
}

fn serve(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(PATIENCE));
    let _ = stream.set_write_timeout(Some(PATIENCE));
    if let Some(request) = read_request(&mut stream) {
        let _ = stream.write_all(&respond(&request));
        let _ = stream.flush();
    }
}

struct Seat(Arc<AtomicUsize>);

impl Drop for Seat {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn main() {
    let mut bind = DEFAULT_BIND.to_string();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match (argument.as_str(), arguments.next()) {
            ("--bind", Some(address)) => bind = address,
            _ => {
                eprintln!("käyttö: kotisivu-palvelin [--bind OSOITE:PORTTI]");
                std::process::exit(2);
            }
        }
    }
    let listener = match TcpListener::bind(&bind) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("Voe rähmä: {bind} ei aukea: {error}");
            std::process::exit(1);
        }
    };
    println!("SpedeScriptin kotisivu kuuntelee osoitteessa {bind}");
    let seated = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        if seated.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            seated.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let seat = Seat(seated.clone());
        let started = thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || {
                let _seat = seat;
                serve(stream);
            });
        drop(started);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(request: &str) -> String {
        String::from_utf8_lossy(&respond(request.as_bytes())).into_owned()
    }

    #[test]
    fn the_front_page_and_its_files_are_served() {
        let page = answer("GET / HTTP/1.1\r\nHost: spedescript.256.fi\r\n\r\n");
        assert!(page.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(page.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(page.contains("<title>SpedeScript</title>"));
        assert!(answer("GET /index.html?x=1 HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 200"));
        let wasm = respond(b"GET /kotisivu.wasm HTTP/1.1\r\n\r\n");
        assert!(
            String::from_utf8_lossy(&wasm[..200]).contains("Content-Type: application/wasm\r\n")
        );
        assert!(wasm.windows(4).any(|window| window == b"\0asm"));
        assert!(answer("GET /terve HTTP/1.0\r\n\r\n").ends_with("\r\n\r\neheheh\n"));
        let game = answer("GET /nopeustesti/ HTTP/1.1\r\n\r\n");
        assert!(game.starts_with("HTTP/1.1 200 OK\r\n"));
        let old_game = answer("GET /vikkelyyskoe/ HTTP/1.1\r\n\r\n");
        assert!(old_game.starts_with("HTTP/1.1 301"));
        assert!(old_game.contains("Location: /nopeustesti/\r\n"));
        let script = format!("/kotisivu.js?v={}", version());
        assert_eq!(version().len(), 12);
        assert!(game.contains(&format!("src=\"{script}\"")));
        assert!(game.contains(&format!("href=\"/tyyli.css?v={}\"", version())));
        assert!(game.contains(&format!("href=\"/kotisivu.wasm?v={}\"", version())));
        let pinned = answer(&format!("GET {script} HTTP/1.1\r\n\r\n"));
        assert!(pinned.contains("Cache-Control: public, max-age=31536000, immutable\r\n"));
        let stale = answer("GET /kotisivu.js?v=vanha HTTP/1.1\r\n\r\n");
        assert!(stale.contains("Cache-Control: no-cache\r\n"));
        assert!(game.contains("Cache-Control: no-cache\r\n"));
        assert!(game.contains("og:image\" content=\"https://spedescript.256.fi/jako-peli.png\""));
        let home = answer("GET / HTTP/1.1\r\n\r\n");
        assert!(home.contains("og:image\" content=\"https://spedescript.256.fi/jako.png\""));
        let shell = |page: &str| {
            page[page.find("<link rel=\"icon\"").unwrap()..]
                .replace("<h1>Speden Spelit Nopeustesti</h1>", "<h1>SpedeScript</h1>")
        };
        assert_eq!(shell(&game), shell(&home));
        for picture in ["/jako.png", "/jako-peli.png"] {
            let reply = respond(format!("GET {picture} HTTP/1.1\r\n\r\n").as_bytes());
            assert!(reply.starts_with(b"HTTP/1.1 200 OK\r\n"));
            assert!(reply.windows(8).any(|part| part == b"\x89PNG\r\n\x1a\n"));
        }
        let moved = answer("GET /nopeustesti HTTP/1.1\r\n\r\n");
        assert!(moved.starts_with("HTTP/1.1 301"));
        assert!(moved.contains("Location: /nopeustesti/\r\n"));
        let old_moved = answer("GET /vikkelyyskoe HTTP/1.1\r\n\r\n");
        assert!(old_moved.starts_with("HTTP/1.1 301"));
        assert!(old_moved.contains("Location: /nopeustesti/\r\n"));
    }

    #[test]
    fn head_has_the_headers_without_the_body() {
        let head = answer("HEAD /tyyli.css HTTP/1.1\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head.ends_with("\r\n\r\n"));
        assert!(!head.contains("Content-Length: 0\r\n"));
    }

    #[test]
    fn a_known_etag_gets_a_not_modified() {
        let first = answer("GET /kotisivu.js HTTP/1.1\r\n\r\n");
        let tag = first
            .lines()
            .find_map(|line| line.strip_prefix("ETag: "))
            .unwrap()
            .to_string();
        let again = answer(&format!(
            "GET /kotisivu.js HTTP/1.1\r\nif-none-match: \"x\", {tag}\r\n\r\n"
        ));
        assert!(again.starts_with("HTTP/1.1 304 Not Modified\r\n"));
        assert!(again.ends_with("\r\n\r\n"));
    }

    #[test]
    fn everything_else_is_a_voe_rahma() {
        assert!(answer("GET /eioo HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        assert!(answer("GET /../etc/passwd HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        assert!(answer("GET //kotisivu.js HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        assert!(answer("POST / HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
        assert!(answer("GET /\r\n\r\n").starts_with("HTTP/1.1 400"));
        assert!(answer("\r\n\r\n").starts_with("HTTP/1.1 400"));
        assert!(answer("GET / HTTP/2 extra\r\n\r\n").starts_with("HTTP/1.1 400"));
    }
}
