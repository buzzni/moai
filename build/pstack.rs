//! `vendor/cursor-plugins/` 의 사본과 `src/pstack/overlay/` 를 바이너리에 품는 표를 짓는 순수 함수들(moai-usre.2tn).
//!
//! `build.rs`·`tests/pstack.rs`·`src/pstack/mod.rs`(푸는 쪽이 같은 검사를 다시 건다, moai-usre.r4e)가 같은 파일을 `#[path]` 로 든다 — build.rs 는 시험을 돌릴 수 없어서, 경로
//! 검사·MANIFEST 읽기·digest 를 따로 떼어 둬야 시험이 직접 부른다(`build/versioninfo.rs` 선례). **파일 시스템을
//! 열지 않는다** — 읽은 글과 바이트를 받아 값이나 오류 글을 낸다.
//!
//! **검사가 어기면 빌드가 선다.** 어느 줄이 무엇을 어겼는지를 대고, 사본을 다시 쓰는 길
//! (`python3 scripts/sync-pstack.py --check`)을 build.rs 가 덧붙인다.
//!
//! **SHA-256 을 여기 둔다.** moai 는 해시 크레이트를 의존에 두지 않고(`Cargo.toml`), 이 표는 overlay 파일의
//! sha256 을 빌드 때 재야 하고 시험은 모든 줄의 바이트를 MANIFEST 의 값과 견줘야 한다. 하나를 두고 둘이 쓴다.
//! dev-dependency 를 0개로 두는 규약도 이 길을 고르게 했다.

// 들이는 쪽마다 쓰는 것이 다르다 — build.rs 는 [`render_table`]·[`Slot`] 을, 시험은 [`verify_bytes`] 를
// 더 쓴다. 한쪽에서 안 쓰는 것을 경고로 세지 않는다(`build/versioninfo.rs` 도 같은 꼴이다).
#![allow(dead_code)]

/// MANIFEST 의 첫 줄 — 열의 차례다. 다르면 사본을 쓴 스크립트와 이 읽기가 서로 다른 판이다.
pub const HEADER: &str = "path\tupstream\tbytes\tsha256\tmode\twhere";

/// 품는 것의 갈래. `Embed`·`Cache` 는 MANIFEST 의 `where` 이고 `Overlay` 는 moai 의 덧붙임이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Embed,
    Cache,
    Overlay,
}

/// MANIFEST 의 한 줄.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    pub upstream: String,
    pub bytes: u64,
    pub sha256: String,
    pub mode: u32,
    pub kind: Where,
}

/// `PIN` — 고정한 upstream 커밋.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub repo: String,
    pub commit: String,
    pub date: String,
}

/// 표에 선 줄 하나 — build.rs 가 파일에서 읽어 채우고 [`render_table`] 이 코드로 쓴다.
pub struct Slot {
    pub row: Row,
    /// `include_bytes!` 가 읽을 절대 경로(`/` 로). `cache` 줄은 `None` — 바이트를 안 품는다.
    pub source: Option<String>,
}

/// Windows 가 파일 이름으로 못 쓰게 예약한 이름인가 — **마디의 첫 점 앞**(`CON.txt`·`nul.tar.gz` 도 그 장치다)을 대소문자
/// 없이 본다. `COM¹`·`LPT²` 처럼 위첨자 숫자도 같은 장치로 읽힌다. 닫는 뜻이 아니라 **풀 때 윈도에서 깨지는 이름**을
/// 미리 막는 것이다 — 리눅스에서 푼 트리를 윈도가 못 읽는 일은 사본이 늘 때(동기화) 조용히 온다.
pub fn is_reserved_name(part: &str) -> bool {
    // 윈도는 이름 앞부분의 끝 공백도 뗀다 — `CON .txt` 도 그 장치다.
    let stem = part.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
    let numbered = |head: &str| {
        stem.strip_prefix(head).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!((chars.next(), chars.next()), (Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None))
        })
    };
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || numbered("COM") || numbered("LPT")
}

