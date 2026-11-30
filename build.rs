// 윈도 릴리스 바이너리(moai.exe)에 PE 버전 정보(VERSIONINFO)를 넣는다 (moai-uwzg.kpx).
// 탐색기의 속성·"자세히" 탭과 `(Get-Item moai.exe).VersionInfo` 가 이것을 읽는다.
//
// **의존성을 들이지 않는다.** `winresource`·`embed-resource` 는 윈도 호스트에서 rc.exe(또는
// windres)를 불러야 하고 Cargo.lock 에 크레이트가 느는데, 우리가 넣는 것은 VS_VERSIONINFO
// 하나뿐이다. 그 구조체를 `build/versioninfo.rs` 가 바이트로 써서 `.res` 로 내면 link.exe(와
// lld-link)가 그대로 받는다 — .res 는 CPU 와 무관하니 x86_64 와 aarch64 가 같은 길이고,
// 리눅스에서 바이트 배치를 시험할 수 있다(`tests/versioninfo.rs`).
//
// 가르는 것은 호스트가 아니라 **타깃**이다(CARGO_CFG_TARGET_*): 리눅스에서 윈도로 교차
// 빌드해도 맞게 돌고, 유닉스 타깃에서는 아무것도 안 한다. 코드 서명은 여기 없다 — 따로 선다.
//
// **pstack 사본의 표도 여기서 짓는다**(moai-usre.2tn) — 윈도 갈래의 일찍 돌아가기 *앞*에서, 모든 타깃이
// 같은 표를 품는다. 규칙은 `build/pstack.rs` 에 있다.
#[path = "build/pstack.rs"]
mod pstack;
#[path = "build/versioninfo.rs"]
mod versioninfo;

use std::{env, fs, path::Path, path::PathBuf};

/// 표를 짓다 넘어지면 빌드가 선다 — 그 표가 거짓이면 `moai pstack show` 가 원문이라며 다른 바이트를 낸다.
/// 사본을 다시 쓰는 길을 같이 댄다.
fn stop(why: String) -> ! {
    eprintln!("error: pstack table: {why}");
    eprintln!("  vendor/cursor-plugins/ is written by `python3 scripts/sync-pstack.py`;");
    eprintln!("  `python3 scripts/sync-pstack.py --check` says what differs from the pinned commit.");
    std::process::exit(1);
}

/// `dir` 아래의 파일을 `/` 로 이은 상대 경로와 함께 낸다 — 이름 차례. `.gitkeep`·편집기 스왑·`.DS_Store` 같은
/// 찌꺼기(`pstack::is_junk`)는 품지 않는다 — 품으면 사람의 편집기 상태가 표와 캐시 열쇠(digest)에 든다.
fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let mut names: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(Result::ok).collect(),
        Err(e) => stop(format!("{}: {e}", dir.display())),
    };
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let Some(name) = e.file_name().to_str().map(str::to_owned) else {
            stop(format!("{}: a name that is not UTF-8", e.path().display()));
        };
        let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        let kind = e.file_type().unwrap_or_else(|err| stop(format!("{}: {err}", e.path().display())));
        if kind.is_dir() {
            walk(&e.path(), &rel, out);
        } else if !pstack::is_junk(&name) {
            out.push((rel, e.path()));
        }
    }
}

/// `include_bytes!` 가 읽을 절대 경로. **`canonicalize` 를 안 쓴다** — 윈도에서는 `\\?\C:\…` 꼴을 내는데, 그것을
/// `/` 로 바꾸면 verbatim 접두가 풀려 `//?/C:/…` 가 윈도에서 다른 뜻이 된다. 매니페스트 디렉터리(`C:\…`)에 상대 경로를
/// 이으면 `/` 로 바꾼 뒤에도 윈도가 그대로 읽는다.
fn abs(p: &Path) -> String {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| stop("CARGO_MANIFEST_DIR is not set".into()));
    Path::new(&root).join(p).display().to_string()
}

