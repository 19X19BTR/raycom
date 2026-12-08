//! Raycom 手机传文件服务。
//!
//! 只在局域网监听，用一个一次性令牌（印在二维码里）换取访问权，浏览器直接传文件，
//! 不装 App、不经过任何服务器。
//!
//! 运行：`cargo run -p raycom-transfer -- --port 8787`

use std::{
    collections::VecDeque,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Body,
    extract::{Query, Request, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use http_body_util::BodyExt;
use serde::Deserialize;
use serde_json::json;

/// 单文件上限 8 GiB，够传视频。
const MAX_UPLOAD: u64 = 8 * 1024 * 1024 * 1024;

const INDEX_HTML: &str = include_str!("../web/index.html");

struct AppState {
    token: String,
    expires: Instant,
    dir: PathBuf,
    /// 最近 300 条传输记录，手机上也能看，用来对账「客户端说发了」vs「服务端真收到」。
    log: Mutex<VecDeque<String>>,
}

impl AppState {
    fn token_valid(&self, supplied: &str) -> bool {
        Instant::now() < self.expires && constant_eq(supplied, &self.token)
    }
}

fn constant_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// 随机令牌：时间戳 + 进程号 + 单调计数，够用且不引入随机数依赖。
fn make_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut x = nanos ^ ((std::process::id() as u64) << 32);
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut out = String::with_capacity(8);
    for _ in 0..8 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push(ALPHABET[(x % ALPHABET.len() as u64) as usize] as char);
    }
    out
}

/// 取本机局域网 IP（不会真的发包）。
fn lan_ip() -> Option<IpAddr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_loopback() { None } else { Some(ip) }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local() || v4.is_loopback(),
        IpAddr::V6(v6) => v6.is_loopback(),
    }
}

/// 去掉路径分隔符与控制字符，避免写到目标目录之外。
fn sanitize(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|c| if c.is_control() { '_' } else { c })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').to_string();
    if trimmed.is_empty() { "文件".to_string() } else { trimmed }
}

fn unique_name(dir: &Path, wanted: &str) -> String {
    if !dir.join(wanted).exists() {
        return wanted.to_string();
    }
    let (stem, ext) = match wanted.rfind('.') {
        Some(i) if i > 0 => (&wanted[..i], &wanted[i..]),
        _ => (wanted, ""),
    };
    for n in 1..10_000 {
        let candidate = format!("{stem} ({n}){ext}");
        if !dir.join(&candidate).exists() {
            return candidate;
        }
    }
    format!("{stem}-{}{ext}", std::process::id())
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

fn note(st: &AppState, line: String) {
    println!("  [transfer] {line}");
    if let Ok(mut log) = st.log.lock() {
        if log.len() >= 300 {
            log.pop_front();
        }
        log.push_back(line);
    }
}

fn check(st: &AppState, headers: &HeaderMap, q: &TokenQuery) -> Result<(), Response> {
    let supplied = q
        .token
        .as_deref()
        .or_else(|| headers.get("x-raycom-token").and_then(|v| v.to_str().ok()))
        .unwrap_or("");
    if st.token_valid(supplied) {
        Ok(())
    } else {
        let expired = Instant::now() >= st.expires;
        let msg = if expired {
            "二维码已过期，请在电脑上重新生成"
        } else {
            "令牌无效，请重新扫码"
        };
        Err((StatusCode::UNAUTHORIZED, Html(format!("<p>{msg}</p>"))).into_response())
    }
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

#[derive(Deserialize)]
struct UploadQuery {
    name: String,
    token: Option<String>,
}

async fn upload(
    State(st): State<Arc<AppState>>,
    Query(q): Query<UploadQuery>,
    headers: HeaderMap,
    req: Request<Body>,
) -> Response {
    let token_q = TokenQuery { token: q.token.clone() };
    if let Err(resp) = check(&st, &headers, &token_q) {
        return resp;
    }
    let name = sanitize(&q.name);
    let final_name = unique_name(&st.dir, &name);
    let path = st.dir.join(&final_name);

    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    let body = req.into_body();
    let mut file = match tokio::fs::File::create(&path).await {
        Ok(f) => f,
        Err(e) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, format!("无法写入：{e}")).into_response();
        }
    };

    // 任何失败路径都必须删掉半截文件，绝不留下 0 字节残件冒充成功。
    match write_body(&mut file, body, &path).await {
        Ok(written) => {
            use tokio::io::AsyncWriteExt;
            let _ = file.flush().await;
            drop(file);
            if let Some(expected) = declared {
                if written != expected {
                    let _ = tokio::fs::remove_file(&path).await;
                    note(
                        st.as_ref(),
                        format!("✗ 不完整 {final_name}：收到 {written} / 应为 {expected}（残件已删）"),
                    );
                    return (
                        StatusCode::BAD_REQUEST,
                        format!("传输不完整：收到 {written} / 应为 {expected} 字节"),
                    )
                        .into_response();
                }
            }
            note(st.as_ref(), format!("✓ 收到 {final_name}（{written} 字节）"));
            Json(json!({ "ok": true, "name": final_name, "bytes": written })).into_response()
        }
        Err(e) => {
            drop(file);
            let _ = tokio::fs::remove_file(&path).await;
            note(st.as_ref(), format!("✗ 中断 {final_name}：{e}（残件已删）"));
            (StatusCode::BAD_REQUEST, format!("传输中断：{e}")).into_response()
        }
    }
}

