//! `moai pstack` — 바이너리가 품은 upstream pstack 의 글을 읽는다(moai-usre.2tn).
//!
//! **`status`·`ls`·`show` 는 읽기만 한다.** 트래커를 안 찾고 디스크에 아무것도 안 쓴다 — 규칙(`[split] rule`)과도 무관하게
//! 선다. 이름을 표(`crate::pstack`)의 줄로 풀어 그 바이트를 건넬 뿐이다. 이슈의 뜻을 판단하는 `if` 는 여기 없다.
//!
//! **`path` 는 사람의 캐시 디렉터리에 쓴다**(moai-usre.r4e) — 품은 트리를 풀고 그 자리를 댄다. 쓰는 일은 전부
//! `crate::pstack::cache` 가 한다(원자적 rename·경로 검사·링크 거절). 이름이 무거운 파일을 가리키면 `crate::pstack::fetch`
//! 가 그것을 받아 같은 길로 둔다(moai-usre.4z5) — 이 파일이 망을 직접 부르지 않는다. 이 길도 트래커가 아니다 — `store::with_write` 와
//! 무관하고 `.moai` 를 열지 않는다.

use super::{Ctx, Fail, R};
use crate::cli::{PstackArgs, PstackCmd};
use crate::fail::code;
use crate::i18n::{fill, say};
use crate::pstack::{self, Entry, Kind, cache, fetch};
use std::io::Write as _;

pub fn run(ctx: &Ctx, args: PstackArgs) -> R<Vec<String>> {
    match args.cmd {
        None => status(ctx),
        Some(PstackCmd::Ls { head }) => ls(ctx, head.as_deref()),
        Some(PstackCmd::Show { name }) => show(ctx, &name),
        Some(PstackCmd::Path { name }) => path(ctx, name.as_deref()),
    }
}

/// 천 단위를 쉼표로 끊은 수 — 사람 화면에서 바이트 수가 읽히게.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn status(ctx: &Ctx) -> R<Vec<String>> {
    let lang = ctx.lang();
    let (embed, overlay, cache) =
        (pstack::totals(Kind::Embed), pstack::totals(Kind::Overlay), pstack::totals(Kind::Cache));
    let licenses = pstack::licenses();
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Count {
            files: usize,
            bytes: u64,
        }
        #[derive(serde::Serialize)]
        struct License {
            path: &'static str,
            copyright: &'static str,
        }
        #[derive(serde::Serialize)]
        struct Out {
            commit: &'static str,
            repo: &'static str,
            date: &'static str,
            digest: &'static str,
            licenses: Vec<License>,
            embedded: Count,
            overlay: Count,
            cache: Count,
        }
        let count = |(files, bytes): (usize, u64)| Count { files, bytes };
        return super::json_line(&Out {
            commit: pstack::PIN_COMMIT,
            repo: pstack::PIN_REPO,
            date: pstack::PIN_DATE,
            digest: pstack::DIGEST,
            licenses: licenses.iter().map(|&(path, copyright)| License { path, copyright }).collect(),
            embedded: count(embed),
            overlay: count(overlay),
            cache: count(cache),
        });
    }
    // **갈래마다 제 `say` 를 적는다** — 키를 변수로 고르면 소스를 훑는 시험(`i18n::tests::keys_in`)의 눈에서 사라진다.
    let sized = |said: &str, (files, bytes): (usize, u64)| {
        fill(said, &[("files", &files.to_string()), ("bytes", &grouped(bytes))])
    };
    let mut out = vec![
        fill(say(lang, "pstack.pin"), &[("commit", pstack::PIN_COMMIT), ("date", pstack::PIN_DATE)]),
        fill(say(lang, "pstack.source"), &[("repo", pstack::PIN_REPO)]),
        fill(say(lang, "pstack.digest"), &[("digest", pstack::DIGEST)]),
        sized(say(lang, "pstack.embedded"), embed),
    ];
    if overlay.0 > 0 {
        out.push(sized(say(lang, "pstack.overlay"), overlay));
    }
    out.push(sized(say(lang, "pstack.cache"), cache));
    out.extend(
        licenses.iter().map(|(path, line)| fill(say(lang, "pstack.license"), &[("path", path), ("line", line)])),
    );
    Ok(out)
}