/// 트리 경로가 표 안의 이름으로 설 수 있는가. **인자는 표에서만 풀리지만**, 표 자신이 `..` 를 들고 있으면 캐시에
/// 풀 때(5) 밖으로 새므로 빌드가 먼저 막는다. 어긴 까닭을 글로 댄다.
///
/// 막는 것: 빈 경로·`\`·절대 경로·드라이브 머리·제어 문자·빈 마디·`.`/`..` 마디, 그리고 **풀 때 윈도에서 다른 뜻이 되는
/// 마디** — 안의 `:`(NTFS 대체 스트림 `a:b`), 예약 이름([`is_reserved_name`]), 끝의 `.`·공백(윈도가 말없이 떼어
/// 다른 이름이 된다), `< > " | ? *`. 대소문자만 다른 두 경로는 한 경로로는 안 보이므로 쌍으로 본다
/// ([`check_case_twins`]).
pub fn check_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("empty path".into());
    }
    if path.contains('\\') {
        return Err(format!("`{path}` has a backslash — tree paths use `/`"));
    }
    if path.starts_with('/') {
        return Err(format!("`{path}` is absolute — tree paths are relative"));
    }
    let mut chars = path.chars();
    if let (Some(first), Some(':')) = (chars.next(), chars.next())
        && first.is_ascii_alphabetic()
    {
        return Err(format!("`{path}` starts with a drive letter — tree paths are relative"));
    }
    if path.chars().any(char::is_control) {
        return Err(format!("`{path}` has a control character"));
    }
    for part in path.split('/') {
        match part {
            "" => return Err(format!("`{path}` has an empty part (`//` or a trailing `/`)")),
            "." | ".." => return Err(format!("`{path}` has a `{part}` part")),
            _ => {}
        }
        if part.contains(':') {
            return Err(format!("`{path}` has a `:` in a part — on Windows `a:b` names a stream of `a`"));
        }
        if let Some(bad) = part.chars().find(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*')) {
            return Err(format!("`{path}` has `{bad}` in a part — Windows does not allow it in a file name"));
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return Err(format!(
                "`{path}` has a part ending in `.` or a space — Windows drops it, so it names another file"
            ));
        }
        if is_reserved_name(part) {
            return Err(format!("`{path}` has `{part}`, a name Windows reserves for a device (CON, NUL, COM1 …)"));
        }
    }
    Ok(())
}

/// 대소문자만 다른 두 경로가 있으면 어긴 둘을 댄다. 대소문자를 안 가리는 디스크(Windows·macOS 기본)에서는 둘이
/// 한 파일이라 푼 트리의 한쪽이 다른 쪽을 덮는다 — 쌍을 보는 검사라 한 경로만 받는 [`check_path`] 와 갈린다.
/// **경로 전체만이 아니라 위의 디렉터리 마디도 센다**: `a/B` 와 `a/b/c` 는 파일과 디렉터리가 한 이름이 되고, 같은 철자의
/// `a/b` 와 `a/b/c` 도 한 이름이 파일이면서 디렉터리라 트리가 못 선다. 같은 경로가 두 번 들어온 것은 여기서 안 센다
/// (MANIFEST 의 `listed twice` 가 잡는다).
pub fn check_case_twins<'a>(paths: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    // 소문자로 접은 이름 → (처음 본 철자, 디렉터리인가)
    let mut seen: std::collections::HashMap<String, (String, bool)> = std::collections::HashMap::new();
    let mut note = |name: &str, dir: bool| -> Result<(), String> {
        match seen.entry(name.to_lowercase()) {
            std::collections::hash_map::Entry::Vacant(v) => {
                v.insert((name.to_owned(), dir));
                Ok(())
            }
            std::collections::hash_map::Entry::Occupied(o) => {
                let (first, first_dir) = o.get();
                if first != name {
                    Err(format!(
                        "`{first}` and `{name}` differ only by case — a case-insensitive disk keeps one of them"
                    ))
                } else if *first_dir != dir {
                    Err(format!("`{name}` is both a file and a directory of the tree"))
                } else {
                    Ok(())
                }
            }
        }
    };
    for path in paths {
        let mut end = 0;
        for part in path.split('/') {
            let top = end + part.len();
            if top < path.len() {
                note(&path[..top], true)?;
            }
            end = top + 1;
        }
        note(path, false)?;
    }
    Ok(())
}

