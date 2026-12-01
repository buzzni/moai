// `moai pstack` 가 품은 글의 계약을 시험한다(moai-usre.2tn). 순수 함수(`build/pstack.rs`)는 `#[path]` 로 직접 부르고,
// 명령은 바이너리를 실제로 돌린다 — dev-dependency 없이, sha256 도 그 파일의 것으로 잰다.
#[path = "../build/pstack.rs"]
mod pstack;

use pstack::{Where, check_path, digest, parse_manifest, parse_pin, sha256_hex, verify_bytes};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_moai");

fn vendor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/cursor-plugins")
}

fn manifest() -> Vec<pstack::Row> {
    let text = std::fs::read_to_string(vendor().join("MANIFEST.tsv")).unwrap();
    parse_manifest(&text).unwrap()
}

/// `src/pstack/overlay/` 아래 품는 파일 수 — build.rs 의 걷기와 같은 규칙(`pstack::is_junk` 는 센 것이 아니다).
fn overlay_files(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    rd.filter_map(Result::ok)
        .map(|e| {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                overlay_files(&e.path())
            } else {
                usize::from(!pstack::is_junk(&e.file_name().to_string_lossy()))
            }
        })
        .sum()
}

/// 트래커가 없는 빈 디렉터리 — 이 명령은 트래커를 안 찾는다는 것도 함께 시험한다.
struct Bare(PathBuf);