fn ls(ctx: &Ctx, head: Option<&str>) -> R<Vec<String>> {
    let rows = pstack::list(head);
    if rows.is_empty() {
        let said =
            fill(say(ctx.lang(), "pstack.ls_empty"), &[("head", &crate::text::one_line(head.unwrap_or_default()))]);
        return Err(Fail::coded(said, code::NOT_FOUND));
    }
    // 받아 온 줄인가 — `cache` 줄만 묻는다. 푼 적이 없거나 캐시 자리를 모르면 모두 아직이다. 트리의 파일은 sha256 을 견주어 본다.
    let root = cache::root();
    let fetched =
        |e: &Entry| (e.kind == Kind::Cache).then(|| root.as_deref().is_some_and(|r| cache::fetched(r, e).is_some()));
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Row {
            path: &'static str,
            bytes: u64,
            #[serde(rename = "where")]
            at: &'static str,
            /// `cache` 줄만 든다.
            #[serde(skip_serializing_if = "Option::is_none")]
            fetched: Option<bool>,
        }
        let rows: Vec<Row> =
            rows.iter().map(|e| Row { path: e.path, bytes: e.len, at: e.kind.word(), fetched: fetched(e) }).collect();
        return super::json_line(&rows);
    }
    let wide = rows.iter().map(|e| e.path.chars().count()).max().unwrap_or(0);
    let digits = rows.iter().map(|e| e.len.to_string().len()).max().unwrap_or(0);
    Ok(rows
        .iter()
        .map(|e| {
            let kind = match fetched(e) {
                Some(true) => format!("{}  fetched", e.kind.word()),
                Some(false) => format!("{}  missing", e.kind.word()),
                None => e.kind.word().to_owned(),
            };
            format!("{:<wide$}  {:>digits$}  {kind}", e.path, e.len)
        })
        .collect())
}

/// 표에 없는 이름 — 비슷한 이름을 곁들여 `not_found` 로 낸다. `show` 와 `path` 가 같은 말을 한다.
fn unknown(ctx: &Ctx, name: &str, near: &[String]) -> Fail {
    let lang = ctx.lang();
    let mut said = fill(say(lang, "pstack.not_found"), &[("name", &crate::text::one_line(name))]);
    if !near.is_empty() {
        said.push('\n');
        said.push_str(&fill(say(lang, "pstack.did_you_mean"), &[("names", &near.join(", "))]));
    }
    Fail::coded(said, code::NOT_FOUND)
}

fn show(ctx: &Ctx, name: &str) -> R<Vec<String>> {
    let lang = ctx.lang();
    let entry: &Entry = pstack::find(name).map_err(|near| unknown(ctx, name, &near))?;
    // 받아 온 `cache` 줄은 트리의 파일을 sha256 으로 다시 견준 바이트만 낸다 — 누가 바꿔 둔 파일은 원문이 아니다.
    // 받지 않았거나 바뀌었으면 바이너리에 없는 줄과 같은 안내다(`path` 가 받아 온다).
    let owned;
    let bytes: &[u8] = match entry.bytes {
        Some(bytes) => bytes,
        None => {
            owned = cache::root().and_then(|root| cache::fetched(&root, entry));
            match owned.as_deref() {
                Some(bytes) => bytes,
                None => {
                    let said = fill(say(lang, "pstack.not_embedded"), &[("path", entry.path)]);
                    return Err(Fail::coded(said, code::UNSUPPORTED));
                }
            }
        }
    };
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Out<'a> {
            path: &'a str,
            bytes: u64,
            sha256: &'a str,
            #[serde(rename = "where")]
            at: &'a str,
            upstream: Option<&'a str>,
            mode: String,
            /// 글이 UTF-8 이면 그 글, 아니면 `null` — 바이트 그대로는 사람 화면(`--json` 없이)이 낸다.
            text: Option<&'a str>,
        }
        return super::json_line(&Out {
            path: entry.path,
            bytes: entry.len,
            sha256: entry.sha256,
            at: entry.kind.word(),
            upstream: Some(entry.upstream).filter(|u| !u.is_empty()),
            mode: format!("{:o}", entry.mode),
            text: std::str::from_utf8(bytes).ok(),
        });
    }
    // **바이트를 그대로 낸다** — 줄바꿈을 더하지 않고 색도 안 입힌다. `lib::print` 는 줄을 이어 끝에 `\n` 을 붙이고
    // `anstream` 은 ESC 를 걷으니, 원문이라는 약속(`show | sha256sum` == MANIFEST)을 깬다. 받는 쪽이 닫힌 것은 조용히
    // 그친다(`moai show | head`).
    let wrote = {
        let mut out = std::io::stdout().lock();
        out.write_all(bytes).and_then(|()| out.flush())
    };
    match wrote {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
            Err(Fail::new(fill(say(lang, "warn.stdout_lost"), &[("why", &e.to_string())])))
        }
        _ => Ok(Vec::new()),
    }
}

