//! 무거운 파일(statechart 스크립트·가이드 그림·로고)을 처음 쓸 때 받아 캐시 트리에 둔다(moai-usre.4z5).
//!
//! **moai 가 남의 GitHub 저장소에서 파일을 받는 첫 자리다.** 그래서 받는 값을 믿지 않는다.
//! - **URL 은 핀과 MANIFEST 의 `upstream` 칸에서만 짓는다**([`url_of`]) — 사용자가 친 글(`moai pstack path` 의 인자)이 URL 에
//!   들지 않는다. 인자는 표의 줄로 풀린 뒤에야 오고, 그 줄의 `upstream` 이 URL 의 경로가 된다. 마디는 percent-encode 한다
//! - **무결성**: 받은 바이트의 sha256 이 줄과 다르면 그 파일은 트리에 서지 않고 [`Report::skipped`] 에 센다 — `MOAI_PSTACK_URL`
//!   로 덮은 거울이나 가로챈 망이 바이트를 바꿀 수 없다. 그래서 거울에도 같은 견주기가 선다
//! - **크기**: 응답이 줄의 `bytes` 를 넘으면 끊고 버린다(`latest::fetch_with` 의 상한이 그것을 한다) — 끝없이 뱉는 자리에 매달리지 않는다
//! - **쓰기는 [`cache::place`] 한 길이다**: temp 에 쓰고 rename 하므로 반쯤 받은 파일이 트리 이름으로 서지 않고, 두 프로세스가
//!   같은 파일을 받아도 같은 바이트로 끝난다
//!
//! **받는 길은 `latest` 의 것을 쓴다**(`agent_for`·`fetch_with`) — 판 묻기와 `moai update` 가 쓰는 같은 클라이언트다.
//! `User-Agent` 는 `moai/<판>` 하나고 개인 정보를 싣지 않는다. 프록시·사내 망은 `ureq` 의 기본을 따르고 설정을 더하지 않는다.
//! `https` 로 나간 부름이 평문으로 내려가는 것은 그 길의 문이 막는다.
//!
//! **망이 안 닿으면 건너뛴다**(사람의 결정). 한 파일의 실패는 그 파일만 `skipped` 에 세고 나머지는 계속 받는다. 그러나 **망 쪽의
//! 실패**(못 붙음·소켓 끊김·시간 초과·TLS·부름 수 초과, 5xx 를 다시 청해도 안 풀림)가 **아무 성공도 없이 [`TRIP`] 번 이어지면**
//! 남은 파일을 시도하지 않고 같은 까닭으로 건너뛴다 — 안 닿는 망에서 490 파일이 하나씩 시간 끝을 기다리지 않게. 한 번의 끊김(낡은
//! 연결·한 파일의 403)으로는 서지 않는다: 성공이나 서버의 답(404·sha256 불일치)이 오면 셈이 처음으로 돌아간다. 받은 것은 두고,
//! 다시 부르면 빠진 것만 받는다.
//!
//! 트래커가 아니다 — `store::with_write` 와 무관하고 `.moai` 를 열지 않는다. 이 모듈이 부르는 쪽은 [`crate::cmd`] 의 `pstack path` 하나다.

use super::{Entry, PIN_COMMIT, cache};
use crate::latest::{self, Trouble};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// 기본 원천 — raw.githubusercontent 의 파일별 GET. `<기본>/<핀>/<upstream 경로>`.
pub const DEFAULT_BASE: &str = "https://raw.githubusercontent.com/cursor/plugins";

/// 원천을 덮는 환경변수 — 시험이 제 서버를 띄워 붙는 자리이자 거울용이다(`MOAI_API_URL` 과 같은 선례).
pub const ENV_BASE: &str = "MOAI_PSTACK_URL";

/// 동시에 받는 파일 수.
const WORKERS: usize = 8;

/// 파일 하나를 받는 데 기다리는 상한 — 머리부터 몸까지 통째로 잰다. 가장 큰 파일이 0.45MB 라 7KB/s 만 나도 되고, 안 붙는 망은
/// 이 시간 안에 끊는다([`TRIP`] 번이 한꺼번에 시간을 다 쓰니 첫 부름이 이 상한 하나로 선다).
const TIMEOUT: Duration = Duration::from_secs(60);

