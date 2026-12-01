//! `blocked_by` 를 고친다.
//!
//! **막히는 쪽에 쓴다.** `moai link A --blocks B` 는 A 가 B 를 막는다는
//! 뜻이고, 그것을 `B.blocked_by` 에 A 를 더하는 것으로 적는다. 그래야 A 를
//! 닫을 때 A 줄만 쓰면 된다.

use super::{Ctx, Fail, R};
use crate::cli::LinkArgs;
use crate::model::{self, Issue};
use crate::report::creates_cycle;
use crate::style::{self, paint};

pub fn run(ctx: &Ctx, args: LinkArgs) -> R<Vec<String>> {
    if args.blocks.is_empty() && args.unblocks.is_empty() {
        return Err(Fail::new(crate::i18n::say(ctx.lang(), "refuse.link_needs_side")));
    }
    // 같은 id 가 둘 다에 있으면 어느 쪽이 이기는지 조용히 정하지 않는다.
    if let Some(dup) = args.blocks.iter().find(|b| args.unblocks.contains(b)) {
        return Err(Fail::new(crate::i18n::fill(
            crate::i18n::say(ctx.lang(), "refuse.link_both_ways"),
            &[("id", dup)],
        )));
    }
    let repo = super::open_repo(ctx)?;

    // `(대상, 막을지 없앨지)`. 어느 쪽에서 왔는지를 갖고 있어야, 다시
    // `args.blocks.contains` 로 되짚어 묻다가 판단을 두 번 다르게 하는
    // 일이 없다.
    let edits: Vec<(String, bool)> =
        args.blocks.iter().map(|t| (t.clone(), true)).chain(args.unblocks.iter().map(|t| (t.clone(), false))).collect();

    // **말은 락 밖에서 한 번 푼다**(리뷰 moai-t6z9.bd6 11번, `edit` 이 이미 그 꼴이다).
    // 닫힘 안에서 `ctx.lang()` 을 처음 부르면 그 첫 부름이 사용자 설정을 여는데, 그 자리는
    // `.moai/lock` 을 쥔 채다 — `with_write` 가 `lang` 을 **묻는 길**로 받는 까닭이 그것이라
    // 닫힘 쪽만 그대로 두면 그 약속이 반쪽이 된다. 값은 `OnceLock` 하나라 뒤의 부름은 공짜다.
    let lang = ctx.lang();
    let (touched, read): (Vec<(Issue, bool)>, super::Read) = repo.with_write_after(
        || lang,
        |issues, unread, cfg, _| {
            // **막는 쪽은 아카이브에 있어도 된다**(moai-tzzt) — `moai archive` 가 옮긴 닫힌 줄도 있는 줄이고, 보드는
            // 그것을 문맥으로 읽어 `dangling_blocked_by` 로 안 센다. 막는 쪽은 읽기만 하므로 되살리지 않는다. 막히는
            // 쪽은 이 쓰기가 고치는 줄이라 산 줄이라야 한다 — `edit`·`note` 가 아카이브의 줄을 안 고치는 것과 같다.
            // 막히는 쪽이 되살린 묶음이면 그 칸도 아카이브에 남은 멤버에서 읽는다([`super::archived_with_groups`]) —
            // 아래 `read_of` 가 내는 칸이다. 막는 쪽은 참조만 잰다.
            let targets: Vec<&str> = edits.iter().map(|(t, _)| t.as_str()).collect();
            let wanted: Vec<&str> = std::iter::once(args.id.as_str()).chain(targets.iter().copied()).collect();
            let archived = match super::archived_with_groups(&repo.root, issues, &targets)? {
                found if found.is_empty() => super::archived_for(&repo.root, issues, &wanted)?,
                found => found,
            };
            let context = super::in_context(issues, &archived, unread);
            // 막는 쪽의 존재는 **더할 때만** 따진다. `--unblocks` 만이면 그것이
            // 이미 지워졌을 수 있고, 그때도 남은 참조는 풀려야 한다 — 아니면
            // `status` 가 드러낸 끊긴 참조를 손으로 파일을 고쳐야만 없앨 수 있다.
            if !args.blocks.is_empty() {
                let Some(blocker) = context.iter().find(|i| i.id == args.id) else {
                    return Err(Fail::not_found(&args.id, lang));
                };
                // **담아 둔 생각은 막지 않는다.** backlog 는 보통 `done` 에 닿지
                // 않으므로, 막게 두면 막힌 이슈가 영영 안 풀리면서 `status` 는
                // 그것을 "계획이 멈춘 자리" 로 센다 — 도구가 스스로 만든 막다른
                // 길이고, 막는 쪽이 목록에 안 나오니 풀 방법도 안 보인다.
                if crate::report::is_backlog(blocker) {
                    return Err(backlog_blocker(&args.id, lang));
                }
            }
            for (target, wants_block) in &edits {
                let Some(t) = issues.iter().find(|i| &i.id == target) else {
                    return Err(Fail::not_found(target, lang));
                };
                // 막히는 쪽도 마찬가지다. 생각은 집는 것이 아니라서 막힐 것도 없다.
                if *wants_block && crate::report::is_backlog(t) {
                    return Err(Fail::coded(
                        crate::i18n::fill(crate::i18n::say(lang, "refuse.link_backlog_blocked"), &[("id", target)]),
                        super::code::BAD_TARGET,
                    ));
                }
                // 고리는 아카이브의 줄을 지나서도 잰다 — 막는 쪽이 아카이브에 있으면 그 위의 막음도 거기 있다.
                if *wants_block && creates_cycle(&context, &args.id, target) {
                    return Err(loop_refusal(&args.id, target, lang));
                }
            }

            drop(context);
            // **`updated_at` 의 시각은 락을 쥔 뒤에 뜬다**(moai-3hgm.pp2, `edit`·`mv` 의 리뷰 moai-u5bk.3wq 와 한 자). 밖에서
            // 뜨면 락을 늦게 잡은 이 쓰기가 그새 옆이 담은 줄보다 이른 도장을 찍어 줄의 도장이 거꾸로 간다.
            let at = model::now();
            let mut out = Vec::new();
            for (target, wants_block) in edits {
                let t = issues.iter_mut().find(|i| i.id == target).expect("위에서 존재를 확인했다");
                let has = t.blocked_by.contains(&args.id);
                if wants_block == has {
                    continue; // 이미 원하는 모양이다
                }
                if wants_block {
                    t.blocked_by.push(args.id.clone());
                } else {
                    t.blocked_by.retain(|b| b != &args.id);
                }
                let kept = t.status.clone();
                t.updated_at = at.clone();
                t.normalize();
                // **안 바꾼 칸은 다시 안 묻는다 — `store::with_write`·`edit` 과 한 자다**
                // (moai-hym7). 막음은 `blocked_by` 에 쓰지 칸에 쓰지 않으므로, 여기서 칸
                // 이름을 다시 물으면 `config` 에서 칸 이름을 고친 뒤 옛 이름에 선 줄은
                // 막지도 풀지도 못한다 — 끊긴 참조를 도구 안에서 못 없애는 자리다.
                // 말은 여기서 편다(moai-yve0) — 이미 선 줄이라 가리키는 말은 그 id 다.
                t.validate_keeping(cfg, t.status == kept)
                    .map_err(|why| Fail::new(crate::view::invalid(lang, &crate::store::At::Id(t.id.clone()), &why)))?;
                out.push((t.clone(), wants_block));
            }
            // 막히는 쪽이 묶음일 수 있다 — 적힌 칸을 그대로 내면 받는 쪽이 안 읽히는
            // 칸을 읽는다(`cmd::Row`).
            let ids: Vec<&str> = out.iter().map(|(i, _)| i.id.as_str()).collect();
            let read = super::read_of(&super::in_context(issues, &archived, unread), cfg, &ids, ctx.json);
            Ok((vec![], (out, read)))
        },
        |_| Ok(()),
    )?;

    if ctx.json {
        let rows: Vec<super::Row> = touched.iter().map(|(i, _)| super::Row::from(i, &read)).collect();
        return super::json_line(&rows);
    }
    if touched.is_empty() {
        // `edit` 과 **한 키다**(`edit.nothing_changed`, moai-95g1) — 같은 문장을 두 벌로 두면
        // 한 도구가 같은 처지를 두 말로 말한다(리뷰). 이 줄과 아래 화살표 줄은 서로 배타라
        // 한 판에 같이 서지 않는다 — 나머지 `link` 의 글은 그 표면의 차례에 옮긴다.
        let said = crate::i18n::say(lang, "edit.nothing_changed");
        return Ok(vec![format!("{}  {}", paint(style::ID, &args.id), paint(style::DIM, said))]);
    }
    Ok(touched
        .iter()
        .map(|(t, wants_block)| {
            format!(
                "{}  {}  {}",
                paint(style::ID, &args.id),
                paint(
                    style::DIM,
                    match wants_block {
                        true => crate::i18n::say(lang, "link.blocks"),
                        false => crate::i18n::say(lang, "link.unblocks"),
                    }
                ),
                paint(style::ID, &t.id),
            )
        })
        .collect())
}

