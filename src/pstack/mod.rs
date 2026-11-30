//! 바이너리가 품은 upstream pstack 의 사본과 moai 의 덧붙임(moai-usre.2tn).
//!
//! 이 모듈이 **읽기만** 한다 — 디스크에 푸는 것은 [`cache`] 한 곳이다(moai-usre.r4e).
//!
//! 표는 `build.rs` 가 `vendor/cursor-plugins/MANIFEST.tsv` 의 `embed` 줄과 `src/pstack/overlay/**` 에서 짓는다
//! (`build/pstack.rs`). 여기는 그 표를 **읽기만 한다** — 이름을 표의 줄로 풀고, 줄의 바이트를 건넨다.
//!
//! **인자는 표에서만 풀린다.** 사용자가 친 글을 파일 시스템 경로에 잇는 길이 없다 — `../Cargo.toml`·`/etc/passwd`
//! ·`pstack\..\x` 는 표에 없는 이름일 뿐이다. 디스크에 아무것도 안 쓰고 트래커도 안 연다.

pub mod cache;

use std::cmp::min;

// 빌드가 표를 지을 때 쓰는 경로 검사와 **같은 파일**이다(`build/pstack.rs`) — 푸는 쪽([`cache`])이 따로 한 벌을 두면
// 빌드가 거른 이름을 푸는 쪽이 받는 날이 온다. 안 쓰는 함수(sha256·표 짓기)는 이 파일의 `allow(dead_code)` 가 덮는다.
#[path = "../../build/pstack.rs"]
mod rules;

/// 한 줄이 어디에 사는가.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// upstream 의 파일이고 바이너리가 바이트째 품는다.
    Embed,
    /// upstream 의 파일이지만 무거워서 처음 쓸 때 받는다 — 표에는 줄만 있다.
    Cache,
    /// moai 가 덧붙인 파일 — `src/pstack/overlay/` 에서 왔고 upstream 에는 없다.
    Overlay,
}

impl Kind {
    /// `ls` 의 `where` 칸과 `--json` 의 값.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Embed => "embed",
            Kind::Cache => "cache",
            Kind::Overlay => "overlay",
        }
    }
}

/// 표의 한 줄. `bytes` 는 `Embed`·`Overlay` 만 든다.
#[derive(Debug)]
pub struct Entry {
    pub path: &'static str,
    /// upstream 저장소의 경로. 덧붙임은 비었다.
    pub upstream: &'static str,
    pub bytes: Option<&'static [u8]>,
    pub len: u64,
    pub sha256: &'static str,
    pub mode: u32,
    pub kind: Kind,
}

// `PIN_REPO`·`PIN_COMMIT`·`PIN_DATE`·`DIGEST`·`ENTRIES` — 경로 차례로 선 표.
include!(concat!(env!("OUT_DIR"), "/pstack_table.rs"));

/// 갈래 하나의 파일 수와 바이트 합.
pub fn totals(kind: Kind) -> (usize, u64) {
    ENTRIES.iter().filter(|e| e.kind == kind).fold((0, 0), |(n, b), e| (n + 1, b + e.len))
}

/// 두 LICENSE 의 `Copyright` 줄 — 표에서 읽는다. (트리 경로, 줄) 쌍이고, 표에 LICENSE 가 없으면 빠진다.
pub fn licenses() -> Vec<(&'static str, &'static str)> {
    ["pstack/LICENSE", "cursor-team-kit/LICENSE"]
        .into_iter()
        .filter_map(|path| {
            let text = std::str::from_utf8(exact(path)?.bytes?).ok()?;
            let line = text.lines().find(|l| l.starts_with("Copyright"))?.trim();
            Some((path, line))
        })
        .collect()
}

fn exact(path: &str) -> Option<&'static Entry> {
    ENTRIES.binary_search_by(|e| e.path.cmp(path)).ok().map(|i| &ENTRIES[i])
}

/// 이름 풀이의 차례 — **첫 것이 이긴다.** `{}` 자리에 인자가 든다. 첫 줄은 인자를 트리 경로로 보는 것이다.
const RESOLVE: &[&str] = &[
    "{}",
    "pstack/{}",
    "pstack/skills/{}/SKILL.md",
    "pstack/skills/poteto-mode/playbooks/{}.md",
    "pstack/skills/poteto-mode/{}.md",
    "pstack/agents/{}.md",
    "pstack/docs/harness/{}.md",
    "cursor-team-kit/skills/{}/SKILL.md",
];

