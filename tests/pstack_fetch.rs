// `moai pstack path` 가 무거운 파일을 받는 길의 시험(moai-usre.4z5). **망을 쓰지 않는다** — 로컬 서버(127.0.0.1:0)와 닫힌 포트뿐이다.
//
// 진짜 표의 `cache` 줄은 바이트를 몰라서 시험 서버가 "맞는 답"을 낼 수 없다. 그래서 여기서는 **받으면 안 되는 것**(바이트가 다른
// 답·표를 넘는 답·닫힌 원천)과 **무엇을 부르는가**(URL·요청 수)를 바이너리로 시험하고, 맞는 답을 받아 두는 쪽은 `src/pstack/fetch.rs`
// 의 단위 시험이 지은 줄로 시험한다. 진짜 GitHub 에서 맞는 바이트를 받는 것은 라이브 확인이다.
#[path = "../build/pstack.rs"]
mod pstack;

use pstack::{Where, parse_manifest, parse_pin};
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const BIN: &str = env!("CARGO_BIN_EXE_moai");

fn vendor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/cursor-plugins")
}

fn manifest() -> Vec<pstack::Row> {
    parse_manifest(&std::fs::read_to_string(vendor().join("MANIFEST.tsv")).unwrap()).unwrap()
}

fn commit() -> String {
    parse_pin(&std::fs::read_to_string(vendor().join("PIN")).unwrap()).unwrap().commit
}

struct Bare(PathBuf);

impl Bare {
    fn new(name: &str) -> Bare {
        // 시각만으로는 겹친다 — macOS 의 `SystemTime` 은 마이크로초 단위라, 같은 이름을 쓰는 시험이 나란히 같은 순간에
        // 부르면 한 자리가 된다(PR #93 의 macOS CI, moai-33db). 프로세스 안 번호를 함께 단다.
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "moai-pstack-fetch-{}-{}-{}-{name}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        Bare(dir)
    }
}

impl Drop for Bare {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn at(root: &Path, tree_path: &str) -> PathBuf {
    tree_path.split('/').fold(root.to_path_buf(), |p, c| p.join(c))
}

/// 부름 하나 — 원천은 `source` 로 덮고 캐시는 scratch 다.
fn run(cwd: &Path, cache: &Path, source: &str, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(cwd)
        .env("MOAI_CONFIG", cwd.join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env("NO_COLOR", "1")
        .env("MOAI_PSTACK_URL", source)
        .env("XDG_CACHE_HOME", cache)
        .env("HOME", cache)
        .env("USERPROFILE", cache)
        .output()
        .expect("moai 를 실행하지 못했다")
}

fn closed_url() -> String {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    format!("http://127.0.0.1:{port}/mirror")
}

/// 무엇을 청하든 정해 둔 바이트를 내는 서버 — 요청 경로를 센다.
struct Server {
    addr: SocketAddr,
    seen: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
}

impl Server {
    fn start(body: Vec<u8>) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let body = Arc::new(body);
        let (seen2, stop2) = (seen.clone(), stop.clone());
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(conn) = conn else { continue };
                let (body, seen) = (body.clone(), seen2.clone());
                std::thread::spawn(move || answer(conn, &body, &seen));
            }
        });
        Server { addr, seen, stop }
    }

    fn url(&self) -> String {
        format!("http://{}/mirror", self.addr)
    }

    fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.addr);
    }
}

fn answer(conn: TcpStream, body: &[u8], seen: &Mutex<Vec<String>>) {
    let mut reader = BufReader::new(conn.try_clone().unwrap());
    let mut head = String::new();
    if reader.read_line(&mut head).unwrap_or(0) == 0 {
        return;
    }
    let path = head.split_whitespace().nth(1).unwrap_or("").to_owned();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
    }
    seen.lock().unwrap().push(path);
    let mut conn = conn;
    // 큰 답은 받는 쪽이 끊으면 쓰기가 실패한다 — 그것은 시험이 아니라 서버의 일이라 무시한다.
    let _ = write!(conn, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = conn.write_all(body);
    let _ = conn.flush();
}