/// 把请求体写进文件，返回写入字节数。上限 8 GiB。
async fn write_body(file: &mut tokio::fs::File, mut body: Body, path: &Path) -> Result<u64, String> {
    use tokio::io::AsyncWriteExt;
    let mut written: u64 = 0;
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|e| format!("{e}"))?;
        if let Ok(data) = frame.into_data() {
            written += data.len() as u64;
            if written > MAX_UPLOAD {
                let _ = path;
                return Err("文件超过 8 GiB".to_string());
            }
            file.write_all(&data).await.map_err(|e| format!("{e}"))?;
        }
    }
    Ok(written)
}

async fn list(State(st): State<Arc<AppState>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Response {
    if let Err(resp) = check(&st, &headers, &q) {
        return resp;
    }
    let mut entries = Vec::new();
    if let Ok(mut rd) = tokio::fs::read_dir(&st.dir).await {
        while let Ok(Some(entry)) = rd.next_entry().await {
            if let Ok(meta) = entry.metadata().await {
                if meta.is_file() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let modified = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    entries.push(json!({ "name": name, "bytes": meta.len(), "modified": modified }));
                }
            }
        }
    }
    entries.sort_by(|a, b| {
        b["modified"].as_u64().unwrap_or(0).cmp(&a["modified"].as_u64().unwrap_or(0))
    });
    Json(json!({ "ok": true, "dir": st.dir.to_string_lossy(), "files": entries })).into_response()
}

#[derive(Deserialize)]
struct DownloadQuery {
    name: String,
    token: Option<String>,
}