fn resolve(arg: &str) -> Option<&'static Entry> {
    RESOLVE.iter().find_map(|shape| exact(&shape.replacen("{}", arg, 1)))
}

/// 이름 하나를 표의 줄로 푼다. 없으면 비슷한 이름 몇 개를 낸다(`Err`) — 그 이름은 그대로 `find` 에 넣어 돌아온다.
pub fn find(arg: &str) -> Result<&'static Entry, Vec<String>> {
    resolve(arg).ok_or_else(|| similar(arg))
}

/// 줄의 짧은 이름 — [`RESOLVE`] 의 틀에서 `{}` 자리가 되는 글. 짧은 이름이 없는 줄(README·스크립트…)은 `None`.
fn short(path: &str) -> Option<&str> {
    let between = |head: &str, tail: &str| path.strip_prefix(head)?.strip_suffix(tail).filter(|n| !n.contains('/'));
    between("pstack/skills/", "/SKILL.md")
        .or_else(|| between("pstack/skills/poteto-mode/playbooks/", ".md"))
        .or_else(|| between("pstack/skills/poteto-mode/", ".md"))
        .or_else(|| between("pstack/agents/", ".md"))
        .or_else(|| between("pstack/docs/harness/", ".md"))
        .or_else(|| between("cursor-team-kit/skills/", "/SKILL.md"))
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            row.push(min(min(row[j] + 1, prev[j + 1] + 1), prev[j] + usize::from(ca != cb)));
        }
        prev = row;
    }
    prev[b.len()]
}

/// 비슷한 짧은 이름 — 인자를 품었거나 글자 몇 개 차이인 것, 가까운 순서로 다섯까지. **풀면 같은 줄로 돌아오는 이름만**
/// 낸다(앞선 틀이 가로채는 이름은 권하지 않는다).
fn similar(arg: &str) -> Vec<String> {
    let want = arg.to_lowercase();
    let reach = (want.chars().count() / 3).max(2);
    let mut found: Vec<(usize, &str)> = ENTRIES
        .iter()
        .filter_map(|e| {
            let name = short(e.path)?;
            let d = distance(&want, &name.to_lowercase());
            let near = (!want.is_empty() && name.to_lowercase().contains(&want)) || d <= reach;
            (near && resolve(name).is_some_and(|got| std::ptr::eq(got, e))).then_some((d, name))
        })
        .collect();
    found.sort();
    found.dedup();
    found.into_iter().take(5).map(|(_, n)| n.to_owned()).collect()
}

/// `path` 가 가리키는 자리 — 파일 하나이거나 트리의 디렉터리 하나.
#[derive(Debug)]
pub enum Spot {
    File(&'static Entry),
    /// 트리 경로(`pstack/skills/poteto-mode`). 표의 줄에서 잘라 낸 글이라 인자가 그대로 들지 않는다.
    Dir(&'static str),
}

/// 디렉터리를 푸는 틀 — [`RESOLVE`] 의 파일 틀과 같은 머리들이다. 인자 끝의 `/` 는 뗀다.
const DIR_SHAPES: &[&str] = &[
    "{}",
    "pstack/{}",
    "pstack/skills/{}",
    "pstack/skills/poteto-mode/{}",
    "pstack/docs/{}",
    "pstack/docs/harness/{}",
    "cursor-team-kit/skills/{}",
];

/// 표의 줄 가운데 `head/` 아래에 드는 것이 있으면 그 `head`(표의 줄에서 잘라 낸 글)를 낸다.
fn dir_named(head: &str) -> Option<&'static str> {
    if head.is_empty() {
        return None;
    }
    ENTRIES
        .iter()
        .find(|e| e.path.len() > head.len() && e.path.starts_with(head) && e.path.as_bytes()[head.len()] == b'/')
        .map(|e| &e.path[..head.len()])
}

/// `moai pstack path` 의 인자를 푼다 — 파일 이름이 먼저고(`show` 와 같은 차례), 없으면 디렉터리다. **어느 쪽도 표에서만
/// 푼다**: 돌아오는 경로는 표의 줄에서 나온 글이라 `..`·절대 경로·`\` 는 그냥 없는 이름이다.
pub fn locate(arg: &str) -> Result<Spot, Vec<String>> {
    if let Some(entry) = resolve(arg) {
        return Ok(Spot::File(entry));
    }
    let bare = arg.trim_end_matches('/');
    DIR_SHAPES
        .iter()
        .find_map(|shape| dir_named(&shape.replacen("{}", bare, 1)))
        .map(Spot::Dir)
        .ok_or_else(|| similar(arg))
}

/// `dir/` 아래의 `cache` 줄들 — 아직 풀어 둘 수 없는(받기 전의) 파일. 경로 차례다.
pub fn cache_rows_under(dir: &str) -> Vec<&'static str> {
    let head = format!("{dir}/");
    ENTRIES.iter().filter(|e| e.kind == Kind::Cache && e.path.starts_with(&head)).map(|e| e.path).collect()
}