/// 담아 둔 생각을 막는 쪽으로 세우는 쓰기의 거절 — `link` 와 계획의 `after:`([`super::add::create_drafts`])가 **한 글**을
/// 쓴다(moai-bpz4 리뷰). 두 벌로 적으면 한쪽만 고치는 날 같은 막음을 두 말로 거절한다.
pub(crate) fn backlog_blocker(id: &str, lang: crate::i18n::Lang) -> Fail {
    Fail::coded(
        format!(
            "{}\n      {}",
            crate::i18n::fill(crate::i18n::say(lang, "refuse.link_backlog_blocker"), &[("id", id)]),
            crate::i18n::fill(crate::i18n::say(lang, "refuse.link_backlog_promote"), &[("id", id)]),
        ),
        super::code::BAD_TARGET,
    )
}

/// `id` 가 `target` 을 막으면 고리가 되는 쓰기의 거절([`creates_cycle`]) — [`backlog_blocker`] 와 같은 까닭으로 한 자리다.
/// `target` 은 가리키는 말 그대로 싣는다: 계획의 새 줄은 id 가 아니라 제목으로 가리킨다(`store::admit` 의 moai-1rkl).
pub(crate) fn loop_refusal(id: &str, target: &str, lang: crate::i18n::Lang) -> Fail {
    Fail::coded(
        crate::i18n::fill(crate::i18n::say(lang, "refuse.link_cycle"), &[("id", id), ("target", target)]),
        super::code::BAD_INPUT,
    )
}