fn cache_rows_under(dir: &str) -> Vec<pstack::Row> {
    let head = format!("{dir}/");
    manifest().into_iter().filter(|r| r.kind == Where::Cache && r.path.starts_with(&head)).collect()
}

/// 트리 어디에도 temp 가 없고(`*.tmp`), 부모의 이름이 열쇠 하나뿐이다.
fn assert_no_temp_anywhere(cache: &Path) {
    let mut stack = vec![cache.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let e = e.unwrap();
            let name = e.file_name().to_string_lossy().into_owned();
            assert!(!name.ends_with(".tmp"), "a temp file was left: {}", e.path().display());
            if e.file_type().unwrap().is_dir() {
                stack.push(e.path());
            }
        }
    }
}

fn skipped_lines(err: &str) -> Vec<&str> {
    err.lines().filter(|l| l.starts_with("Skipped:")).collect()
}

#[test]
fn a_server_that_changes_the_bytes_puts_nothing_in_the_tree_and_the_run_still_exits_zero() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let server = Server::start(b"not what the manifest says".to_vec());
    let got = run(&dir.0, &cache.0, &server.url(), &["pstack", "path", "skills/statechart"]);
    assert!(got.status.success(), "{}", text(&got.stderr));
    let err = text(&got.stderr);
    let rows = cache_rows_under("pstack/skills/statechart");
    assert!(rows.len() > 400, "{}", rows.len());
    // 받는 중 한 줄과 못 받은 것 한 줄 — 파일마다 한 줄이 아니다.
    assert_eq!(err.lines().filter(|l| l.starts_with("Fetching:")).count(), 1, "{err}");
    let skipped = skipped_lines(&err);
    assert_eq!(skipped.len(), 1, "{err}");
    assert!(skipped[0].contains(&format!("({} files)", rows.len())) && skipped[0].contains("sha256"), "{err}");
    // stdout 은 경로 한 줄 그대로다.
    let out = text(&got.stdout);
    assert_eq!(out.matches('\n').count(), 1, "{out:?}");
    let root = PathBuf::from(out.trim_end()).parent().unwrap().parent().unwrap().parent().unwrap().to_path_buf();
    for r in &rows {
        assert!(!at(&root, &r.path).exists(), "{} stood in the tree with the wrong bytes", r.path);
    }
    assert_no_temp_anywhere(&cache.0);
    // 줄마다 한 번씩 청했고, 경로는 핀과 MANIFEST 의 `upstream` 칸에서만 지어졌다.
    let mut asked = server.requests();
    asked.sort();
    let mut want: Vec<String> = rows.iter().map(|r| format!("/mirror/{}/{}", commit(), r.upstream)).collect();
    want.sort();
    assert_eq!(asked, want);
}

#[test]
fn a_response_bigger_than_the_manifest_says_is_dropped() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let server = Server::start(vec![0u8; 3_000_000]);
    let got = run(&dir.0, &cache.0, &server.url(), &["pstack", "path", "pstack/assets/logo.png", "--json"]);
    assert!(got.status.success(), "{}", text(&got.stderr));
    let out = text(&got.stdout);
    assert!(out.contains(r#""fetched":[]"#) && out.contains("larger than the manifest"), "{out}");
    let logo = at(&cache.0, "moai");
    let mut found = Vec::new();
    let mut stack = vec![logo];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let e = e.unwrap();
            if e.file_name() == "logo.png" {
                found.push(e.path());
            }
            if e.file_type().unwrap().is_dir() {
                stack.push(e.path());
            }
        }
    }
    assert!(found.is_empty(), "{found:?}");
    assert_no_temp_anywhere(&cache.0);
}