/// `dir/` 아래 줄의 수 — 그 디렉터리가 `cache` 줄만 들었는지(`cache_rows_under` 와 같으면 그렇다) 가리는 데 쓴다.
pub fn rows_under(dir: &str) -> usize {
    let head = format!("{dir}/");
    ENTRIES.iter().filter(|e| e.path.starts_with(&head)).count()
}

/// `ls` 의 머리 — 인자를 트리 경로의 머리로도, `pstack/` 아래 몇 군데의 머리로도 본다. 머리가 없으면 전부.
pub fn list(head: Option<&str>) -> Vec<&'static Entry> {
    let Some(head) = head else { return ENTRIES.iter().collect() };
    let heads: Vec<String> = ["", "pstack/", "pstack/skills/", "pstack/skills/poteto-mode/", "pstack/docs/"]
        .iter()
        .map(|lead| format!("{lead}{head}"))
        .collect();
    ENTRIES.iter().filter(|e| heads.iter().any(|h| e.path.starts_with(h.as_str()))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_path_order_without_repeats() {
        assert!(ENTRIES.windows(2).all(|w| w[0].path < w[1].path));
    }

    #[test]
    fn embed_and_overlay_lines_carry_their_bytes_and_cache_lines_do_not() {
        for e in ENTRIES {
            match e.kind {
                Kind::Cache => assert!(e.bytes.is_none(), "{}", e.path),
                _ => assert_eq!(e.bytes.map(|b| b.len() as u64), Some(e.len), "{}", e.path),
            }
        }
    }

    #[test]
    fn names_resolve_in_the_order_the_epic_fixed() {
        let path = |n: &str| find(n).unwrap().path;
        assert_eq!(path("poteto-mode"), "pstack/skills/poteto-mode/SKILL.md");
        assert_eq!(path("bug-fix"), "pstack/skills/poteto-mode/playbooks/bug-fix.md");
        assert_eq!(path("worker"), "pstack/skills/poteto-mode/worker.md");
        assert_eq!(path("poteto-agent"), "pstack/agents/poteto-agent.md");
        assert_eq!(path("deslop"), "cursor-team-kit/skills/deslop/SKILL.md");
        // 정확한 트리 경로가 먼저고, `pstack/` 을 뗀 꼴도 선다.
        assert_eq!(path("pstack/skills/poteto-mode/SKILL.md"), "pstack/skills/poteto-mode/SKILL.md");
        assert_eq!(path("skills/poteto-mode/SKILL.md"), "pstack/skills/poteto-mode/SKILL.md");
        assert_eq!(path("LICENSE"), "pstack/LICENSE");
    }

    #[test]
    fn a_name_the_table_lacks_stays_lacking_whatever_it_looks_like() {
        for bad in
            ["", "nope", "../Cargo.toml", "/etc/passwd", "pstack\\..\\x", "pstack/../Cargo.toml", "bug-fix/", "BUG-FIX"]
        {
            assert!(find(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_near_miss_names_candidates_that_resolve_back() {
        let near = find("bug-fx").unwrap_err();
        assert!(near.contains(&"bug-fix".to_owned()), "{near:?}");
        assert!(near.len() <= 5);
        assert!(near.iter().all(|n| find(n).is_ok()));
    }

    #[test]
    fn the_two_licenses_give_their_copyright_lines() {
        let got = licenses();
        assert_eq!(got.len(), 2);
        assert!(got[0].1.contains("Lauren Tan"), "{got:?}");
        assert!(got[1].1.contains("Cursor"), "{got:?}");
    }
}
