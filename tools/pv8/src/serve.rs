//! Static project server + render result receiver (POST /result -> RESULT_PATH). pv8 serve PORT ROOT RESULT_PATH
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn run(a: &[String]) {
    if a.len() < 3 { eprintln!("usage: pv8 serve PORT ROOT RESULT_PATH"); std::process::exit(2) }
    let (port, root, result) = (a[0].parse::<u16>().unwrap_or_else(|_| { eprintln!("bad port"); std::process::exit(2) }), a[1].clone(), a[2].clone());
    let l = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| { eprintln!("serve: cannot bind port {port}: {e}"); std::process::exit(3) });
    for s in l.incoming().flatten() {
        let (r, o) = (root.clone(), result.clone()); std::thread::spawn(move || { let _ = handle(s, &r, &o); });
    }
}
fn find(b: &[u8], pat: &[u8]) -> Option<usize> { b.windows(pat.len()).position(|w| w == pat) }
fn reply(s: &mut TcpStream, code: &str, ctype: &str, body: &[u8], head_only: bool) -> std::io::Result<()> {
    write!(s, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    if !head_only { s.write_all(body)? } s.flush()
}
fn handle(mut s: TcpStream, root: &str, result: &str) -> std::io::Result<()> {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 65536]);
    let hend = loop { let n = s.read(&mut tmp)?; if n == 0 { return Ok(()) } buf.extend_from_slice(&tmp[..n]); if let Some(p) = find(&buf, b"\r\n\r\n") { break p + 4 } };
    let head = String::from_utf8_lossy(&buf[..hend]).to_string(); let mut it = head.lines().next().unwrap_or("").split(' ');
    let (method, target) = (it.next().unwrap_or(""), it.next().unwrap_or("/"));
    let clen: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0))).unwrap_or(0);
    while buf.len() < hend + clen { let n = s.read(&mut tmp)?; if n == 0 { break } buf.extend_from_slice(&tmp[..n]) }
    let path = target.split(['?', '#']).next().unwrap_or("/");
    if method == "POST" {
        if head.to_ascii_lowercase().contains("transfer-encoding:") { return reply(&mut s, "411 Length Required", "text/plain", b"", true) }
        if buf.len() - hend != clen { return reply(&mut s, "400 Bad Request", "text/plain", b"", true) }
        if path == "/result" { let t = format!("{result}.tmp"); std::fs::write(&t, &buf[hend..])?; std::fs::rename(t, result)? }
        return reply(&mut s, "204 No Content", "text/plain", b"", true);
    }
    let rel = path.trim_start_matches('/'); let rel = if rel.is_empty() || rel.ends_with('/') { format!("{rel}index.html") } else { rel.to_string() };
    if rel.split('/').any(|p| p == "..") { return reply(&mut s, "403 Forbidden", "text/plain", b"", false) }
    let ctype = match rel.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8", "js" => "text/javascript", "json" | "webmanifest" => "application/json", "css" => "text/css",
        "png" => "image/png", "svg" => "image/svg+xml", "wav" => "audio/wav", _ => "application/octet-stream" };
    match std::fs::read(format!("{root}/{rel}")) { Ok(b) => reply(&mut s, "200 OK", ctype, &b, method == "HEAD"), Err(_) => reply(&mut s, "404 Not Found", "text/plain", b"not found", false) }
}