async fn log_view(State(st): State<Arc<AppState>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Response {
    if let Err(resp) = check(&st, &headers, &q) {
        return resp;
    }
    let lines: Vec<String> = st
        .log
        .lock()
        .map(|l| l.iter().cloned().collect())
        .unwrap_or_default();
    Json(json!({ "ok": true, "count": lines.len(), "lines": lines })).into_response()
}

/// 在电脑上打开接收目录（只执行固定的 open/explorer，路径不含用户输入）。
async fn reveal(State(st): State<Arc<AppState>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Response {
    if let Err(resp) = check(&st, &headers, &q) {
        return resp;
    }
    let dir = st.dir.clone();
    let result = tokio::task::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        let mut cmd = std::process::Command::new("open");
        #[cfg(target_os = "windows")]
        let mut cmd = std::process::Command::new("explorer");
        #[cfg(all(unix, not(target_os = "macos")))]
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(&dir);
        cmd.status().map(|s| s.success()).unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    if result {
        Json(json!({ "ok": true })).into_response()
    } else {
        (StatusCode::INTERNAL_SERVER_ERROR, "无法打开目录").into_response()
    }
}

async fn download(
    State(st): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<DownloadQuery>,
) -> Response {
    let token_q = TokenQuery { token: q.token.clone() };
    if let Err(resp) = check(&st, &headers, &token_q) {
        return resp;
    }
    let name = sanitize(&q.name);
    let path = st.dir.join(&name);
    if !path.starts_with(&st.dir) {
        return (StatusCode::BAD_REQUEST, "非法路径").into_response();
    }
    let data = match tokio::fs::read(&path).await {
        Ok(d) => d,
        Err(_) => return (StatusCode::NOT_FOUND, "文件不存在").into_response(),
    };
    let disposition = format!("attachment; filename*=UTF-8''{}", url_encode(&name));
    (
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        data,
    )
        .into_response()
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// 拒绝非局域网来源。
async fn guard(req: Request<Body>, next: axum::middleware::Next) -> Response {
    let remote = req
        .extensions()
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip());
    match remote {
        Some(ip) if is_private(ip) => next.run(req).await,
        _ => (StatusCode::FORBIDDEN, "只允许局域网访问").into_response(),
    }
}

fn print_qr(url: &str) {
    use qrcode::render::unicode::Dense1x2;
    match qrcode::QrCode::new(url.as_bytes()) {
        Ok(code) => {
            let art = code
                .render::<Dense1x2>()
                .dark_color(Dense1x2::Dark)
                .light_color(Dense1x2::Light)
                .build();
            for line in art.lines() {
                println!("  {line}");
            }
        }
        Err(e) => println!("  （二维码生成失败：{e}）"),
    }
}

fn default_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join("Downloads").join("Raycom 接收")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut port: u16 = 8787;
    let mut dir = default_dir();
    let mut ttl_minutes: u64 = 10;
    let mut fixed_token: Option<String> = None;
    let mut qr_out: Option<PathBuf> = None;
    let mut make_qr: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                if let Some(v) = args.next() {
                    port = v.parse().unwrap_or(port);
                }
            }
            "--dir" => {
                if let Some(v) = args.next() {
                    dir = PathBuf::from(v);
                }
            }
            "--token" => {
                if let Some(v) = args.next() {
                    fixed_token = Some(v);
                }
            }
            "--ttl" => {
                if let Some(v) = args.next() {
                    ttl_minutes = v.parse().unwrap_or(ttl_minutes);
                }
            }
            "--qr" => {
                if let Some(v) = args.next() {
                    qr_out = Some(PathBuf::from(v));
                }
            }
            "--make-qr" => {
                make_qr = args.next();
            }
            _ => {}
        }
    }
    if let Some(url) = make_qr {
        let path = qr_out.unwrap_or_else(|| PathBuf::from("qr.png"));
        let code = qrcode::QrCode::new(url.as_bytes())?;
        let img = code.render::<image::Luma<u8>>().min_dimensions(512, 512).build();
        img.save(&path)?;
        println!("二维码已写入 {}：{url}", path.display());
        return Ok(());
    }

    tokio::fs::create_dir_all(&dir).await?;

    let token = fixed_token.unwrap_or_else(make_token);
    let state = Arc::new(AppState {
        token: token.clone(),
        expires: Instant::now() + Duration::from_secs(ttl_minutes * 60),
        dir: dir.clone(),
        log: Mutex::new(VecDeque::new()),
    });

    let app = Router::new()
        .route("/", get(index))
        .route("/api/upload", post(upload))
        .route("/api/files", get(list))
        .route("/api/download", get(download))
        .route("/api/reveal", get(reveal))
        .route("/api/log", get(log_view))
        .layer(axum::middleware::from_fn(guard))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    let actual = listener.local_addr()?.port();
    let ip = lan_ip().map(|i| i.to_string()).unwrap_or_else(|| "127.0.0.1".into());
    let url = format!("http://{ip}:{actual}/?token={token}");

    println!();
    println!("  Raycom 手机传文件");
    println!("  ─────────────────────────────────────────");
    println!("  手机扫这个码（和电脑在同一个 WiFi 下）：");
    println!();
    print_qr(&url);
    println!();
    println!("  地址：{url}");
    println!("  令牌：{token}（{ttl_minutes} 分钟内有效）");
    println!("  保存到：{}", dir.display());
    if let Some(path) = &qr_out {
        match qrcode::QrCode::new(url.as_bytes()) {
            Ok(code) => {
                let img = code.render::<image::Luma<u8>>().min_dimensions(512, 512).build();
                match img.save(path) {
                    Ok(()) => println!("  二维码图片：{}", path.display()),
                    Err(e) => println!("  二维码图片写入失败：{e}"),
                }
            }
            Err(e) => println!("  二维码生成失败：{e}"),
        }
    }
    println!("  Ctrl+C 结束");
    println!();

    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}