impl Bare {
    fn new(name: &str) -> Bare {
        // 시각만으로는 겹친다 — macOS 의 `SystemTime` 은 마이크로초 단위라, 같은 이름을 쓰는 시험이 나란히 같은 순간에
        // 부르면 한 자리가 된다(PR #93 의 macOS CI, moai-33db). 프로세스 안 번호를 함께 단다.
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "moai-pstack-{}-{}-{}-{name}",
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

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .env("MOAI_CONFIG", dir.join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env("NO_COLOR", "1")
        // `ls` 는 받아 둔 파일이 있나 캐시를 읽는다 — 사람의 `~/.cache` 를 읽지 않게 없는 자리로 돌린다.
        .env("XDG_CACHE_HOME", dir.join("no-such-cache"))
        .env("HOME", dir.join("no-such-home"))
        .env("USERPROFILE", dir.join("no-such-home"))
        .output()
        .expect("moai 를 실행하지 못했다")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

// ---- 순수 함수 ----------------------------------------------------------------------------------------------------

#[test]
fn sha256_matches_the_published_vectors() {
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    // 두 블록에 걸치는 길이(56바이트)와 한 블록을 넘는 길이.
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(sha256_hex(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

#[test]
fn a_path_that_leaves_the_tree_is_refused() {
    for bad in [
        "",
        "/etc/passwd",
        "../Cargo.toml",
        "pstack/../x",
        "pstack/./x",
        "pstack\\x",
        "pstack\\..\\x",
        "C:/x",
        "c:x",
        "pstack//x",
        "pstack/",
        "pstack/\0x",
        "pstack/\nx",
    ] {
        assert!(check_path(bad).is_err(), "{bad:?}");
    }
    for good in ["pstack/skills/poteto-mode/SKILL.md", "pstack/.gitignore", "cursor-team-kit/LICENSE", "a"] {
        assert!(check_path(good).is_ok(), "{good:?}");
    }
}

/// 풀 때 윈도에서 다른 뜻이 되는 마디(moai-gr0h) — 리눅스에서 푼 트리를 윈도가 못 읽거나 다른 파일로 읽는다.
#[test]
fn a_part_that_means_something_else_on_windows_is_refused() {
    for bad in [
        // 마디 안의 `:` — NTFS 대체 스트림
        "pstack/a:b",
        "pstack/skills:evil/SKILL.md",
        "pstack/x.md:stream",
        "a:",
        // 예약 장치 이름 — 확장자가 있어도, 어느 대소문자여도
        "pstack/CON",
        "pstack/con",
        "pstack/Nul.md",
        "pstack/aux.tar.gz",
        "pstack/PRN.txt",
        "pstack/COM1",
        "pstack/com9.md",
        "pstack/COM0",
        "pstack/lpt3.sh",
        "pstack/LPT0",
        "pstack/COM\u{b9}",
        "pstack/CONIN$",
        "pstack/CON .txt",
        "pstack/nul  .md",
        "pstack/conout$.txt",
        "CON/x",
        "pstack/CON/x.md",
        // 끝의 점과 공백 — 윈도가 떼어 다른 이름이 된다
        "pstack/x.",
        "pstack/x ",
        "pstack/x./y",
        "pstack/dir /y",
        "pstack/...",
        // 윈도가 이름에 못 쓰는 글자
        "pstack/a<b",
        "pstack/a>b",
        "pstack/a\"b",
        "pstack/a|b",
        "pstack/a?b",
        "pstack/a*b",
    ] {
        assert!(check_path(bad).is_err(), "{bad:?}");
    }
    // 비슷해 보여도 장치 이름이 아닌 것은 선다.
    for good in [
        "pstack/console.md",
        "pstack/CONFIG",
        "pstack/com10",
        "pstack/COM",
        "pstack/lpt",
        "pstack/auxiliary.md",
        "pstack/nulled",
        "pstack/.hidden",
        "pstack/a.b.c",
        "pstack/a b",
        "pstack/skills/poteto-mode/scripts/watch-pr/watch-pr",
    ] {
        assert!(check_path(good).is_ok(), "{good:?}");
    }
}

#[test]
fn two_paths_that_differ_only_by_case_are_refused() {
    use pstack::check_case_twins;
    let err = check_case_twins(["pstack/README.md", "pstack/skills/x", "pstack/readme.md"]).unwrap_err();
    assert!(err.contains("pstack/README.md") && err.contains("pstack/readme.md"), "{err}");
    assert!(check_case_twins(["a/B", "A/b"]).is_err(), "a part higher up differs");
    assert!(check_case_twins(["pstack/a", "pstack/b", "pstack/a.md"]).is_ok());
    // 위의 디렉터리 마디도 센다 — 파일 `a/B` 와 디렉터리 `a/b/` 는 한 이름이다. 같은 철자의 파일과 디렉터리도 트리가 못 선다.
    assert!(check_case_twins(["a/B", "a/b/c"]).unwrap_err().contains("differ only by case"));
    assert!(check_case_twins(["a/b/c", "a/B"]).is_err());
    assert!(check_case_twins(["A/x", "a/y"]).is_err(), "two directories that differ only by case");
    assert!(check_case_twins(["a/b", "a/b/c"]).unwrap_err().contains("both a file and a directory"));
    assert!(check_case_twins(["a/b/c", "a/b"]).is_err());
    assert!(check_case_twins(["a/b/c", "a/b/d", "a/e"]).is_ok());
    // 같은 경로가 두 번 들어와도 대소문자 쌍은 아니다 — 그것은 MANIFEST 의 `listed twice` 가 잡는다.
    assert!(check_case_twins(["a", "a"]).is_ok());
    assert!(check_case_twins(std::iter::empty()).is_ok());
}

#[test]
fn a_manifest_with_a_case_twin_or_a_windows_name_is_refused() {
    let head = format!("{}\n", pstack::HEADER);
    let err = parse_manifest(&format!("{head}{}{}", row("pstack/Readme.md"), row("pstack/README.md"))).unwrap_err();
    assert!(err.contains("differ only by case"), "{err}");
    for bad in ["pstack/NUL", "pstack/a:b", "pstack/x."] {
        assert!(parse_manifest(&format!("{head}{}", row(bad))).unwrap_err().contains("line 2"), "{bad}");
    }
}

/// build.rs 가 훑기와 쌍 검사에 이 검사들을 **실제로 부르는가** — build.rs 는 시험이 못 돌려서, 부름을 걷으면 어느 시험도 안
/// 붉어졌다(리뷰 moai-usre.r4e.zkr 9번). 소스를 읽어 걸쳐 둔다.
#[test]
fn build_rs_calls_the_junk_filter_and_the_case_twin_check() {
    let build = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("build.rs")).unwrap();
    assert!(build.contains("pstack::is_junk("), "the overlay walk skips editor and OS leftovers");
    assert!(build.contains("pstack::check_case_twins("), "the table rejects paths that differ only by case");
    assert!(build.contains("pstack::check_path("), "every overlay path is checked");
}

/// 덧붙임 훑기가 거르는 이름(moai-gr0h) — 편집기·OS 찌꺼기는 표와 캐시 열쇠에 들지 않는다.
#[test]
fn editor_and_os_leftovers_are_not_embedded() {
    for junk in [
        ".gitkeep",
        ".DS_Store",
        "Thumbs.db",
        "desktop.ini",
        "moai.md.swp",
        ".moai.md.swp",
        "x.swo",
        "x.swx",
        "moai.md~",
        ".#moai.md",
        "#moai.md#",
        "._moai.md",
    ] {
        assert!(pstack::is_junk(junk), "{junk}");
    }
    for real in ["moai.md", "harness", ".gitignore", "swp", "a.swap", "#", "##", "notes#", "x~y", ".hidden"] {
        assert!(!pstack::is_junk(real), "{real}");
    }
}

fn row(path: &str) -> String {
    format!("{path}\t{path}\t3\t{}\t644\tembed\n", sha256_hex(b"abc"))
}

#[test]
fn a_manifest_with_a_dotdot_path_is_refused() {
    let head = format!("{}\n", pstack::HEADER);
    assert!(parse_manifest(&format!("{head}{}", row("pstack/x"))).is_ok());
    for bad in ["../x", "pstack/../x", "/x", "pstack\\x", "pstack//x"] {
        let err = parse_manifest(&format!("{head}{}", row(bad))).unwrap_err();
        assert!(err.contains("line 2"), "{bad}: {err}");
    }
    // 두 번째 칸(upstream)의 경로도 같은 자로 잰다.
    let line = format!("pstack/x\t../x\t3\t{}\t644\tembed\n", sha256_hex(b"abc"));
    assert!(parse_manifest(&format!("{head}{line}")).unwrap_err().contains("upstream"));
}

#[test]
fn a_manifest_is_read_strictly() {
    let head = format!("{}\n", pstack::HEADER);
    let sha = sha256_hex(b"abc");
    assert!(parse_manifest("path\tbytes\n").is_err(), "header");
    assert!(parse_manifest(&format!("{head}a\ta\t3\t{sha}\t644\n")).is_err(), "five columns");
    assert!(parse_manifest(&format!("{head}a\ta\tx\t{sha}\t644\tembed\n")).is_err(), "bytes");
    assert!(parse_manifest(&format!("{head}a\ta\t3\t{}\t644\tembed\n", sha.to_uppercase())).is_err(), "sha256 case");
    assert!(parse_manifest(&format!("{head}a\ta\t3\t{sha}\t600\tembed\n")).is_err(), "mode");
    assert!(parse_manifest(&format!("{head}a\ta\t3\t{sha}\t644\tweb\n")).is_err(), "where");
    assert!(parse_manifest(&format!("{head}{}{}", row("a"), row("a"))).unwrap_err().contains("twice"));
    assert!(parse_manifest(&format!("{head}a\ta\t3\t{sha}\t644\tembed\r\n")).is_err(), "CRLF");
}

#[test]
fn the_real_manifest_and_pin_pass_the_checks_the_build_runs() {
    let rows = manifest();
    assert!(rows.len() > 600);
    for r in &rows {
        if r.kind == Where::Embed {
            let bytes = std::fs::read(vendor().join(&r.path)).unwrap_or_else(|e| panic!("{}: {e}", r.path));
            verify_bytes(r, &bytes).unwrap();
        }
    }
    let pin = parse_pin(&std::fs::read_to_string(vendor().join("PIN")).unwrap()).unwrap();
    assert_eq!(pin.repo, "https://github.com/cursor/plugins");
    assert!(parse_pin("repo x\ncommit abc\ndate d\n").is_err());
}

#[test]
fn a_changed_byte_fails_the_verification() {
    let r = pstack::Row {
        path: "x".into(),
        upstream: "x".into(),
        bytes: 3,
        sha256: sha256_hex(b"abc"),
        mode: 0o644,
        kind: Where::Embed,
    };
    assert!(verify_bytes(&r, b"abc").is_ok());
    assert!(verify_bytes(&r, b"abd").unwrap_err().contains("hashes to"));
    assert!(verify_bytes(&r, b"abc\r").unwrap_err().contains("bytes"));
}

#[test]
fn the_digest_moves_with_any_path_hash_or_the_commit_and_not_with_order() {
    let a = ("pstack/a", "11");
    let b = ("pstack/b", "22");
    let base = digest("c1", &[a, b]);
    assert_eq!(base, digest("c1", &[b, a]));
    assert_ne!(base, digest("c2", &[a, b]));
    assert_ne!(base, digest("c1", &[a, ("pstack/b", "23")]));
    assert_ne!(base, digest("c1", &[a, ("pstack/c", "22")]));
    assert_ne!(base, digest("c1", &[a]));
}

#[test]
fn the_rendered_table_quotes_paths_and_uses_slashes_for_includes() {
    let pin = pstack::Pin { repo: "r".into(), commit: "c".into(), date: "d".into() };
    let mk = |path: &str, kind, source: Option<&str>| pstack::Slot {
        row: pstack::Row {
            path: path.into(),
            upstream: String::new(),
            bytes: 1,
            sha256: "s".into(),
            mode: 0o755,
            kind,
        },
        source: source.map(str::to_owned),
    };
    let out = pstack::render_table(
        &pin,
        &[mk("b", Where::Cache, None), mk("a\"q", Where::Embed, Some("C:\\work\\a.md"))],
        "dg",
    );
    assert!(out.contains(r#"include_bytes!("C:/work/a.md")"#), "{out}");
    assert!(out.contains(r#"path: "a\"q""#), "{out}");
    assert!(out.contains("mode: 0o755"));
    assert!(out.find(r#"path: "a"#).unwrap() < out.find(r#"path: "b""#).unwrap(), "path order");
}

// ---- 명령 ----------------------------------------------------------------------------------------------------------

/// **바이트 계약**: 어떤 embed 줄이든 `show` 의 stdout 이 사본의 파일과 같고 그 sha256 이 MANIFEST 와 같다.
#[test]
fn show_prints_every_embedded_file_byte_for_byte() {
    let dir = Bare::new("bytes");
    let rows = manifest();
    let mut shown = 0;
    for r in rows.iter().filter(|r| r.kind == Where::Embed) {
        let out = run(&dir.0, &["pstack", "show", &r.path]);
        assert!(out.status.success(), "{}: {}", r.path, text(&out.stderr));
        assert_eq!(out.stdout.len() as u64, r.bytes, "{}", r.path);
        assert_eq!(sha256_hex(&out.stdout), r.sha256, "{}", r.path);
        assert_eq!(out.stdout, std::fs::read(vendor().join(&r.path)).unwrap(), "{}", r.path);
        shown += 1;
    }
    assert!(shown > 100, "{shown}");
}

#[test]
fn names_resolve_to_the_files_the_epic_lists() {
    let dir = Bare::new("names");
    let want = |name: &str, path: &str| {
        let out = run(&dir.0, &["pstack", "show", name]);
        assert!(out.status.success(), "{name}: {}", text(&out.stderr));
        assert_eq!(out.stdout, std::fs::read(vendor().join(path)).unwrap(), "{name}");
    };
    want("poteto-mode", "pstack/skills/poteto-mode/SKILL.md");
    want("bug-fix", "pstack/skills/poteto-mode/playbooks/bug-fix.md");
    want("worker", "pstack/skills/poteto-mode/worker.md");
    want("poteto-agent", "pstack/agents/poteto-agent.md");
    want("deslop", "cursor-team-kit/skills/deslop/SKILL.md");
    want("pstack/skills/poteto-mode/SKILL.md", "pstack/skills/poteto-mode/SKILL.md");
    want("LICENSE", "pstack/LICENSE");
    let first = text(&run(&dir.0, &["pstack", "show", "bug-fix"]).stdout);
    assert_eq!(first.lines().next(), Some("### Bug fix"));
}

#[test]
fn a_name_the_table_lacks_fails_with_candidates_and_a_nonzero_code() {
    let dir = Bare::new("missing");
    let out = run(&dir.0, &["pstack", "show", "bug-fx"]);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let err = text(&out.stderr);
    assert!(err.contains("no pstack file named `bug-fx`"), "{err}");
    assert!(err.contains("did you mean: bug-fix"), "{err}");
    let out = run(&dir.0, &["pstack", "show", "nope", "--json"]);
    assert!(!out.status.success());
    let v: serde_json_lite::Probe = serde_json_lite::probe(&text(&out.stderr));
    assert_eq!(v.code.as_deref(), Some("not_found"));
}

/// 인자는 표에서만 풀린다 — 파일 시스템의 글을 한 바이트도 내지 않는다.
#[test]
fn an_argument_never_reaches_the_file_system() {
    let dir = Bare::new("paths");
    std::fs::write(dir.0.join("secret.txt"), "SECRET").unwrap();
    for bad in [
        "../Cargo.toml",
        "/etc/passwd",
        "pstack\\..\\x",
        "secret.txt",
        "./secret.txt",
        "../secret.txt",
        "pstack/../secret.txt",
        "",
    ] {
        let out = run(&dir.0, &["pstack", "show", bad]);
        assert!(!out.status.success(), "{bad:?}");
        assert!(out.stdout.is_empty(), "{bad:?}: {}", text(&out.stdout));
        assert!(!text(&out.stderr).contains("SECRET"), "{bad:?}");
    }
}

#[test]
fn a_cache_file_says_where_to_get_it_and_exits_nonzero() {
    let dir = Bare::new("cache");
    let rows = manifest();
    let cached = rows.iter().find(|r| r.kind == Where::Cache).unwrap();
    let out = run(&dir.0, &["pstack", "show", &cached.path]);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let err = text(&out.stderr);
    assert!(err.contains("is not in the binary") && err.contains("moai pstack path"), "{err}");
    assert!(err.contains(&cached.path), "{err}");
}

#[test]
fn ls_lists_path_bytes_and_where_and_a_head_narrows_it() {
    let dir = Bare::new("ls");
    let out = run(&dir.0, &["pstack", "ls", "playbooks"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let body = text(&out.stdout);
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines.len(), 22, "{body}");
    assert!(
        lines.iter().all(|l| l.starts_with("pstack/skills/poteto-mode/playbooks/") && l.ends_with("embed")),
        "{body}"
    );
    let json = run(&dir.0, &["pstack", "ls", "agents", "--json"]);
    let got = text(&json.stdout);
    assert!(got.starts_with('['), "{got}");
    assert!(got.contains(r#""path":"pstack/agents/poteto-agent.md""#) && got.contains(r#""where":"embed""#), "{got}");
    let all = run(&dir.0, &["pstack", "ls"]);
    assert_eq!(
        text(&all.stdout).lines().count(),
        manifest().len() + overlay_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pstack/overlay"))
    );
    let some_cache = run(&dir.0, &["pstack", "ls", "pstack/assets"]);
    assert!(text(&some_cache.stdout).contains("cache"));
    let none = run(&dir.0, &["pstack", "ls", "no-such-head"]);
    assert!(!none.status.success());
    assert!(text(&none.stderr).contains("nothing under"), "{}", text(&none.stderr));
}

#[test]
fn the_status_names_the_pin_both_licenses_and_the_sizes() {
    let dir = Bare::new("status");
    let rows = manifest();
    let pin = parse_pin(&std::fs::read_to_string(vendor().join("PIN")).unwrap()).unwrap();
    let human = text(&run(&dir.0, &["pstack"]).stdout);
    assert!(human.contains(&pin.commit) && human.contains(&pin.repo), "{human}");
    assert!(human.contains("Copyright (c) 2026 Lauren Tan") && human.contains("Copyright (c) 2026 Cursor"), "{human}");
    let (embed_bytes, cache_bytes): (u64, u64) = (
        rows.iter().filter(|r| r.kind == Where::Embed).map(|r| r.bytes).sum(),
        rows.iter().filter(|r| r.kind == Where::Cache).map(|r| r.bytes).sum(),
    );
    let json = text(&run(&dir.0, &["pstack", "--json"]).stdout);
    let embed_files = rows.iter().filter(|r| r.kind == Where::Embed).count();
    let cache_files = rows.len() - embed_files;
    assert!(json.contains(&format!(r#""embedded":{{"files":{embed_files},"bytes":{embed_bytes}}}"#)), "{json}");
    assert!(json.contains(&format!(r#""cache":{{"files":{cache_files},"bytes":{cache_bytes}}}"#)), "{json}");
    assert!(json.contains(&format!(r#""commit":"{}""#, pin.commit)), "{json}");
    let digest_line = human.lines().find(|l| l.starts_with("Digest")).unwrap();
    assert!(digest_line.contains(json.split(r#""digest":""#).nth(1).unwrap().split('"').next().unwrap()));
}

#[test]
fn show_json_carries_the_text_and_the_manifest_hash() {
    let dir = Bare::new("showjson");
    let r = manifest().into_iter().find(|r| r.path == "pstack/skills/poteto-mode/SKILL.md").unwrap();
    let out = run(&dir.0, &["pstack", "show", "poteto-mode", "--json"]);
    assert!(out.status.success());
    let got = text(&out.stdout);
    assert!(got.contains(&format!(r#""sha256":"{}""#, r.sha256)), "{got}");
    assert!(got.contains(&format!(r#""bytes":{}"#, r.bytes)) && got.contains(r#""where":"embed""#), "{got}");
    assert!(got.contains(r#""text":"---"#) || got.contains(r#""text":""#), "{got}");
}

/// 쓰지 않는다 — 트래커도 안 찾고 디렉터리에 아무것도 안 만든다.
#[test]
fn it_writes_nothing_and_needs_no_tracker() {
    let dir = Bare::new("readonly");
    for args in [&["pstack"][..], &["pstack", "ls", "agents"], &["pstack", "show", "worker"]] {
        assert!(run(&dir.0, args).status.success(), "{args:?}");
    }
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0, "the directory stayed empty");
}

/// **읽기다** — 아무것도 안 집은 세션에서 훅이 `moai pstack show …` 를 규칙 2 로 막지 않는다. 같은 줄이 파일로
/// 쓰면(`> out`) 그 쓰기는 막힌다 — 이 명령이 구멍이 아니라는 것도 같이 본다.
#[test]
fn the_hook_does_not_stop_a_read_of_the_text_while_nothing_is_held() {
    let dir = Bare::new("hook");
    let git = |args: &[&str]| assert!(Command::new("git").args(args).current_dir(&dir.0).status().unwrap().success());
    git(&["init", "-q"]);
    let cfg = dir.0.join("no-such-config.toml");
    let moai = |args: &[&str], stdin: Option<&str>| {
        use std::io::Write as _;
        let mut child = Command::new(BIN)
            .args(args)
            .current_dir(&dir.0)
            .env("MOAI_CONFIG", &cfg)
            .env("MOAI_ACTOR", "tester (tester@example.com)")
            .env("MOAI_LANG", "en")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(stdin.unwrap_or("").as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    };
    assert!(moai(&["init", "argos"], None).status.success());
    let verdict = |command: &str| {
        let input = format!(
            r#"{{"session_id":"s1","cwd":{:?},"tool_name":"Bash","tool_input":{{"command":{command:?}}}}}"#,
            dir.0.display().to_string()
        );
        text(&moai(&["hook", "pre-tool-use"], Some(&input)).stdout)
    };
    for read in [
        "moai pstack show worker",
        "moai pstack show worker | head -3",
        "moai pstack ls playbooks",
        "moai pstack",
        // 캐시는 저장소 밖이다 — 집은 일이 없어도 막지 않는다(moai-usre.r4e).
        "moai pstack path",
        "p=$(moai pstack path poteto-mode)",
    ] {
        let got = verdict(read);
        assert!(!got.contains("deny"), "{read}: {got}");
    }
    assert!(verdict("moai pstack ls > out.txt").contains("Rule 2"), "a redirect is still a write");
}

// ---- `moai pstack path` — 캐시에 풀기(moai-usre.r4e) --------------------------------------------------------------
//
// **시험은 사람의 `~/.cache` 를 쓰지 않는다** — 매번 캐시 자리를 scratch 로 주고(`XDG_CACHE_HOME`), `HOME` 도 거기로 돌린다.

/// 아무도 안 듣는 로컬 주소 — 잡았다 놓은 포트다. 받기가 망으로 나가지 않게 모든 부름이 이 자리를 원천으로 받는다.
fn closed_url() -> String {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    format!("http://127.0.0.1:{port}/mirror")
}

/// 캐시를 scratch 에 둔 부름. **시험은 망을 쓰지 않는다** — 원천을 닫힌 포트로 덮어, 무거운 파일을 받으려는 부름도 안 나간다.
fn run_cached(cwd: &Path, cache: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .env("MOAI_PSTACK_URL", closed_url())
        .args(args)
        .current_dir(cwd)
        .env("MOAI_CONFIG", cwd.join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env("NO_COLOR", "1")
        .env("XDG_CACHE_HOME", cache)
        .env("HOME", cache)
        .env("USERPROFILE", cache)
        .output()
        .expect("moai 를 실행하지 못했다")
}

/// 한 줄 출력 — 끝의 줄바꿈 하나만 뗀다.
fn line(o: &Output) -> String {
    assert!(o.status.success(), "{}", text(&o.stderr));
    let out = text(&o.stdout);
    assert_eq!(out.matches('\n').count(), 1, "one line only: {out:?}");
    out.trim_end_matches('\n').to_owned()
}

fn at(root: &Path, tree_path: &str) -> PathBuf {
    tree_path.split('/').fold(root.to_path_buf(), |p, c| p.join(c))
}

/// 열쇠 디렉터리 — `path` 가 낸 `…/pstack` 의 부모.
fn root_of(printed: &str) -> PathBuf {
    PathBuf::from(printed).parent().unwrap().to_path_buf()
}

#[test]
fn path_unpacks_every_embedded_file_byte_for_byte_into_the_cache_and_prints_one_line() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let printed = line(&run_cached(&dir.0, &cache.0, &["pstack", "path"]));
    let pstack_dir = PathBuf::from(&printed);
    assert!(pstack_dir.is_absolute() && pstack_dir.ends_with("pstack") && pstack_dir.is_dir(), "{printed}");
    let root = root_of(&printed);
    // <캐시>/moai/pstack/<핀 12자>-<digest 12자>/pstack
    assert_eq!(root.parent().unwrap(), cache.0.join("moai").join("pstack"));
    let pin = parse_pin(&std::fs::read_to_string(vendor().join("PIN")).unwrap()).unwrap();
    let name = root.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with(&pin.commit[..12]) && name.len() == 25 && name.as_bytes()[12] == b'-', "{name}");
    let mut files = 0;
    for r in manifest() {
        let path = at(&root, &r.path);
        if r.kind == Where::Cache {
            assert!(!path.exists(), "{}: a fetched-later file is not unpacked", r.path);
            continue;
        }
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", r.path));
        assert_eq!(sha256_hex(&bytes), r.sha256, "{}", r.path);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o100 != 0, r.mode == 0o755, "{}: {mode:o}", r.path);
        }
        files += 1;
    }
    assert!(files > 100);
    // 라우터가 말하는 길이 그대로 선다 — `../<name>/SKILL.md`.
    assert!(at(&root, "pstack/skills/poteto-mode/SKILL.md").is_file());
    assert!(at(&root, "pstack/skills/poteto-mode/worker.md").is_file());
    assert!(at(&root, "pstack/skills/poteto-mode/playbooks/bug-fix.md").is_file());
    // 이 길은 트래커를 안 만든다.
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0);
}

#[test]
fn a_second_path_writes_nothing_and_prints_the_same_line() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let first = run_cached(&dir.0, &cache.0, &["pstack", "path", "--json"]);
    let second = run_cached(&dir.0, &cache.0, &["pstack", "path", "--json"]);
    let (a, b) = (text(&first.stdout), text(&second.stdout));
    assert!(a.contains(r#""wrote":true"#), "{a}");
    assert!(b.contains(r#""wrote":false"#) && b.contains(r#""written":0"#), "{b}");
    assert_eq!(
        line(&run_cached(&dir.0, &cache.0, &["pstack", "path"])),
        line(&run_cached(&dir.0, &cache.0, &["pstack", "path"]))
    );
    for key in ["root", "pstack", "path", "commit", "digest", "skipped"] {
        assert!(b.contains(&format!("\"{key}\":")), "{key}: {b}");
    }
}

#[test]
fn eight_processes_at_once_get_the_same_whole_tree_and_leave_no_temp() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let outs: Vec<Output> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..8).map(|_| s.spawn(|| run_cached(&dir.0, &cache.0, &["pstack", "path"]))).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let lines: Vec<String> = outs.iter().map(line).collect();
    assert!(lines.iter().all(|l| *l == lines[0]), "{lines:?}");
    let base = cache.0.join("moai").join("pstack");
    let names: Vec<String> =
        std::fs::read_dir(&base).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 1, "one key directory and no temp beside it: {names:?}");
    let root = root_of(&lines[0]);
    assert!(root.join(".complete").is_file());
    for r in manifest().iter().filter(|r| r.kind == Where::Embed) {
        let bytes = std::fs::read(at(&root, &r.path)).unwrap();
        assert_eq!(sha256_hex(&bytes), r.sha256, "{}", r.path);
    }
    assert!(text(&run_cached(&dir.0, &cache.0, &["pstack", "path", "--json"]).stdout).contains(r#""wrote":false"#));
}

#[test]
fn a_gone_or_changed_file_is_written_again_and_a_stranger_in_the_tree_is_left() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let root = root_of(&line(&run_cached(&dir.0, &cache.0, &["pstack", "path"])));
    let rows = manifest();
    let mut embedded = rows.iter().filter(|r| r.kind == Where::Embed && r.path.ends_with("SKILL.md"));
    let (gone, changed) = (embedded.next().unwrap(), embedded.next().unwrap());
    // 표에 없는 파일 — 받아 올 파일의 자리에 둔 가짜.
    let stranger = at(&root, "pstack/assets/logo.png");
    std::fs::create_dir_all(stranger.parent().unwrap()).unwrap();
    std::fs::write(&stranger, b"a stand-in for a fetched file").unwrap();
    std::fs::remove_file(at(&root, &gone.path)).unwrap();
    std::fs::write(at(&root, &changed.path), b"edited by hand").unwrap();
    let got = text(&run_cached(&dir.0, &cache.0, &["pstack", "path", "--json"]).stdout);
    assert!(got.contains(r#""wrote":true"#) && got.contains(r#""written":2"#), "{got}");
    for r in [gone, changed] {
        assert_eq!(sha256_hex(&std::fs::read(at(&root, &r.path)).unwrap()), r.sha256, "{}", r.path);
    }
    assert_eq!(std::fs::read(&stranger).unwrap(), b"a stand-in for a fetched file");
    assert!(text(&run_cached(&dir.0, &cache.0, &["pstack", "path", "--json"]).stdout).contains(r#""wrote":false"#));
}

#[cfg(unix)]
#[test]
fn a_link_in_the_place_of_the_key_is_not_followed() {
    let (dir, cache, outside) = (Bare::new("path-cwd"), Bare::new("path-cache"), Bare::new("path-outside"));
    let first = line(&run_cached(&dir.0, &cache.0, &["pstack", "path"]));
    let root = root_of(&first);
    std::fs::remove_dir_all(&root).unwrap();
    std::os::unix::fs::symlink(&outside.0, &root).unwrap();
    let got = run_cached(&dir.0, &cache.0, &["pstack", "path"]);
    assert!(!got.status.success(), "the link is refused");
    assert!(text(&got.stderr).contains("not a plain directory"), "{}", text(&got.stderr));
    assert_eq!(std::fs::read_dir(&outside.0).unwrap().count(), 0, "nothing was written through the link");
    // 캐시의 `moai/pstack` 자신이 링크여도 같다.
    std::fs::remove_file(&root).unwrap();
    let base = cache.0.join("moai").join("pstack");
    std::fs::remove_dir_all(&base).unwrap();
    std::os::unix::fs::symlink(&outside.0, &base).unwrap();
    assert!(!run_cached(&dir.0, &cache.0, &["pstack", "path"]).status.success());
    assert_eq!(std::fs::read_dir(&outside.0).unwrap().count(), 0);
}

/// 상대 경로의 `XDG_CACHE_HOME` 은 쓰지 않는다 — 집(`~/.cache`)으로 간다. 부른 자리마다 캐시가 달라지면 안 된다.
#[test]
fn a_relative_xdg_cache_home_is_not_used() {
    let (dir, home) = (Bare::new("path-cwd"), Bare::new("path-home"));
    let got = Command::new(BIN)
        .args(["pstack", "path"])
        .current_dir(&dir.0)
        .env("MOAI_CONFIG", dir.0.join("no-such-config.toml"))
        .env("XDG_CACHE_HOME", "relative-cache")
        .env("HOME", &home.0)
        .env("USERPROFILE", &home.0)
        .output()
        .unwrap();
    let printed = line(&got);
    assert!(PathBuf::from(&printed).starts_with(home.0.join(".cache").join("moai").join("pstack")), "{printed}");
    assert!(!dir.0.join("relative-cache").exists());
}

#[test]
fn without_a_cache_directory_it_stops_with_a_reason_and_a_nonzero_code() {
    let dir = Bare::new("path-cwd");
    let got = Command::new(BIN)
        .args(["pstack", "path"])
        .current_dir(&dir.0)
        .env("MOAI_CONFIG", dir.0.join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .output()
        .unwrap();
    assert_eq!(got.status.code(), Some(1));
    assert!(text(&got.stderr).contains("cache directory"), "{}", text(&got.stderr));
    assert!(got.stdout.is_empty());
    // `show` 는 그래도 돈다 — 캐시가 없어도 바이너리가 품은 글은 읽힌다.
    let show = Command::new(BIN)
        .args(["pstack", "show", "worker"])
        .current_dir(&dir.0)
        .env("MOAI_CONFIG", dir.0.join("no-such-config.toml"))
        .env_remove("XDG_CACHE_HOME")
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .output()
        .unwrap();
    assert!(show.status.success());
}

#[test]
fn path_takes_the_names_show_takes_and_directories_and_never_touches_the_disk_for_a_bad_one() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let nope = run_cached(&dir.0, &cache.0, &["pstack", "path", "nope"]);
    assert_eq!(nope.status.code(), Some(1));
    assert!(text(&nope.stderr).contains("no pstack file named `nope`"));
    for bad in ["../Cargo.toml", "/etc/passwd", "pstack\\..\\x", "pstack/../x", ""] {
        let got = run_cached(&dir.0, &cache.0, &["pstack", "path", bad]);
        assert_eq!(got.status.code(), Some(1), "{bad:?}");
        assert!(got.stdout.is_empty(), "{bad:?}");
    }
    assert!(!cache.0.join("moai").exists(), "a name the table lacks writes nothing");
    let base = root_of(&line(&run_cached(&dir.0, &cache.0, &["pstack", "path"])));
    let file = line(&run_cached(&dir.0, &cache.0, &["pstack", "path", "poteto-mode"]));
    assert_eq!(PathBuf::from(&file), at(&base, "pstack/skills/poteto-mode/SKILL.md"));
    assert!(PathBuf::from(&file).is_file());
    let play = line(&run_cached(&dir.0, &cache.0, &["pstack", "path", "bug-fix"]));
    assert_eq!(PathBuf::from(&play), at(&base, "pstack/skills/poteto-mode/playbooks/bug-fix.md"));
    for (arg, tree) in [
        ("skills/poteto-mode", "pstack/skills/poteto-mode"),
        ("pstack/skills/poteto-mode/", "pstack/skills/poteto-mode"),
        ("pstack", "pstack"),
        ("cursor-team-kit", "cursor-team-kit"),
        ("deslop/", "cursor-team-kit/skills/deslop"),
    ] {
        let got = line(&run_cached(&dir.0, &cache.0, &["pstack", "path", arg]));
        assert_eq!(PathBuf::from(&got), at(&base, tree), "{arg}");
        assert!(PathBuf::from(&got).is_dir(), "{arg}");
    }
}

#[test]
fn a_directory_that_holds_only_fetched_later_files_prints_one_skipped_line_when_the_source_is_down() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let got = run_cached(&dir.0, &cache.0, &["pstack", "path", "pstack/assets"]);
    assert!(got.status.success(), "{}", text(&got.stderr));
    assert!(!PathBuf::from(line(&got)).exists());
    let err = text(&got.stderr);
    let skipped: Vec<&str> = err.lines().filter(|l| l.starts_with("Skipped:")).collect();
    assert_eq!(skipped.len(), 1, "{err}");
    assert!(skipped[0].starts_with("Skipped: pstack/assets") && skipped[0].contains("offline"), "{err}");
    // 일부만 안 받은 디렉터리도 한 줄이고, 파일 수를 댄다.
    let mixed = run_cached(&dir.0, &cache.0, &["pstack", "path", "pstack/skills/statechart"]);
    assert!(mixed.status.success());
    let err = text(&mixed.stderr);
    assert_eq!(err.lines().filter(|l| l.starts_with("Skipped:")).count(), 1, "{err}");
    assert!(err.contains("Skipped: pstack/skills/statechart (") && err.contains(" files) — "), "{err}");
}

#[test]
fn the_errors_point_at_show_which_still_works() {
    let dir = Bare::new("path-cwd");
    let got = Command::new(BIN)
        .args(["pstack", "path"])
        .current_dir(&dir.0)
        .env("MOAI_CONFIG", dir.0.join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .output()
        .unwrap();
    assert!(text(&got.stderr).contains("moai pstack show <name>"), "{}", text(&got.stderr));
}

#[test]
fn a_file_that_is_fetched_later_prints_its_path_and_a_skipped_line_when_the_source_is_down() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let got = run_cached(&dir.0, &cache.0, &["pstack", "path", "pstack/assets/logo.png"]);
    assert!(got.status.success(), "{}", text(&got.stderr));
    let printed = line(&got);
    assert!(printed.ends_with("pstack/assets/logo.png") || printed.ends_with("pstack\\assets\\logo.png"), "{printed}");
    assert!(!PathBuf::from(&printed).exists());
    let err = text(&got.stderr);
    assert_eq!(err.lines().filter(|l| l.starts_with("Skipped: pstack/assets/logo.png — offline")).count(), 1, "{err}");
    let json = text(&run_cached(&dir.0, &cache.0, &["pstack", "path", "pstack/assets/logo.png", "--json"]).stdout);
    assert!(
        json.contains(r#""fetched":[]"#)
            && json.contains(r#""skipped":[{"path":"pstack/assets/logo.png","why":"offline"#),
        "{json}"
    );
}

/// 풀린 트리가 upstream 글의 길 약속을 지킨다 — 라우터가 말하는 상대 링크가 (아직 못 받는 파일을 빼고) 모두 선다.
#[test]
fn the_relative_links_of_the_router_and_the_playbooks_stand_in_the_unpacked_tree() {
    let (dir, cache) = (Bare::new("path-cwd"), Bare::new("path-cache"));
    let root = root_of(&line(&run_cached(&dir.0, &cache.0, &["pstack", "path"])));
    let cache_rows: Vec<String> =
        manifest().iter().filter(|r| r.kind == Where::Cache).map(|r| r.path.clone()).collect();
    let lead = at(&root, "pstack/skills/poteto-mode");
    let mut seen = 0;
    let mut broken = Vec::new();
    let mut docs = vec![lead.join("SKILL.md")];
    docs.extend(std::fs::read_dir(lead.join("playbooks")).unwrap().map(|e| e.unwrap().path()));
    for doc in docs {
        let body = std::fs::read_to_string(&doc).unwrap();
        // 링크 목적지 둘 — 마크다운 `](target)` 와, 글이 길을 대는 백틱 `playbooks/x.md`·`../references/x.md`. 상대 경로이고 `#`·
        // URL·`<자리표시자>` 가 아닌 것만 본다.
        let mut targets: Vec<&str> = body.split("](").skip(1).filter_map(|p| p.split(')').next()).collect();
        targets.extend(body.split('`').skip(1).step_by(2).filter(|t| {
            (t.starts_with("playbooks/") || t.starts_with("../") || t.starts_with("./"))
                && !t.contains(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '*')
        }));
        for target in targets {
            let target = target.split('#').next().unwrap_or("");
            if target.is_empty()
                || target.contains("://")
                || target.starts_with('/')
                || target.starts_with("mailto:")
                || target.contains('<')
                || !target.ends_with(".md")
            {
                continue;
            }
            seen += 1;
            // `playbooks/x.md` 는 스킬 폴더에서 읽는 길이고(플레이북 안에서도), `../` 는 그 글 자리에서 읽는다.
            let want =
                if target.starts_with("playbooks/") { lead.join(target) } else { doc.parent().unwrap().join(target) };
            if want.exists() {
                continue;
            }
            // 받기 전의 파일(statechart·그림)은 `cache` 갈래라 이 길이 안 푼다.
            let tree = want.strip_prefix(&root).map(|p| p.to_string_lossy().replace('\\', "/")).ok();
            let tree = tree.map(|t| normalize(&t));
            if tree.as_ref().is_some_and(|t| cache_rows.iter().any(|c| c == t || c.starts_with(&format!("{t}/")))) {
                continue;
            }
            broken.push(format!("{} -> {target}", doc.display()));
        }
    }
    assert!(seen > 10, "the links were read: {seen}");
    assert!(broken.is_empty(), "{broken:#?}");
    // 라우터의 `../<name>/SKILL.md` 약속과 kickoff 의 `<path>/worker.md` — 이름마다 선다.
    let skills = lead.parent().unwrap();
    let mut named = 0;
    for entry in std::fs::read_dir(skills).unwrap() {
        let skill = entry.unwrap().path();
        if skill.is_dir() && skill.join("SKILL.md").exists() {
            assert!(lead.join("..").join(skill.file_name().unwrap()).join("SKILL.md").is_file(), "{}", skill.display());
            named += 1;
        }
    }
    assert!(named > 20, "{named}");
    assert!(lead.join("worker.md").is_file());
}

/// `a/b/../c` 를 `a/c` 로 — 링크를 표의 경로로 되돌린다.
fn normalize(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                out.pop();
            }
            p => out.push(p),
        }
    }
    out.join("/")
}

/// 이 시험만 쓰는 아주 작은 JSON 읽개 — 오류 객체의 `code` 한 칸만 본다(serde_json 은 dev-dependency 가 아니다).
mod serde_json_lite {
    pub struct Probe {
        pub code: Option<String>,
    }
    pub fn probe(s: &str) -> Probe {
        let code = s.split(r#""code":""#).nth(1).and_then(|r| r.split('"').next()).map(str::to_owned);
        Probe { code }
    }
}