/// `moai pstack path [<이름>]` — 품은 트리를 캐시에 풀고(없거나 다른 파일만 쓴다) 그 안의 절대 경로를 한 줄로 낸다.
///
/// **이름은 쓰기 전에 푼다** — 없는 이름이 캐시를 건드리지 않는다. 사람 화면은 경로 한 줄뿐이라 셸의 `$(…)` 가 그대로
/// 받는다. 이름이 `cache` 갈래 파일이나 그 머리(`skills/statechart`·`docs/guide/images`)를 가리키면 **빠진 파일만** 고정한
/// 커밋에서 받아 둔다(moai-usre.4z5) — 받는 중 한 줄과 못 받은 것 한 줄은 stderr 로 가고, 못 받아도 종료는 0 이다. 이름
/// 없는 `path` 는 아무것도 안 받는다.
fn path(ctx: &Ctx, name: Option<&str>) -> R<Vec<String>> {
    let lang = ctx.lang();
    let (tree_path, wanted): (&str, Vec<&'static Entry>) = match name {
        None => ("pstack", Vec::new()),
        Some(arg) => match pstack::locate(arg).map_err(|near| unknown(ctx, arg, &near))? {
            pstack::Spot::File(e) => (e.path, if e.kind == Kind::Cache { vec![e] } else { Vec::new() }),
            pstack::Spot::Dir(dir) => (dir, pstack::cache_rows_under(dir)),
        },
    };
    let base = cache::dir().ok_or_else(|| Fail::coded(say(lang, "pstack.no_cache_dir").to_string(), code::ERROR))?;
    let tree = cache::materialize(&base).map_err(|e| {
        let said =
            fill(say(lang, "pstack.cache_failed"), &[("path", &base.display().to_string()), ("why", &e.to_string())]);
        Fail::coded(said, code::ERROR)
    })?;
    let target = cache::at(&tree.root, tree_path);
    let missing = fetch::pending(&wanted, &tree.root);
    let got = if missing.is_empty() {
        fetch::Report::default()
    } else {
        let bytes: u64 = missing.iter().map(|e| e.len).sum();
        super::tell(&fill(
            say(lang, "pstack.fetching"),
            &[("path", tree_path), ("files", &missing.len().to_string()), ("bytes", &grouped(bytes))],
        ));
        fetch::fetch(&missing, &tree.root, &fetch::base())
    };
    // 못 받은 것은 **한 줄** — 파일마다 한 줄이 아니라 수와 첫 까닭이다. 자세한 것은 `--json` 의 `skipped` 에 있다.
    if let Some((_, why)) = got.skipped.first() {
        let why = crate::text::one_line(why);
        let said = if got.skipped.len() == 1 {
            fill(say(lang, "pstack.skipped_one"), &[("path", tree_path), ("why", &why)])
        } else {
            fill(
                say(lang, "pstack.skipped"),
                &[("path", tree_path), ("files", &got.skipped.len().to_string()), ("why", &why)],
            )
        };
        super::tell(&said);
    }
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Skip<'a> {
            path: &'a str,
            why: &'a str,
        }
        #[derive(serde::Serialize)]
        struct Out<'a> {
            root: String,
            pstack: String,
            path: String,
            commit: &'a str,
            digest: &'a str,
            wrote: bool,
            written: usize,
            fetched: &'a [&'static str],
            skipped: Vec<Skip<'a>>,
        }
        let show = |p: &std::path::Path| p.display().to_string();
        return super::json_line(&Out {
            root: show(&tree.root),
            pstack: show(&cache::at(&tree.root, "pstack")),
            path: show(&target),
            commit: pstack::PIN_COMMIT,
            digest: pstack::DIGEST,
            wrote: tree.wrote > 0,
            written: tree.wrote,
            fetched: &got.fetched,
            skipped: got.skipped.iter().map(|(path, why)| Skip { path, why }).collect(),
        });
    }
    Ok(vec![target.display().to_string()])
}

#[cfg(test)]
mod tests {
    use super::grouped;

    #[test]
    fn the_byte_counts_read_with_thousands_separators() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(622_598), "622,598");
        assert_eq!(grouped(5_986_359), "5,986,359");
    }
}