/// 성공 없이 망 쪽 실패가 이만큼 이어지면 남은 파일을 건너뛴다 — 동시에 받는 수와 같아, 일꾼이 한 번씩 다 실패한 때다.
const TRIP: usize = WORKERS;

/// 이번에 쓸 원천 — `MOAI_PSTACK_URL` 이 비지 않았으면 그것(끝의 `/` 는 뗀다), 아니면 [`DEFAULT_BASE`].
pub fn base_from(env: Option<String>) -> String {
    match env.map(|v| v.trim().trim_end_matches('/').to_owned()) {
        Some(v) if !v.is_empty() => v,
        _ => DEFAULT_BASE.to_owned(),
    }
}

pub fn base() -> String {
    base_from(std::env::var(ENV_BASE).ok())
}

/// 한 마디를 percent-encode 한다 — 비예약 문자(`A-Za-z0-9-._~`) 말고는 모두 `%XX` 다.
fn encode(part: &str) -> String {
    let mut out = String::with_capacity(part.len());
    for b in part.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 한 줄을 받을 URL — `<원천>/<커밋>/<upstream 경로>`. **핀과 표의 칸에서만 짓는다.**
pub fn url_of(base: &str, commit: &str, e: &Entry) -> String {
    let path: Vec<String> = e.upstream.split('/').map(encode).collect();
    format!("{}/{}/{}", base.trim_end_matches('/'), commit, path.join("/"))
}

/// 아직 안 받은 줄들 — 트리에 sha256 이 맞는 파일이 없는 것. **망을 안 부른다.** 바이트는 맞는데 실행 비트만 잃은 파일은 여기서
/// 그 자리에서 고친다(다시 받을 까닭이 없다).
pub fn pending(entries: &[&'static Entry], root: &Path) -> Vec<&'static Entry> {
    let mut out = Vec::new();
    for &e in entries {
        match cache::fetched(root, e) {
            None => out.push(e),
            Some(bytes) if cache::lost_exec_bit(root, e) => {
                if cache::place(root, e, &bytes).is_err() {
                    out.push(e);
                }
            }
            Some(_) => {}
        }
    }
    out
}

/// 받은 결과 — 둘 다 경로 차례다.
#[derive(Debug, Default)]
pub struct Report {
    pub fetched: Vec<&'static str>,
    /// (경로, 까닭) — 못 받은 줄. 시도하지 않고 건너뛴 줄도 같은 까닭을 단다.
    pub skipped: Vec<(&'static str, String)>,
}

/// 한 파일의 실패 — `host` 는 이 파일만이 아니라 망 자체가 안 된다는 뜻이다.
struct Failure {
    host: bool,
    why: String,
}

fn failure(w: &latest::Why) -> Failure {
    let said = crate::text::one_line(&w.said);
    let why = match w.kind {
        // `fetch_with` 가 읽는 것은 바이트뿐이라 이 갈래는 우리가 건 상한에 걸린 것이다.
        Trouble::Garbled => "the response is larger than the manifest says".to_owned(),
        _ if said.is_empty() => w.kind.name().to_owned(),
        // `said` 가 이미 `http status: 503` 이라 갈래 이름을 또 붙이면 `http: http status` 가 된다.
        Trouble::Http => said,
        _ => format!("{}: {said}", w.kind.name()),
    };
    let host = matches!(w.kind, Trouble::Offline | Trouble::Timeout | Trouble::Tls | Trouble::RateLimited);
    Failure { host, why }
}

/// 서버가 잠깐 못 낸 답(5xx)인가 — 같은 파일을 다시 청하면 풀린다. 4xx 는 그 파일이 없거나 막힌 것이라 다시 청하지 않는다.
/// 상태 코드는 [`latest::Why`] 에 따로 없고 `ureq` 가 지은 글(`http status: 503`)에만 있다.
fn is_server_hiccup(w: &latest::Why) -> bool {
    w.kind == Trouble::Http && w.said.starts_with("http status: 5")
}

/// 5xx 를 만났을 때 같은 파일을 더 청하는 횟수와 첫 기다림. raw.githubusercontent 는 여덟 갈래로 몰아 받으면 몇 파일에 503 을
/// 낸다(라이브에서 496 중 7 — 곧바로 다시 청하면 200 이다).
const RETRIES: u32 = 3;
const BACKOFF: Duration = Duration::from_millis(300);

/// 한 파일을 받아 sha256 을 견주고 트리에 둔다.
fn one(agent: &ureq::Agent, e: &Entry, root: &Path, base: &str) -> Result<(), Failure> {
    if e.upstream.is_empty() {
        return Err(Failure { host: false, why: "the table has no upstream path for it".to_owned() });
    }
    let url = url_of(base, PIN_COMMIT, e);
    // 상한은 줄의 바이트 **하나 위**다 — ureq 의 상한은 다 읽은 뒤 EOF 를 확인하는 읽기에서도 걸려, 딱 맞는 크기의 답이 막힌다.
    // 그래서 한 바이트라도 더 오면 상한에 걸려 버려지고, 딱 맞는 답은 지나 sha256 으로 간다.
    let mut tries = 0;
    let bytes = loop {
        match latest::fetch_with(agent, &url, e.len + 1, "*/*") {
            Ok(bytes) => break bytes,
            Err(w) if is_server_hiccup(&w) && tries < RETRIES => {
                tries += 1;
                std::thread::sleep(BACKOFF * tries);
            }
            // 다시 청해도 5xx 면 서버나 길 위의 프록시 쪽 문제라 망 쪽 실패로 센다([`TRIP`]).
            Err(w) => return Err(Failure { host: failure(&w).host || is_server_hiccup(&w), ..failure(&w) }),
        }
    };
    if cache::sha256_hex(&bytes) != e.sha256 {
        return Err(Failure { host: false, why: "the sha256 differs from the manifest — not kept".to_owned() });
    }
    cache::place(root, e, &bytes).map_err(|e| Failure { host: false, why: crate::text::one_line(&e.to_string()) })
}

/// `entries` 를 `base` 에서 받아 `root` 아래에 둔다. 부르는 쪽이 [`pending`] 으로 이미 있는 것을 걸렀다고 본다.
pub fn fetch(entries: &[&'static Entry], root: &Path, base: &str) -> Report {
    let agent = latest::agent_for(base, TIMEOUT);
    let next = AtomicUsize::new(0);
    // 망 자체가 안 될 때 처음 만난 까닭 — 이 뒤로는 시도하지 않는다.
    let down: Mutex<Option<String>> = Mutex::new(None);
    // 성공 없이 이어진 망 쪽 실패의 수.
    let streak = AtomicUsize::new(0);
    let done: Mutex<Vec<(&'static Entry, Result<(), String>)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(entries.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&e) = entries.get(i) else { break };
                    let stopped = down.lock().unwrap_or_else(|p| p.into_inner()).clone();
                    let result = match stopped {
                        Some(why) => Err(why),
                        None => {
                            one(&agent, e, root, base).inspect(|()| streak.store(0, Ordering::Relaxed)).map_err(|f| {
                                if !f.host {
                                    // 서버가 답했으니 망은 산다.
                                    streak.store(0, Ordering::Relaxed);
                                } else if streak.fetch_add(1, Ordering::Relaxed) + 1 >= TRIP {
                                    down.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(|| f.why.clone());
                                }
                                f.why
                            })
                        }
                    };
                    done.lock().unwrap_or_else(|p| p.into_inner()).push((e, result));
                }
            });
        }
    });
    let mut report = Report::default();
    for (e, result) in done.into_inner().unwrap_or_else(|p| p.into_inner()) {
        match result {
            Ok(()) => report.fetched.push(e.path),
            Err(why) => report.skipped.push((e.path, why)),
        }
    }
    report.fetched.sort_unstable();
    report.skipped.sort_unstable();
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pstack::{ENTRIES, Kind};
    use crate::scratch::Scratch;
    use std::collections::HashMap;
    use std::io::{BufRead as _, BufReader, Read as _, Write as _};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    /// 로컬 서버 — 요청 경로를 세고, 경로마다 정한 답을 낸다. 망을 쓰지 않는다.
    struct Server {
        addr: SocketAddr,
        seen: Arc<Mutex<Vec<String>>>,
        stop: Arc<AtomicBool>,
    }

    impl Server {
        fn start(files: HashMap<String, Vec<u8>>) -> Server {
            Server::start_flaky(files, 0)
        }

        /// 처음 `flaky` 번의 요청에 503 을 내는 서버 — 서버가 잠깐 못 낸 답을 흉내 낸다.
        fn start_flaky(files: HashMap<String, Vec<u8>>, flaky: usize) -> Server {
            Server::start_with(files, flaky, 503)
        }

        /// 처음 `flaky` 번의 요청에 `status` 로 답한다 — `0` 이면 아무것도 안 쓰고 연결을 끊는다.
        fn start_with(files: HashMap<String, Vec<u8>>, flaky: usize, status: u16) -> Server {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let seen = Arc::new(Mutex::new(Vec::new()));
            let stop = Arc::new(AtomicBool::new(false));
            let files = Arc::new(files);
            let left = Arc::new(AtomicUsize::new(flaky));
            let (seen2, stop2) = (seen.clone(), stop.clone());
            std::thread::spawn(move || {
                for conn in listener.incoming() {
                    if stop2.load(Ordering::Relaxed) {
                        break;
                    }
                    let Ok(conn) = conn else { continue };
                    let (files, seen, left) = (files.clone(), seen2.clone(), left.clone());
                    std::thread::spawn(move || serve(conn, &files, &seen, &left, status));
                }
            });
            Server { addr, seen, stop }
        }

        fn base(&self) -> String {
            format!("http://{}/base", self.addr)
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

    fn serve(
        conn: TcpStream,
        files: &HashMap<String, Vec<u8>>,
        seen: &Mutex<Vec<String>>,
        flaky: &AtomicUsize,
        status: u16,
    ) {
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
        seen.lock().unwrap().push(path.clone());
        let mut conn = conn;
        let hiccup = flaky.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_ok();
        if hiccup && status == 0 {
            return; // 답 없이 끊는다 — 두 손잡이를 다 놓아 연결이 닫힌다.
        }
        let _ = match files.get(&path).filter(|_| !hiccup) {
            Some(body) => {
                let _ = write!(conn, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                conn.write_all(body)
            }
            None if hiccup => {
                write!(conn, "HTTP/1.1 {status} Hiccup\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            }
            None => write!(conn, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        };
        let _ = conn.flush();
        let mut sink = Vec::new();
        let _ = reader.read_to_end(&mut sink);
    }

    /// 이 시험이 지은 줄 — 진짜 표의 `cache` 줄은 바이트를 몰라 본문을 서버에 줄 수 없다. 줄을 새어 `'static` 로 만든다.
    fn row(path: &str, upstream: &str, body: &[u8], mode: u32) -> &'static Entry {
        Box::leak(Box::new(Entry {
            path: Box::leak(path.to_owned().into_boxed_str()),
            upstream: Box::leak(upstream.to_owned().into_boxed_str()),
            bytes: None,
            len: body.len() as u64,
            sha256: Box::leak(cache::sha256_hex(body).into_boxed_str()),
            mode,
            kind: Kind::Cache,
        }))
    }

    /// 줄 셋과 그것을 `/base/<핀>/<upstream>` 으로 내는 서버.
    fn fixture() -> (Vec<&'static Entry>, Server, HashMap<String, Vec<u8>>) {
        let bodies: Vec<(&str, &str, Vec<u8>, u32)> = vec![
            (
                "pstack/skills/statechart/scripts/statechart",
                "harness/x/scripts/statechart",
                b"#!/bin/sh\necho hi\n".to_vec(),
                0o755,
            ),
            ("pstack/skills/statechart/scripts/a b.ts", "harness/x/scripts/a b.ts", vec![7u8; 5000], 0o644),
            ("pstack/docs/guide/images/one.jpg", "harness/x/docs/guide/images/one.jpg", (0..=255u8).collect(), 0o644),
        ];
        let mut served = HashMap::new();
        let mut rows = Vec::new();
        for (path, upstream, body, mode) in &bodies {
            let e = row(path, upstream, body, *mode);
            served.insert(
                format!("/base/{PIN_COMMIT}/{}", e.upstream.split('/').map(encode).collect::<Vec<_>>().join("/")),
                body.clone(),
            );
            rows.push(e);
        }
        (rows, Server::start(served.clone()), served)
    }

    #[test]
    fn the_default_source_is_raw_githubusercontent_at_the_pin() {
        let e = ENTRIES.iter().find(|e| e.kind == Kind::Cache).unwrap();
        let url = url_of(&base_from(None), PIN_COMMIT, e);
        assert_eq!(url, format!("https://raw.githubusercontent.com/cursor/plugins/{PIN_COMMIT}/{}", e.upstream));
        // 빈 값·공백은 기본이고, 끝의 `/` 는 뗀다.
        assert_eq!(base_from(Some(String::new())), DEFAULT_BASE);
        assert_eq!(base_from(Some("  ".to_owned())), DEFAULT_BASE);
        assert_eq!(base_from(Some("http://127.0.0.1:9/m/".to_owned())), "http://127.0.0.1:9/m");
    }

    #[test]
    fn the_url_is_built_from_the_pin_and_the_table_only_and_encodes_each_part() {
        let e = row("pstack/x y/é#?.md", "harness/pstack/x y/é#?.md", b"x", 0o644);
        assert_eq!(url_of("http://h/b", "abc", e), "http://h/b/abc/harness/pstack/x%20y/%C3%A9%23%3F.md");
        // 겹쳐 쓴 `..` 도 마디 하나로만 풀린다 — 표가 막은 것이지만 URL 쪽에서도 `/` 를 넘지 못한다.
        let odd = row("a", "a/..%2f/b", b"x", 0o644);
        assert_eq!(url_of("http://h", "c", odd), "http://h/c/a/..%252f/b");
    }

    #[test]
    fn a_fetch_places_every_file_with_its_bytes_and_modes_and_the_second_call_asks_nothing() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        assert_eq!(pending(&rows, &root).len(), 3);
        let got = fetch(&rows, &root, &server.base());
        assert!(got.skipped.is_empty(), "{:?}", got.skipped);
        assert_eq!(got.fetched.len(), 3);
        assert_eq!(server.requests().len(), 3);
        for e in &rows {
            let bytes = cache::fetched(&root, e).unwrap_or_else(|| panic!("{} was not placed", e.path));
            assert_eq!(cache::sha256_hex(&bytes), e.sha256);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                let mode = std::fs::metadata(cache::at(&root, e.path)).unwrap().permissions().mode();
                assert_eq!(mode & 0o100 != 0, e.mode & 0o100 != 0, "{}: {mode:o}", e.path);
            }
        }
        // 다 받은 뒤에는 걸러낼 것이 없고, 요청이 하나도 안 나간다.
        assert!(pending(&rows, &root).is_empty());
        assert_eq!(server.requests().len(), 3);
        // 부모 디렉터리에 temp 가 남지 않는다.
        for e in &rows {
            let dir = cache::at(&root, e.path).parent().unwrap().to_path_buf();
            let names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|d| d.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert!(names.iter().all(|n| !n.ends_with(".tmp")), "{names:?}");
        }
    }

    #[test]
    fn one_changed_byte_keeps_that_file_out_of_the_tree() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, mut served) = fixture();
        // 둘째 파일만 바이트 하나를 바꿔 내는 서버.
        let bad_url = served.keys().find(|k| k.ends_with("a%20b.ts")).unwrap().clone();
        served.get_mut(&bad_url).unwrap()[100] ^= 1;
        let server = Server::start(served);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.fetched.len(), 2);
        assert_eq!(got.skipped.len(), 1);
        assert_eq!(got.skipped[0].0, "pstack/skills/statechart/scripts/a b.ts");
        assert!(got.skipped[0].1.contains("sha256"), "{:?}", got.skipped);
        assert!(!cache::at(&root, rows[1].path).exists(), "the altered file never stood in the tree");
        let dir = cache::at(&root, rows[1].path).parent().unwrap().to_path_buf();
        let names: Vec<String> =
            std::fs::read_dir(dir).unwrap().map(|d| d.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["statechart".to_owned()], "no temp beside it: {names:?}");
        // 다시 부르면 빠진 것만 다시 받는다.
        assert_eq!(pending(&rows, &root).len(), 1);
    }

    #[test]
    fn a_response_larger_than_the_manifest_bytes_is_cut_and_dropped() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, mut served) = fixture();
        for body in served.values_mut() {
            body.extend(std::iter::repeat_n(0u8, 10_000));
        }
        let server = Server::start(served);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert!(got.fetched.is_empty(), "{:?}", got.fetched);
        assert_eq!(got.skipped.len(), 3);
        assert!(got.skipped.iter().all(|(_, why)| why.contains("larger")), "{:?}", got.skipped);
        assert!(rows.iter().all(|e| !cache::at(&root, e.path).exists()));
    }

    #[test]
    fn a_closed_port_skips_everything_with_one_reason() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, _) = fixture();
        // 닫힌 포트 — 잡았다 놓은 자리.
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &format!("http://{closed}/base"));
        assert!(got.fetched.is_empty());
        assert_eq!(got.skipped.len(), 3);
        let first = &got.skipped[0].1;
        assert!(got.skipped.iter().all(|(_, why)| why == first), "one reason for all: {:?}", got.skipped);
        assert!(first.starts_with("offline"), "{first}");
    }

    #[test]
    fn a_missing_file_is_that_files_trouble_only() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, mut served) = fixture();
        let gone = served.keys().find(|k| k.ends_with("one.jpg")).unwrap().clone();
        served.remove(&gone);
        let server = Server::start(served);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.fetched.len(), 2);
        assert_eq!(got.skipped.len(), 1);
        assert!(got.skipped[0].1.starts_with("http"), "{:?}", got.skipped);
        assert_eq!(server.requests().len(), 3, "a 404 does not stop the others");
    }

    #[test]
    fn eight_fetchers_at_once_end_with_the_same_whole_files_and_no_temp() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let base = server.base();
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let got = fetch(&rows, &root, &base);
                    assert!(got.skipped.is_empty(), "{:?}", got.skipped);
                });
            }
        });
        for e in &rows {
            assert!(cache::fetched(&root, e).is_some(), "{}", e.path);
            let dir = cache::at(&root, e.path).parent().unwrap().to_path_buf();
            let names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|d| d.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert!(names.iter().all(|n| !n.ends_with(".tmp")), "{names:?}");
        }
    }

    #[test]
    fn a_file_somebody_changed_is_not_read_as_fetched_and_is_fetched_again() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        assert!(fetch(&rows, &root, &server.base()).skipped.is_empty());
        std::fs::write(cache::at(&root, rows[2].path), b"edited by hand").unwrap();
        assert!(cache::fetched(&root, rows[2]).is_none(), "changed bytes are not handed out");
        assert_eq!(pending(&rows, &root).len(), 1);
        assert!(fetch(&rows, &root, &server.base()).skipped.is_empty());
        assert!(cache::fetched(&root, rows[2]).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn a_script_that_lost_its_exec_bit_is_mended_in_place_without_a_request() {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        fetch(&rows, &root, &server.base());
        let path = cache::at(&root, rows[0].path);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(pending(&rows, &root).is_empty());
        assert_ne!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o100, 0);
        assert_eq!(server.requests().len(), 3);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_where_a_directory_of_the_tree_belongs_is_not_followed() {
        let scratch = Scratch::new("pstack-fetch");
        let outside = Scratch::new("pstack-fetch-outside");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        std::fs::create_dir_all(root.join("pstack").join("skills")).unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("pstack").join("skills").join("statechart")).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert!(got.skipped.is_empty(), "{:?}", got.skipped);
        assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0, "nothing was written through the link");
        assert!(cache::fetched(&root, rows[0]).is_some());
    }

    #[test]
    fn a_directory_where_a_file_belongs_is_that_files_trouble_and_nothing_is_removed() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let root = scratch.path().join("tree");
        let blocker = cache::at(&root, rows[2].path);
        std::fs::create_dir_all(&blocker).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.fetched.len(), 2);
        assert_eq!(got.skipped.len(), 1, "{:?}", got.skipped);
        assert!(blocker.is_dir());
    }

    #[test]
    fn the_unpacking_repair_keeps_a_fetched_file_and_never_counts_it() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, server, _) = fixture();
        let base = scratch.path().join("pstack");
        let tree = cache::materialize(&base).unwrap();
        assert!(fetch(&rows, &tree.root, &server.base()).skipped.is_empty());
        // 풀기가 다시 불려도(고치기) 받은 파일은 그대로고, 쓴 것도 없다.
        let again = cache::materialize(&base).unwrap();
        assert_eq!(again.wrote, 0);
        assert!(rows.iter().all(|e| cache::fetched(&tree.root, e).is_some()));
        assert_eq!(server.requests().len(), 3);
    }

    #[test]
    fn a_503_is_asked_again_and_a_404_is_not() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, served) = fixture();
        // 처음 두 요청이 503 — 그 파일들은 다시 청해 받는다.
        let server = Server::start_flaky(served.clone(), 2);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert!(got.skipped.is_empty(), "{:?}", got.skipped);
        assert_eq!(server.requests().len(), 5, "three files and two retries: {:?}", server.requests());
        // 404 는 다시 청하지 않는다 — 요청이 파일 수와 같다.
        let mut served = served;
        let gone = served.keys().find(|k| k.ends_with("one.jpg")).unwrap().clone();
        served.remove(&gone);
        let server = Server::start(served);
        let root = scratch.path().join("tree2");
        std::fs::create_dir(&root).unwrap();
        assert_eq!(fetch(&rows, &root, &server.base()).skipped.len(), 1);
        assert_eq!(server.requests().len(), 3);
    }

    #[test]
    fn a_server_that_keeps_saying_503_ends_as_that_files_trouble_after_a_few_asks() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, served) = fixture();
        let server = Server::start_flaky(served, 1000);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows[..1], &root, &server.base());
        assert_eq!(got.skipped.len(), 1);
        assert!(got.skipped[0].1.contains("503"), "{:?}", got.skipped);
        assert_eq!(server.requests().len(), 1 + RETRIES as usize);
    }

    /// 이 시험이 지은 줄 `n` 개 — 서버에 없는 파일이라 어느 줄도 받아지지 않는다.
    fn many_rows(n: usize) -> Vec<&'static Entry> {
        (0..n).map(|i| row(&format!("pstack/x/f{i}"), &format!("up/f{i}"), b"x", 0o644)).collect()
    }

    #[test]
    fn a_run_of_network_side_failures_stops_the_rest_from_being_asked() {
        let scratch = Scratch::new("pstack-fetch");
        let rows = many_rows(100);
        // 모든 요청에 429 — 부름 수를 다 태운 서버다.
        let server = Server::start_with(HashMap::new(), usize::MAX, 429);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.skipped.len(), 100);
        let first = &got.skipped[0].1;
        assert!(first.starts_with("rate_limited") && got.skipped.iter().all(|(_, why)| why == first), "{first}");
        // 여덟 번 이어진 뒤에는 청하지 않는다 — 날고 있던 요청까지 쳐도 백을 한참 밑돈다.
        assert!(server.requests().len() <= 2 * TRIP, "{} requests", server.requests().len());
    }

    #[test]
    fn a_5xx_that_never_clears_trips_the_run_after_a_few_files_not_after_all_of_them() {
        let scratch = Scratch::new("pstack-fetch");
        let rows = many_rows(60);
        let server = Server::start_with(HashMap::new(), usize::MAX, 503);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.skipped.len(), 60);
        assert!(got.skipped[0].1.contains("503"), "{:?}", got.skipped[0]);
        // 한 파일이 1 + RETRIES 번 청한다. 여덟이 이어진 뒤에 서므로 날고 있던 것까지 해서 두 배 안이다.
        assert!(server.requests().len() <= 2 * TRIP * (1 + RETRIES as usize), "{} requests", server.requests().len());
    }

    #[test]
    fn one_dropped_connection_costs_one_file_and_not_the_run() {
        let scratch = Scratch::new("pstack-fetch");
        let (rows, _server, served) = fixture();
        // 처음 한 요청은 답 없이 끊긴다(낡은 연결·한 번의 리셋).
        let server = Server::start_with(served, 1, 0);
        let root = scratch.path().join("tree");
        std::fs::create_dir(&root).unwrap();
        let got = fetch(&rows, &root, &server.base());
        assert_eq!(got.skipped.len(), 1, "{:?}", got.skipped);
        assert_eq!(got.fetched.len(), 2);
        assert_eq!(server.requests().len(), 3);
    }
}