/// 덧붙임 디렉터리를 훑다 만나도 **품지 않는** 이름 — 편집기·OS 가 곁에 흘린 찌꺼기다. 품으면 표와 캐시에 서서 digest 가
/// 사람의 편집기 상태에 따라 바뀐다. `.gitkeep` 은 빈 디렉터리를 git 에 세우려는 표식이다.
pub fn is_junk(name: &str) -> bool {
    matches!(name, ".gitkeep" | ".DS_Store" | "Thumbs.db" | "desktop.ini")
        || name.ends_with('~')
        || name.starts_with(".#")
        || name.starts_with("._")
        || (name.len() > 2 && name.starts_with('#') && name.ends_with('#'))
        || [".swp", ".swo", ".swx"].iter().any(|ext| name.ends_with(ext))
}

fn is_hex_digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// MANIFEST.tsv 를 읽는다. 첫 줄은 [`HEADER`] 고, 줄마다 여섯 칸이며, 두 경로 칸은 [`check_path`] 를 지나고,
/// 같은 경로가 두 번 서지 않고 대소문자만 다른 쌍도 없다. 오류는 줄 번호와 함께 한 줄이다(쌍은 둘을 대고 줄 번호는 없다).
pub fn parse_manifest(text: &str) -> Result<Vec<Row>, String> {
    let mut lines = text.split('\n');
    match lines.next() {
        Some(HEADER) => {}
        _ => return Err(format!("line 1 is not the header `{}`", HEADER.replace('\t', "<tab>"))),
    }
    let mut rows: Vec<Row> = Vec::new();
    for (i, line) in lines.enumerate() {
        let n = i + 2;
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let [path, upstream, bytes, sha256, mode, kind] = cols[..] else {
            return Err(format!("line {n}: {} columns, want 6", cols.len()));
        };
        check_path(path).map_err(|e| format!("line {n}: path: {e}"))?;
        check_path(upstream).map_err(|e| format!("line {n}: upstream: {e}"))?;
        let bytes = bytes.parse::<u64>().map_err(|_| format!("line {n}: bytes `{bytes}` is not a number"))?;
        if !is_hex_digest(sha256) {
            return Err(format!("line {n}: sha256 `{sha256}` is not 64 lowercase hex digits"));
        }
        let mode = match mode {
            "644" => 0o644,
            "755" => 0o755,
            other => return Err(format!("line {n}: mode `{other}` is neither 644 nor 755")),
        };
        let kind = match kind {
            "embed" => Where::Embed,
            "cache" => Where::Cache,
            other => return Err(format!("line {n}: where `{other}` is neither embed nor cache")),
        };
        if rows.iter().any(|r| r.path == path) {
            return Err(format!("line {n}: `{path}` is listed twice"));
        }
        rows.push(Row { path: path.into(), upstream: upstream.into(), bytes, sha256: sha256.into(), mode, kind });
    }
    check_case_twins(rows.iter().map(|r| r.path.as_str())).map_err(|e| format!("path: {e}"))?;
    Ok(rows)
}

/// PIN 의 세 줄(`repo`·`commit`·`date`, 순서 없이).
pub fn parse_pin(text: &str) -> Result<Pin, String> {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key).and_then(|rest| rest.strip_prefix(' ')))
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .ok_or_else(|| format!("PIN has no `{key}` line"))
    };
    let pin = Pin { repo: get("repo")?, commit: get("commit")?, date: get("date")? };
    if pin.commit.len() != 40 || !pin.commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!("PIN commit `{}` is not 40 lowercase hex digits", pin.commit));
    }
    Ok(pin)
}

