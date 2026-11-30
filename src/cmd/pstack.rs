//! `moai pstack` — 바이너리가 품은 upstream pstack 의 글을 읽는다(moai-usre.2tn).
//!
//! **읽기만 한다.** 트래커를 안 찾고 디스크에 아무것도 안 쓴다 — 규칙(`[split] rule`)과도 무관하게 선다. 이름을 표
//! (`crate::pstack`)의 줄로 풀어 그 바이트를 건넬 뿐이다. 이슈의 뜻을 판단하는 `if` 는 여기 없다.

use super::{Ctx, Fail, R};
use crate::cli::{PstackArgs, PstackCmd};
use crate::fail::code;
use crate::i18n::{fill, say};
use crate::pstack::{self, Entry, Kind};
use std::io::Write as _;

pub fn run(ctx: &Ctx, args: PstackArgs) -> R<Vec<String>> {
    match args.cmd {
        None => status(ctx),
        Some(PstackCmd::Ls { head }) => ls(ctx, head.as_deref()),
        Some(PstackCmd::Show { name }) => show(ctx, &name),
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
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Row {
            path: &'static str,
            bytes: u64,
            #[serde(rename = "where")]
            at: &'static str,
        }
        let rows: Vec<Row> = rows.iter().map(|e| Row { path: e.path, bytes: e.len, at: e.kind.word() }).collect();
        return super::json_line(&rows);
    }
    let wide = rows.iter().map(|e| e.path.chars().count()).max().unwrap_or(0);
    let digits = rows.iter().map(|e| e.len.to_string().len()).max().unwrap_or(0);
    Ok(rows.iter().map(|e| format!("{:<wide$}  {:>digits$}  {}", e.path, e.len, e.kind.word())).collect())
}

fn show(ctx: &Ctx, name: &str) -> R<Vec<String>> {
    let lang = ctx.lang();
    let entry: &Entry = pstack::find(name).map_err(|near| {
        let mut said = fill(say(lang, "pstack.not_found"), &[("name", &crate::text::one_line(name))]);
        if !near.is_empty() {
            said.push('\n');
            said.push_str(&fill(say(lang, "pstack.did_you_mean"), &[("names", &near.join(", "))]));
        }
        Fail::coded(said, code::NOT_FOUND)
    })?;
    let Some(bytes) = entry.bytes else {
        let said = fill(say(lang, "pstack.not_embedded"), &[("path", entry.path)]);
        return Err(Fail::coded(said, code::UNSUPPORTED));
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