#[test]
fn a_closed_source_gives_one_skipped_line_and_exit_zero_and_the_path() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let source = closed_url();
    let started = std::time::Instant::now();
    let got = run(&dir.0, &cache.0, &source, &["pstack", "path", "skills/statechart"]);
    assert!(got.status.success(), "{}", text(&got.stderr));
    let err = text(&got.stderr);
    let skipped = skipped_lines(&err);
    assert_eq!(skipped.len(), 1, "one line, not one per file: {err}");
    assert!(skipped[0].contains("offline"), "{err}");
    assert!(text(&got.stdout).trim_end().ends_with("statechart"), "{}", text(&got.stdout));
    assert!(started.elapsed() < std::time::Duration::from_secs(20), "the closed port did not stop the run early");
    // 같은 부름을 다시 해도 같은 한 줄이고, 아무 것도 남지 않는다.
    let again = run(&dir.0, &cache.0, &source, &["pstack", "path", "skills/statechart"]);
    assert!(again.status.success());
    assert_eq!(skipped_lines(&text(&again.stderr)).len(), 1);
    assert_no_temp_anywhere(&cache.0);
    // `assets` 도 같다.
    let assets = run(&dir.0, &cache.0, &source, &["pstack", "path", "assets"]);
    assert!(assets.status.success());
    assert_eq!(skipped_lines(&text(&assets.stderr)).len(), 1);
}

#[test]
fn a_path_that_names_nothing_heavy_asks_nobody() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let server = Server::start(b"x".to_vec());
    for args in [&["pstack", "path"][..], &["pstack", "path", "poteto-mode"], &["pstack", "path", "skills/poteto-mode"]]
    {
        let got = run(&dir.0, &cache.0, &server.url(), args);
        assert!(got.status.success(), "{args:?}: {}", text(&got.stderr));
        assert!(text(&got.stderr).is_empty(), "{args:?}: {}", text(&got.stderr));
    }
    assert!(server.requests().is_empty(), "{:?}", server.requests());
}

#[test]
fn two_processes_at_once_leave_the_same_tree_and_no_temp() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let server = Server::start(b"wrong".to_vec());
    let outs: Vec<Output> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..2)
            .map(|_| s.spawn(|| run(&dir.0, &cache.0, &server.url(), &["pstack", "path", "docs/guide/images"])))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(outs.iter().all(|o| o.status.success()));
    assert_eq!(text(&outs[0].stdout), text(&outs[1].stdout));
    assert_no_temp_anywhere(&cache.0);
}

#[test]
fn ls_says_whether_each_cache_file_was_fetched_and_only_cache_rows_say_it() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let source = closed_url();
    let human = run(&dir.0, &cache.0, &source, &["pstack", "ls", "pstack/assets"]);
    assert!(human.status.success());
    let body = text(&human.stdout);
    assert!(body.lines().all(|l| l.ends_with("cache  missing") || l.ends_with("embed")), "{body}");
    assert!(body.contains("cache  missing"), "{body}");
    let json = text(&run(&dir.0, &cache.0, &source, &["pstack", "ls", "--json"]).stdout);
    assert!(json.contains(r#""where":"cache","fetched":false"#), "{json}");
    // 품은 줄에는 `fetched` 키가 없다.
    assert!(json.contains(r#""where":"embed"}"#), "{json}");
    // `ls` 는 아무것도 안 쓴다.
    assert!(!cache.0.join("moai").exists());
}

#[test]
fn show_of_a_cache_file_that_was_not_fetched_points_at_path_and_prints_nothing() {
    let (dir, cache) = (Bare::new("cwd"), Bare::new("cache"));
    let got = run(&dir.0, &cache.0, &closed_url(), &["pstack", "show", "pstack/assets/logo.png"]);
    assert!(!got.status.success());
    assert!(got.stdout.is_empty());
    assert!(text(&got.stderr).contains("moai pstack path"), "{}", text(&got.stderr));
}