/// 읽은 바이트가 MANIFEST 의 줄과 같은가 — 길이와 sha256. 줄 끝이 바뀐 사본(`autocrlf`)이 여기서 걸린다.
pub fn verify_bytes(row: &Row, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 != row.bytes {
        return Err(format!(
            "`{}` is {} bytes, MANIFEST says {} — a line-end rewrite (core.autocrlf) or a hand edit",
            row.path,
            bytes.len(),
            row.bytes
        ));
    }
    let got = sha256_hex(bytes);
    if got != row.sha256 {
        return Err(format!("`{}` hashes to {got}, MANIFEST says {}", row.path, row.sha256));
    }
    Ok(())
}

/// 표 전체의 digest — 고정 커밋과, 경로 차례대로 `경로<탭>sha256<줄바꿈>` 을 이은 글의 sha256. **캐시의 열쇠다**(5):
/// 사본이나 덧붙임이 한 글자라도 바뀌면 달라져, 새 바이너리가 옛 바이너리의 풀어 둔 것을 안 읽는다.
/// 차례는 경로의 바이트 차례라 기계와 무관하다.
pub fn digest(commit: &str, entries: &[(&str, &str)]) -> String {
    let mut sorted: Vec<&(&str, &str)> = entries.iter().collect();
    sorted.sort();
    let mut text = format!("{commit}\n");
    for (path, sha) in sorted {
        text.push_str(path);
        text.push('\t');
        text.push_str(sha);
        text.push('\n');
    }
    sha256_hex(text.as_bytes())
}

/// 표를 `src/pstack/mod.rs` 가 `include!` 하는 코드로 쓴다. 경로는 `Entry` 의 `path` 차례(바이트 차례)로 선다.
/// `source` 의 `\` 는 `/` 로 바꾼다 — `include_bytes!` 는 윈도의 절대 경로도 `/` 로 받는다.
pub fn render_table(pin: &Pin, slots: &[Slot], digest: &str) -> String {
    let mut sorted: Vec<&Slot> = slots.iter().collect();
    sorted.sort_by(|a, b| a.row.path.cmp(&b.row.path));
    let mut out = String::new();
    out.push_str("// build.rs 가 지었다 — 손으로 고치지 않는다 (build/pstack.rs).\n");
    out.push_str(&format!("pub const PIN_REPO: &str = {:?};\n", pin.repo));
    out.push_str(&format!("pub const PIN_COMMIT: &str = {:?};\n", pin.commit));
    out.push_str(&format!("pub const PIN_DATE: &str = {:?};\n", pin.date));
    out.push_str(&format!("pub const DIGEST: &str = {digest:?};\n"));
    out.push_str("pub static ENTRIES: &[Entry] = &[\n");
    for slot in sorted {
        let r = &slot.row;
        let kind = match r.kind {
            Where::Embed => "Kind::Embed",
            Where::Cache => "Kind::Cache",
            Where::Overlay => "Kind::Overlay",
        };
        let bytes = match &slot.source {
            Some(p) => format!("Some(include_bytes!({:?}))", p.replace('\\', "/")),
            None => "None".to_owned(),
        };
        out.push_str(&format!(
            "    Entry {{ path: {:?}, upstream: {:?}, bytes: {bytes}, len: {}, sha256: {:?}, mode: {:#o}, kind: {kind} }},\n",
            r.path, r.upstream, r.bytes, r.sha256, r.mode
        ));
    }
    out.push_str("];\n");
    out
}

// ---- SHA-256 (FIPS 180-4) ---------------------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

/// SHA-256 의 열여섯 자리 소문자 hex 가 아니라 64자리 — 바이트 열의 해시.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut padded = data.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend(((data.len() as u64).wrapping_mul(8)).to_be_bytes());
    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}