/// `vendor/cursor-plugins/MANIFEST.tsv` 의 embed 줄과 `src/pstack/overlay/**` 로 `include_bytes!` 표를 짓는다.
fn pstack_table() {
    let vendor = Path::new("vendor/cursor-plugins");
    let overlay = Path::new("src/pstack/overlay");
    println!("cargo:rerun-if-changed=build/pstack.rs");
    println!("cargo:rerun-if-changed=vendor/cursor-plugins/MANIFEST.tsv");
    println!("cargo:rerun-if-changed=vendor/cursor-plugins/PIN");
    // 없는 경로에 건 `rerun-if-changed` 는 매 빌드 이 스크립트를 다시 돌려 크레이트를 다시 짓는다 — 덧붙임이 아직
    // 없을 때(6 전)는 늘 있는 `src/pstack` 을 대신 건다. 그 안의 파일이 하나 생기면 다음 빌드부터 `overlay` 를 건다.
    println!("cargo:rerun-if-changed={}", if overlay.is_dir() { "src/pstack/overlay" } else { "src/pstack" });
    // 품은 파일은 하나씩도 건다 — 디렉터리의 mtime 만으로는 안의 파일을 고친 것을 못 본다.
    let read = |p: &Path| fs::read_to_string(p).unwrap_or_else(|e| stop(format!("{}: {e}", p.display())));
    let pin = pstack::parse_pin(&read(&vendor.join("PIN"))).unwrap_or_else(|e| stop(e));
    let rows = pstack::parse_manifest(&read(&vendor.join("MANIFEST.tsv")))
        .unwrap_or_else(|e| stop(format!("MANIFEST.tsv: {e}")));

    let mut slots: Vec<pstack::Slot> = Vec::new();
    for row in rows {
        match row.kind {
            pstack::Where::Cache => slots.push(pstack::Slot { row, source: None }),
            _ => {
                let file = vendor.join(&row.path);
                println!("cargo:rerun-if-changed={}", file.display());
                let bytes = fs::read(&file).unwrap_or_else(|e| stop(format!("{}: {e}", file.display())));
                pstack::verify_bytes(&row, &bytes).unwrap_or_else(|e| stop(e));
                let source = Some(abs(&file));
                slots.push(pstack::Slot { row, source });
            }
        }
    }
    let mut found = Vec::new();
    if overlay.is_dir() {
        walk(overlay, "", &mut found);
    }
    for (rel, file) in found {
        pstack::check_path(&rel).unwrap_or_else(|e| stop(format!("src/pstack/overlay/{rel}: {e}")));
        if slots.iter().any(|s| s.row.path == rel) {
            stop(format!(
                "src/pstack/overlay/{rel} has the tree path of an upstream row — overlay adds files, it does not replace them"
            ));
        }
        println!("cargo:rerun-if-changed={}", file.display());
        let bytes = fs::read(&file).unwrap_or_else(|e| stop(format!("{}: {e}", file.display())));
        let row = pstack::Row {
            path: rel,
            upstream: String::new(),
            bytes: bytes.len() as u64,
            sha256: pstack::sha256_hex(&bytes),
            mode: 0o644,
            kind: pstack::Where::Overlay,
        };
        slots.push(pstack::Slot { row, source: Some(abs(&file)) });
    }
    pstack::check_case_twins(slots.iter().map(|s| s.row.path.as_str())).unwrap_or_else(|e| stop(e));
    let pairs: Vec<(&str, &str)> = slots.iter().map(|s| (s.row.path.as_str(), s.row.sha256.as_str())).collect();
    let digest = pstack::digest(&pin.commit, &pairs);
    let out = PathBuf::from(env::var("OUT_DIR").unwrap_or_else(|_| stop("OUT_DIR is not set".into())))
        .join("pstack_table.rs");
    fs::write(&out, pstack::render_table(&pin, &slots, &digest))
        .unwrap_or_else(|e| stop(format!("{}: {e}", out.display())));
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/versioninfo.rs");
    println!("cargo:rerun-if-changed=LICENSE");
    pstack_table();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let get = |k: &str| env::var(k).unwrap_or_default();
    let num = |k: &str| get(k).parse::<u16>().unwrap_or(0);
    let version = get("CARGO_PKG_VERSION");
    // 저작권 줄은 `LICENSE` 의 것을 그대로 옮긴다(리뷰 moai-uwzg.i4r 15번) — 탐색기의 "저작권" 칸에
    // 라이선스 이름이 아니라 저작권 고지가 서고, 해가 바뀌어 `LICENSE` 를 고치면 따라온다.
    let license = fs::read_to_string("LICENSE").unwrap_or_default();
    let copyright = license.lines().find(|l| l.starts_with("Copyright")).unwrap_or("").trim().to_owned();
    let strings = [
        ("CompanyName", "Buzzni Inc."),
        ("FileDescription", "moai issue tracker"),
        ("FileVersion", version.as_str()),
        ("InternalName", "moai"),
        ("LegalCopyright", copyright.as_str()),
        ("OriginalFilename", "moai.exe"),
        ("ProductName", "moai"),
        ("ProductVersion", version.as_str()),
    ];
    let data = versioninfo::version_info(&versioninfo::Info {
        version: (num("CARGO_PKG_VERSION_MAJOR"), num("CARGO_PKG_VERSION_MINOR"), num("CARGO_PKG_VERSION_PATCH")),
        strings: &strings,
    });
    let path = PathBuf::from(get("OUT_DIR")).join("moai-version.res");
    fs::write(&path, versioninfo::res_file(&data)).expect("moai-version.res 를 못 썼다");
    // bins 에만 건다 — 통합 시험(`tests/*.rs`)의 실행 파일에는 안 든다. 단위 시험은 lib 타깃(`src/lib.rs`)에
    // 있어 그 실행 파일에도 안 든다(moai-72qj). `.res` 는 버전 정보(RT_VERSION) 하나뿐이라 시험이 읽을 것이 없다.
    println!("cargo:rustc-link-arg-bins={}", path.display());
    // 리눅스의 기본 스택 8MiB 에 맞춘다 — Windows 의 기본 1MiB 는 dev 빌드의 큰 프레임에 맨 `moai` 까지 넘겼다
    // (moai-6ld5.535). 릴리스는 지금 안 넘겨도 같은 값으로 짓는다: 두 플랫폼의 재귀 여유가 달라지지 않게.
    println!("cargo:rustc-link-arg-bins=/STACK:8388608");
}
