//! 상태를 옮긴다.
//!
//! **순서를 건너뛰어도, 되돌려도, 막지 않는다.** 이 도구에 승인은 없다 —
//! 되감긴 것과 오래 멈춘 것은 `moai status` 가 드러낸다. 여기서 막기
//! 시작하면 그게 게이트고, 이전 시도가 정확히 그것으로 죽었다.

use super::{Ctx, Fail, R};
use crate::cli::MvArgs;
use crate::model::{self, Issue, JournalEntry, Status};
use crate::style::{self, paint};

#[derive(Default)]
struct Moved {
    /// Rows actually reopened from archive, for cleanup after the live commit.
    restored: std::collections::BTreeSet<String>,
    /// 못 찾은 줄이 있을 때, 그 줄이 들었을 수 있는데 못 읽은 아카이브 자리 — 파일째 못 읽은 것과 그 id 를 대는 못 읽은 줄.
    unread_archive: Vec<String>,
    /// 옮긴 이슈와 그것이 있던 칸.
    done: Vec<(Issue, Status)>,
    /// 이미 그 칸에 있던 것.
    already: Vec<String>,
    missing: Vec<String>,
    /// `--from` 을 걸었는데 그 사이 칸이 달라진 줄 — (그 줄, 지금 칸).
    stale: Vec<(String, String)>,
    /// 옮긴 것 중 계획에서 빠진 것 — (그 줄, 실제로 미룬 줄).
    shelved: Vec<(String, Vec<String>)>,
    /// 옮기려 한 묶음 → 멤버에서 읽은 칸. 적힌 칸은 어디서도 안 읽힌다.
    read: super::Read,
    /// 그 가운데 **끝난 멤버가 있는** 묶음 — 남은 멤버를 미뤄 접히는 것.
    finished: std::collections::BTreeSet<String>,
    /// `done` 으로 옮겨 **이로써 집을 수 있게 된 일**(moai-942k, `report::Freed::unblocked`).
    unblocked: Vec<Issue>,
    /// 그 쓰기로 **이제 닫을 수 있게 된 부모**(moai-j4xs, `report::Freed::closable`).
    closable: Vec<Issue>,
    /// 닫은 줄과 **같은 에픽에서 다음에 집을 것**(moai-j4xs, `report::Freed::next`).
    next: Vec<Issue>,
    /// 이 쓰기가 연 셋(`unblocked`·`closable`·`next`)이 든 에픽 — `--json` 의 `derived_epic`
    /// 이 읽는다(moai-wuzi). **`read` 와 따로 든다**: 그쪽은 *옮기려 한* 줄의 지도라, 연 줄을
    /// 거기에 섞으면 그 줄들이 `stands` 안내에도 서서 옮긴 적 없는 묶음의 칸을 말한다.
    freed: super::Read,
    /// `--take` 로 담당을 바꾼 줄과 그 전의 담당(moai-0zjo).
    taken: Vec<Whose>,
    /// `--take` 없이 **시작 칸으로 옮긴** 내 것 아닌 줄 — 막지 않고 한 줄로 알린다(moai-0zjo).
    theirs: Vec<Whose>,
    /// 이 쓰기가 **처음 집은 unit**([`crate::report::starts_unit`] — 시작 칸 밖에서 시작 칸으로 든 일 줄, 리뷰 이슈·묶음·
    /// 이미 그 칸이던 줄·시작 칸 사이의 이동은 아니다) — `pstack` 규칙에서만 `Playbook:` 노트 안내 한 줄을 받는다
    /// (moai-vmbd). 규칙은 락 밖에서 읽으므로 여기서는 규칙 없이 모아 둔다.
    started: Vec<String>,
    /// 시작 칸에 서서 **이 쓰기 뒤 부른 사람의 것인** 줄 — 옮긴 줄이든 이미 그 칸이던 줄이든, `--take` 로 넘겨받은
    /// 줄까지. 이 세션의 집기로 적는 것은 이것뿐이다(moai-w25x.831, 리뷰 moai-w25x.54r).
    picked: Vec<String>,
}

/// 내 것이 아니던 줄 하나 — `--take` 가 넘겨받았거나 그것 없이 옮긴 것(moai-0zjo). `--json` 의 `taken`·
/// `theirs` 가 이 꼴이다.
#[derive(serde::Serialize)]
struct Whose {
    id: String,
    owner: crate::report::Owner,
    /// 이 쓰기가 본 **그때의 담당** — 파일에 적힌 이름과 메일을 합친 한 줄(`이름 (메일)`). 담당이
    /// 없던 줄에는 키가 없다(`owner` 가 `unowned` 다).
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<String>,
    /// 화면에 그릴 담당 — 설정의 `naming` 으로 합친 것. `--json` 에는 안 싣는다(`was` 가 그 값이다).
    #[serde(skip)]
    shown: Option<String>,
}

impl Whose {
    fn of(i: &Issue, owner: crate::report::Owner, naming: crate::config::Naming) -> Whose {
        // **빈 담당은 없는 것이다**(`report::owner`·`Issue::normalize` 와 같은 자) — 읽기는 정규화를 안 거쳐 손으로
        // 푼 머지의 `"assignee":""` 가 그대로 온다. 그 글을 담당으로 적으면 노트가 `Taken-over: ` 로 빈다.
        let named = i.assignee.as_deref().filter(|a| !a.trim().is_empty());
        let joined = |how| named.map(|a| model::label(a, i.assignee_email.as_deref(), how));
        Whose { id: i.id.clone(), owner, was: joined(crate::config::Naming::Full), shown: joined(naming) }
    }
}

/// `--take` 없이 집은 내 것 아닌 줄 하나의 알림 — 누구의 것인지와, 넘겨받는 줄을 댄다(moai-0zjo).
/// 남의 글자(담당)는 걸러 넣는다 — 손으로 고친 줄의 이름이 터미널을 다시 칠하지 못하게.
///
/// **내미는 줄은 그대로 쳐서 돌아야 한다**(moai-0zjo 리뷰) — id 와 칸은 셸 낱말로 감싸고(`하는 중` 같은 칸
/// 이름이 두 낱말로 갈리지 않게, 규칙 5 의 거절문과 같은 자리), `-C` 로 불렀으면 그 뿌리를 단다(`head`).
/// 꼬리는 [`crate::guide::TAKE_YES`] 다. **방금 옮겨 선 칸을 `--from` 으로 싣는다** — 그러라는 말을 듣는
/// 사이 주인이 그 줄을 다른 칸으로 옮겼으면 `--take` 가 덮지 않고 진다.
fn theirs_said(w: &Whose, head: &str, to: &str, lang: crate::i18n::Lang) -> String {
    let (id, col) = (crate::text::quoted(&w.id), crate::text::quoted(to));
    let take = format!("{head} mv {id} {col} --from {col} {}", crate::guide::TAKE_YES);
    let (id, to) = (crate::text::one_line(&w.id), crate::text::one_line(&take));
    match &w.shown {
        Some(was) => crate::i18n::fill(
            crate::i18n::say(lang, "mv.theirs"),
            &[("id", &id), ("was", &crate::text::one_line(was)), ("take", &to)],
        ),
        None => crate::i18n::fill(crate::i18n::say(lang, "mv.theirs_unowned"), &[("id", &id), ("take", &to)]),
    }
}

/// 이 줄을 **지금 사람의 것으로** 넘겨받는다(moai-0zjo, 2026-10-02 사용자 결정) — 담당을 바꾸고 그 전의
/// 담당을 `Taken-over:` 노트로 적는다. 저널에 적는 것은 여전히 넷뿐이다: 담당 필드의 바뀜은 적지
/// 않고(`edit -a` 와 같다), 넘겨받았다는 말을 노트 한 줄로 남긴다. 옮기는 쓰기와 **같은
/// `store::with_write` 안**에서 적는다 — 칸만 옮기고 담당은 못 바꾼 줄이 남지 않는다.
///
/// 노트의 담당은 `naming` 과 상관없이 이름과 메일을 다 적는다 — 노트는 파일에 남는 글이고, 설정은
/// 화면만 바꾼다.
fn take(
    i: &mut Issue,
    by: &model::Actor,
    at: &str,
    owner: crate::report::Owner,
    naming: crate::config::Naming,
) -> (Whose, JournalEntry) {
    let whose = Whose::of(i, owner, naming);
    // **노트는 한 줄이다** — 손으로 고친 담당에 줄바꿈이 들면 그 뒷줄(`model: …`)을 `work` 가 이 노트를 쓴
    // 사람의 일로 세고, 저널은 되돌릴 수 없다(moai-0zjo 리뷰).
    let note =
        format!("Taken-over: {}", whose.was.as_deref().map_or_else(|| "none".to_string(), crate::text::one_line));
    (i.assignee, i.assignee_email) = by.as_assignee();
    i.updated_at = at.to_string();
    (whose, JournalEntry::note(&i.id, &note, at, by))
}

pub fn run(ctx: &Ctx, args: MvArgs) -> R<Vec<String>> {
    let repo = super::open_repo(ctx)?;
    if args.args.len() < 2 {
        return Err(Fail::coded(
            // **두 줄은 키 둘이다.** 말묶음의 값은 한 줄이라(`i18n` 의
            // `every_translation_keeps_the_places_english_marks`) 줄 나눔은 부르는 쪽이 짓는다.
            format!(
                "{}\n      {}",
                crate::i18n::fill(crate::i18n::say(ctx.lang(), "mv.no_status"), &[("ids", &args.args.join(" "))]),
                crate::i18n::fill(
                    crate::i18n::say(ctx.lang(), "mv.no_status_columns"),
                    &[("columns", &repo.config.statuses.join(", "))]
                ),
            ),
            super::code::BAD_STATUS,
        ));
    }
    let (ids, tail) = args.args.split_at(args.args.len() - 1);
    let to = Status::new(tail[0].clone());

    repo.config
        .require_known(to.as_str())
        .map_err(|e| Fail::coded(crate::view::no_such_column(ctx.lang(), &e), super::code::BAD_STATUS))?;
    let from = args.from.map(Status::new);
    // **`-m -` 는 stdin 을 읽는다**(moai-m1za) — `note -b -` 와 같은 까닭으로 락보다 먼저 읽는다: 락을 쥔 뒤에
    // 읽으면 파이프가 닫힐 때까지 남의 쓰기가 전부 멈춘다. **stdin 을 기다리기 전에 갈리는 것은 위의 셋뿐이다** —
    // 저장소를 찾는 일, 인자 수, 갈 칸의 오타. 줄을 봐야 갈리는 것 — `--from` 의 오타, 묶음에 건 `--from`, 없는
    // id — 은 락 안이라 stdin 을 다 읽은 뒤에 갈리고, 빈 stdin 이면 그보다 이 거절(`bad_input`)이 먼저 선다(리뷰).
    // `note -b -` 가 없는 id 보다 빈 글을 먼저 대는 것과 같은 차례다.
    // argv 에 적힌 그대로를 곁에 둔다 — 파일 이름이면 쓰기가 선 뒤에 알린다(아래).
    let typed = args.msg.clone();
    let msg = super::add::read_msg(args.msg, ctx.lang())?;
    // **argv 로 비워 준 말도 안 적는다**(moai-ltsv.uqw, 2026-10-08 사용자 결정) — `defer` 와 한 자다.
    // `-m ''`·`-m "$(cat 없는파일)"` 이 `"note":""` 를 적고 0 으로 끝났고, 이미 그 칸인 줄에는 부를
    // 때마다 빈 노트가 쌓였다. **아무것도 안 옮긴다** — 빈 말만 걷고 옮기면 닫는 줄을 적으려던 사람이
    // 그것이 빠진 것을 모른다. 훅 규칙 3 도 빈 `-m` 을 안 적은 것으로 읽어 왔으니 둘이 한 말이다.
    if msg.as_deref().is_some_and(|m| m.trim().is_empty()) {
        return Err(Fail::coded(crate::i18n::say(ctx.lang(), "refuse.mv_empty_msg"), super::code::BAD_INPUT));
    }

    // **누구인지는 락 밖에서 묻는다.** `model::actor` 는 `git` 을 두 번 띄운다 — 그것을
    // 락 안에 두면 같은 `.moai` 를 쓰는 옆 세션들이 그 subprocess 만큼 더 기다린다.
    // **말하는 차례는 그대로다**: 결과를 여기서 펴지 않고 아래 칸 검사 뒤에 편다.
    let who = model::actor(ctx.user.as_deref(), &repo.root).map_err(|e| Fail::no_actor(&e, ctx.lang()));
    // **말은 락 밖에서 한 번 푼다**(리뷰 moai-t6z9.bd6 11번, `edit` 이 이미 그 꼴이다).
    // 닫힘 안에서 `ctx.lang()` 을 처음 부르면 그 첫 부름이 사용자 설정을 여는데, 그 자리는
    // `.moai/lock` 을 쥔 채다 — `with_write` 가 `lang` 을 **묻는 길**로 받는 까닭이 그것이라
    // 닫힘 쪽만 그대로 두면 그 약속이 반쪽이 된다. 값은 `OnceLock` 하나라 뒤의 부름은 공짜다.
    let lang = ctx.lang();
    // Reopening an archived row restores only the selected row. The archive
    // command keeps the rest of its former bundle in place by design.
    let wanted: std::collections::BTreeSet<String> = ids.iter().cloned().collect();
    let picked = std::cell::RefCell::new(Vec::new());
    let outcome: R<Moved> = repo.with_write_after(
        || lang,
        |issues, unread, cfg, _| {
            // **시각은 락을 쥔 뒤에 뜬다**(리뷰 moai-u5bk.3wq). 밖에서 뜨면 먼저 뜨고 늦게 락을 잡은
            // 쪽이 뒤에 써서, 칸 시각이 거꾸로 가고 안 덮이는 시작이 끝보다 늦게 선다 — 집기가 닫기를
            // 앞질러 `done_at − started_at` 이 음수가 된다. 락 안에서 뜨면 쓰는 차례가 곧 시각의 차례다.
            let at = model::now();
            // **닫는 쓰기도 아카이브를 읽는다**(moai-bth3 리뷰) — 닫으면 풀린 줄과 다음 할 일을 대는데(`freed`), 풀린
            // 줄이 되살린 멤버면 그 에픽이, 도는 마일스톤이면 옮겨 둔 멤버가 아카이브에 산다. 옮기는 줄의 조상만 보던
            // 판은 `--json` 의 풀린 줄에서 `derived_epic` 을 빼고, `ready` 가 밖으로 미룬 일을 다음 일로 댔다.
            let archived = if to.is_done() || crate::archive::needs_context(issues, &wanted) {
                crate::archive::read(&repo.root)?
            } else {
                Default::default()
            };
            // 못 읽어도 산 줄의 id 다 — 그 id 의 아카이브 사본은 되살리지도, 문맥으로 겹치지도 않는다.
            let opaque: std::collections::BTreeSet<&str> = unread.iter().filter_map(|e| e.id.as_deref()).collect();
            let archived_rows = crate::archive::restoring(issues, &archived.issues, &wanted, &opaque, cfg);
            let restore_ids: std::collections::BTreeSet<String> = archived_rows.iter().map(|i| i.id.clone()).collect();
            issues.extend(archived_rows.clone());
            // **칸부터 다 보고 누구인지는 그다음이다.** 신원 없는 기계에서 칸 오타가 "누가
            // 하는지 모른다" 로 덮이면, 부르는 쪽은 둘을 글로만 가를 수 있다. 칸 검사가
            // 줄을 봐야 하므로(`check_from`) 락 안에서 잰다. **`bad_status` 를 내는 검사는
            // 하나도 빠짐없이 `who?` 위에 선다** — 하나라도 아래로 내려가면 그 오타만
            // `no_actor` 로 덮여, 같은 자의 잘못이 명령마다 다른 `code` 로 나간다.
            // 말은 **거절할 때만** 푼다 — `lang` 을 인자로 넘기면 락 안에서 사용자 설정을
            // 여는 일이 오타 없는 판마다 선다(리뷰). 위의 `require_known` 과 한 모양이다.
            super::check_from(from.as_ref().map(Status::as_str), issues, cfg)
                .map_err(|e| Fail::coded(crate::view::no_such_column(lang, &e), super::code::BAD_STATUS))?;
            // **묶음은 화면이 보여 준 칸으로 잰다**(사람이 정했다, moai-o5ss.l07). 에픽·
            // 마일스톤의 칸은 멤버에서 읽히고 줄에 적힌 칸은 어디서도 안 읽히므로, 적힌 칸과
            // 견주면 보드가 `in_progress` 를 그리는 에픽에 `--from in_progress` 가 "이미
            // todo 다" 로 떨어진다. 묶음인지를 가르는 `if` 는 `report` 것이고 여기서는 그
            // 답을 나른다(`standing_of`).
            //
            // **돌기 전에 한 번 뜬다.** `--from` 이 재는 것은 부르는 쪽이 본 칸이지 이
            // 명령이 만든 칸이 아니다 — 돌면서 그때그때 보면 같은 id 를 두 번 적은 한
            // 명령이 제가 방금 쓴 값과 겨뤄, 옮겨 놓고도 진다.
            let asked_all: Vec<&str> = ids.iter().map(String::as_str).collect();
            // **묶음에는 `--from` 을 못 쓴다**(사람이 정했다, moai-8xwi.rzg). 묶음의 칸은
            // 멤버에서 읽고 쓰기는 줄에 적힌 칸에 한다 — 두 축이 갈려 있어, 재는 것이 맞아도
            // 쓰는 것은 아무도 안 지킨다. 겨루는 둘이 같은 에픽에 같은 `--from` 을 걸면 둘 다
            // 이겼다고 믿는다. 먹는 척하는 가드보다 없는 가드가 정직하다.
            if from.is_some()
                && let Some(g) =
                    issues.iter().find(|i| asked_all.contains(&i.id.as_str()) && crate::report::is_group(i))
            {
                return Err(Fail::coded(
                    format!(
                        "{}\n      {}",
                        crate::i18n::fill(crate::i18n::say(lang, "mv.group_no_from"), &[("id", &g.id)]),
                        crate::i18n::say(lang, "mv.group_no_from_how"),
                    ),
                    super::code::BAD_STATUS,
                ));
            }
            let by = who?;
            // **내 것인지는 옮기는 사람으로 가린다**(moai-0zjo) — `--user` 가 그 사람이다. 가르는 자는
            // `ready` 와 훅이 쓰는 [`crate::query::Me`] 하나다.
            let me = crate::query::Me::of(&by);
            // 알리는 것은 **시작 칸으로 옮길 때뿐이다** — 집는 자리가 묻는 자리다. 닫거나 되돌리는 것은
            // 남의 일을 떠안는 것이 아니다.
            let picks_up = cfg.is_started(to.as_str());
            let mut m = Moved::default();
            let mut entries = Vec::new();
            // **닫을 때만 전의 모습을 뜬다.** 풀리는 것은 끝낼 때뿐이다 — 다른 칸으로의 이동은
            // 막음을 풀지 않고, 락을 쥔 채 목록을 한 벌 더 복사하는 값은 그때만 치른다.
            // 거절이 다 끝난 자리에서 뜬다 — 위에서 물러날 판에 한 벌 베끼지 않는다.
            let before = to.is_done().then(|| issues.clone());
            let seen: super::Standing =
                if from.is_some() { super::standing_of(issues, cfg, &asked_all) } else { Default::default() };
            for id in ids {
                // #a-partial: 하나가 없다고 나머지를 안 옮기지 않는다.
                let Some(i) = issues.iter_mut().find(|i| &i.id == id) else {
                    m.missing.push(id.clone());
                    continue;
                };
                // **본 칸이 그대로일 때만 옮긴다.** 락 안에서 다시 읽은 줄로 재므로,
                // `ready` 와 이 자리 사이에 옆 에이전트가 집고 닫기까지 했어도 여기서
                // 갈린다. 이미 갈 칸에 있는 것보다 **먼저** 본다 — 남이 옮겨 둔 것을
                // "이미 그 칸" 으로 읽으면 진 쪽이 이겼다고 믿는다.
                if let Some(f) = &from {
                    let stands = seen.get(&i.id).map(String::as_str).unwrap_or(i.status.as_str());
                    if stands != f.as_str() {
                        m.stale.push((i.id.clone(), stands.to_string()));
                        continue;
                    }
                }
                if i.status == to {
                    // 옮길 것이 없어도 **적어 온 말은 버리지 않는다.** 되풀이해
                    // 부르는 것(재시도·다른 에이전트가 먼저 옮긴 뒤)이 흔하고,
                    // 그때 이유가 조용히 사라지면 저널을 믿을 수 없게 된다.
                    //
                    // **`--from` 에 진 줄은 이 자리에 못 온다** — 그쪽은 위에서 갈렸고
                    // 말도 함께 버린다(사람이 정했다). 여기 오는 것은 *제가* 이미
                    // 옮겨 둔 줄이고, 저기서 걸리는 것은 *남이* 옮긴 줄이다. 손대지
                    // 않기로 한 줄의 이력에 메모만 남기면 그 줄에 무슨 일이 있었는지가
                    // 거꾸로 읽힌다.
                    if let Some(msg) = &msg {
                        entries.push(JournalEntry::note(&i.id, msg, &at, &by));
                    }
                    // **이미 그 칸인 줄도 넘겨받는다**(moai-0zjo) — 남이 집은 채 멈춘 줄을 되찾는 것이
                    // `--take` 의 흔한 자리다. 옮기지 않았으니 알리지는 않는다(`theirs` 는 옮긴 줄이다).
                    if args.take
                        && let Some(owner) = crate::report::owner(&me, i)
                    {
                        let (whose, note) = take(i, &by, &at, owner, cfg.naming);
                        entries.push(note);
                        i.normalize();
                        m.taken.push(whose);
                    }
                    // **남의 줄은 제 집기로 안 적는다**(리뷰 moai-w25x.54r) — 훅은 `--take` 없는 그 집기를 규칙 5 로 막아 안
                    // 적는다. 훅이 못 읽는 꼴(`$M mv X …`)로 쳤다고 적으면, 그 줄을 쥔 세션은 제 일을 잃고 이 세션은 그 줄의
                    // 워크트리에 쓰는 길까지 얻는다. 넘겨받았으면 이제 제 것이다.
                    if crate::report::picks_up(i, cfg, &me) {
                        m.picked.push(i.id.clone());
                    }
                    m.already.push(i.id.clone());
                    continue;
                }
                // **`from`(`--from` 의 칸)과 이름이 갈려야 한다.** 둘 다 "떠나는 칸" 이라
                // 같은 이름을 쓰면 위의 검사와 이 줄이 한 값처럼 읽힌다 — 하나는 부르는
                // 쪽이 본 칸이고, 이것은 방금 락 안에서 읽은 칸이다.
                //
                // 칸과 그 시각들 — **시작·끝 시각**(moai-38mh)까지 — 은 `Issue::move_to` 가 한 번에
                // 옮긴다. 저널을 접어 세면 저널만 못 적힌 쓰기에서 조용히 틀리므로 이 쓰기에 싣고,
                // `backlog promote` 도 같은 길이라 어느 동사로 닫든 같은 줄이 선다.
                let was = i.move_to(to.clone(), &at, cfg);
                entries.push(JournalEntry::status(&i.id, &was, &to, msg.clone(), &at, &by));
                // **남의 줄은 묻고 집는다**(moai-0zjo). 여기서는 막지 않는다 — 막는 자리는 훅 규칙 5
                // 하나고, 터미널의 사람은 훅을 안 지난다. `--take` 면 같은 쓰기에서 넘겨받는다.
                match (crate::report::owner(&me, i), args.take) {
                    (Some(owner), true) => {
                        let (whose, note) = take(i, &by, &at, owner, cfg.naming);
                        entries.push(note);
                        m.taken.push(whose);
                    }
                    (Some(owner), false) if picks_up => m.theirs.push(Whose::of(i, owner, cfg.naming)),
                    _ => {}
                }
                if crate::report::starts_unit(i, was.as_str(), cfg) {
                    m.started.push(i.id.clone());
                }
                // 옮긴 줄도 같은 자다 — `--take` 없이 옮긴 남의 줄(`theirs`)은 적지 않는다.
                if crate::report::picks_up(i, cfg, &me) {
                    m.picked.push(i.id.clone());
                }
                // 저장 직전의 모습으로 맞춰 두고 뜬다 — 안 그러면 `--json` 이
                // 파일에 없는 값(기본 우선순위, 정렬 전 태그)을 말한다.
                i.normalize();
                m.done.push((i.clone(), was));
            }
            // **물려받은 미룸도 여기서 잰다.** 미룬 에픽의 멤버를 집으면 칸은
            // 옮겨져도 보드·`ready`·훅의 초점에서 빠진다 — 말하지 않으면 방금 집은
            // 일을 훅이 "집은 것 없음" 으로 막는 까닭이 아무 데도 없다.
            // 옮긴 것이 없으면 재지 않는다 — 락을 쥔 채 저장소 전체를 걷는 자리다.
            //
            // **아카이브를 겹친 문맥으로 잰다**(moai-b6w3) — 미룬 에픽이 멤버와 함께 아카이브로 갔으면, 되살린 멤버를
            // 계획 밖에 두는 미룸은 그 에픽 줄에 있다. 산 줄로만 재면 그 멤버가 왜 보드와 `ready` 에서 빠졌는지를
            // 아무 데서도 못 읽는다. 아카이브를 안 읽었으면 산 줄을 그대로 빌린다 — 옮길 때마다 스냅샷 전부를 베끼지
            // 않는다. 겹치는 자는 다른 쓰기와 하나다([`super::in_context`]).
            let context = super::in_context(issues, &archived.issues, unread);
            if !m.done.is_empty() {
                let roots = crate::report::deferred_sources(&context);
                m.shelved = m
                    .done
                    .iter()
                    .filter_map(|(i, _)| {
                        roots.get(i.id.as_str()).map(|r| (i.id.clone(), r.iter().map(|s| s.to_string()).collect()))
                    })
                    .collect();
            }
            // **묶음을 옮기려 했으면 서 있는 칸을 잰다.** 막지 않는다 — 쓰기는 한다.
            // 다만 그 칸은 멤버에서 읽히므로(moai-j3b3), 말하지 않으면 옮긴 사람은
            // 에픽이 닫힌 줄 알고 화면은 계속 `in_progress` 를 그린다. 못 찾은 id 는
            // 저절로 빠진다 — `read_of` 가 있는 묶음만 고른다.
            // **진 줄은 여기 안 든다.** 안 옮긴 묶음에까지 "서 있는 칸은 …" 안내를 붙이면
            // 한 숨에 두 칸을 말한다 — stderr 는 "이미 todo 다", stdout 은 "서 있는 칸은
            // in_progress". 그리고 그 안내의 뒷말("계획에서 빼려면 `moai defer`")은
            // 일어나지도 않은 이동을 두고 다음 수를 댄다.
            // **덜어 세지 않고 실제로 손댄 줄에서 센다.** 뺄셈으로 적으면 "옮기지 않은"
            // 통이 하나 더 생기는 날 그것이 저절로 다시 끼어든다.
            let asked: Vec<&str> =
                m.done.iter().map(|(i, _)| i.id.as_str()).chain(m.already.iter().map(String::as_str)).collect();
            m.read = super::read_of(&context, cfg, &asked, ctx.json);
            // 접는 길이 갈리는 자리 — `report` 가 정하고 여기서는 그 답을 나른다.
            m.finished = issues
                .iter()
                .filter(|g| m.read.column(g).is_some() && crate::report::has_finished_member(issues, g))
                .map(|g| g.id.clone())
                .collect();
            // 이 쓰기가 연 것 셋. 옮긴 것이 없으면 연 것도 없다. 판단은 `report` 가 한다.
            if let Some(before) = before.filter(|_| !m.done.is_empty()) {
                let closed: Vec<&str> = m.done.iter().map(|(i, _)| i.id.as_str()).collect();
                // **다음은 내 줄만 댄다**(moai-0zjo 리뷰) — `ready` 와 같은 자다. 옮기는 사람이 `me` 다. 전과 후를
                // **같은 문맥**으로 잰다(moai-bth3 리뷰) — `ready` 가 아카이브를 겹쳐 읽으므로, 여기만 산 줄로 재면 옮겨
                // 둔 멤버로 도는 마일스톤을 안 도는 것으로 읽어 `ready` 가 미룬 일을 다음 일로 댄다.
                let before = match archived.issues.is_empty() {
                    true => before,
                    false => crate::report::with_archive(&before, &archived.issues, &opaque),
                };
                // 따르는 기한도 같은 문맥으로 잰다(moai-mg2d) — `ready` 가 그렇게 고르므로 "이 에픽의 다음" 도 같은 사다리다.
                let opened = crate::report::freed(&before, &context, cfg, &closed, Some(&me));
                m.unblocked = opened.unblocked.into_iter().cloned().collect();
                m.closable = opened.closable.into_iter().cloned().collect();
                m.next = opened.next.into_iter().cloned().collect();
                // 연 줄의 소속도 **락 안에서** 챙긴다 — 밖에서 다시 세면 그 사이 남이 쓴
                // 줄이 섞인다(`read_of` 와 같은 까닭).
                let freed: Vec<&str> =
                    m.unblocked.iter().chain(&m.closable).chain(&m.next).map(|i| i.id.as_str()).collect();
                m.freed = super::read_of(&context, cfg, &freed, ctx.json);
            }
            let taken: std::collections::BTreeSet<String> = m.taken.iter().map(|w| w.id.clone()).collect();
            m.restored = crate::archive::finish_restoring(
                issues,
                &restore_ids,
                &m.done.iter().map(|(i, _)| i.clone()).collect::<Vec<_>>(),
                &taken,
            );
            // 못 찾은 id 가 있으면 그 줄이 들었을 수 있는 못 읽은 아카이브 자리를 챙긴다 — 파일째 못 읽은 것, 그 id 를 대는
            // 못 읽은 줄. 아카이브는 못 찾은 id 가 있으면 늘 읽혀 있다(`needs_context`).
            if !m.missing.is_empty() {
                m.unread_archive = archived
                    .errors
                    .iter()
                    .filter(|e| e.line == 0 || e.id.as_ref().is_some_and(|id| m.missing.contains(id)))
                    .map(|e| match (&e.source, e.line) {
                        (Some(at), line @ 1..) => format!("{}:{line}: {}", at.display(), e.message),
                        _ => e.message.clone(),
                    })
                    .collect();
            }
            Ok((entries, m))
        },
        |m| {
            // 셈과 검증을 지난 집기만 락 밖으로 가져간다. 메모만 실패해도 그 집기는 안 잃는다.
            picked.borrow_mut().extend(m.picked.iter().cloned());
            crate::archive::remove_ids(&repo.root, &m.restored)
        },
    );
    // **시작 칸으로 옮겼으면 이 세션의 집기로 적는다**(moai-w25x.831) — 훅은 명령줄의 글자로만 집기를 읽어
    // `$M mv …` 처럼 껍데기가 풀 낱말로 친 집기를 놓쳤다. 이미 그 칸이던 줄도 적는다: 멈춘 일을 이어받는
    // 세션이 `mv <id> <그 칸> --from <그 칸>` 으로 제 것이라 적는 자리다. 진 줄(`stale`)은 안 옮겼으니 안 들고,
    // 남의 줄은 `--take` 로 넘겨받았을 때만 든다(`Moved::picked`).
    super::hook::record_own_picks(&repo, &picked.into_inner());
    let moved = outcome?;

    // **`-m` 이 파일 이름이면 한 줄로 알린다**(moai-yivo.xe9) — **그 글이 저널에 든 판에만**: 옮긴 줄의 칸 줄과
    // 이미 그 칸이던 줄의 노트다. 진 줄·없는 줄뿐인 부름에 "저널에 남는 것은 …" 을 대면 없던 쓰기를 말한다(리뷰
    // moai-yivo.b5h). 막지 않는다 — 경로 같은 글이 정말 글일 수 있다.
    if !(moved.done.is_empty() && moved.already.is_empty()) {
        super::add::say_if_text_names_a_file(typed.as_deref(), ctx, super::add::Given::Msg);
    }

    for id in &moved.missing {
        super::note_partial();
        super::tell(&format!("moai: {}", crate::i18n::fill(crate::i18n::say(lang, "refuse.not_found"), &[("id", id)])));
    }
    // **못 찾은 줄이 못 읽은 아카이브에 있을 수 있으면 그 자리를 댄다**(moai-bth3 리뷰) — 아카이브를 못 읽어도 쓰기는
    // 서므로, 말없이 "없다" 만 대면 사람은 그 일이 없는 줄 알고 새로 세운다.
    for said in &moved.unread_archive {
        super::tell(&format!(
            "moai: {}",
            crate::i18n::fill(
                crate::i18n::say(lang, "mv.missing_in_archive"),
                &[("said", &crate::text::one_line(said))]
            )
        ));
    }
    // **진 집기도 못 찾은 줄과 같은 자리다.** 종료 코드로 갈려야 jq 없는 껍데기가
    // 이긴 쪽과 진 쪽을 가른다 — 여기서 실패로 끝내지는 않는다(나머지 id 는 옮겼다).
    // 못 찾은 줄과 **같은 표면 하나**에만 적는다 — 한때 stdout 에도 같은 말을 얹어,
    // 터미널에서 한 줄이 두 번 떴다.
    for (id, now) in &moved.stale {
        super::note_partial();
        super::tell(&format!(
            "moai: {}",
            crate::i18n::fill(crate::i18n::say(lang, "mv.stale"), &[("id", id), ("now", now)])
        ));
    }
    // **남의 줄을 `--take` 없이 집었으면 한 줄로 알린다**(moai-0zjo, 2026-10-02 사용자 결정). 옮기기는
    // 했다 — 종료 코드는 그대로다. 막는 자리는 훅 규칙 5 하나다. 사람 쪽과 `--json` 쪽 모두 stderr 다:
    // 이 줄은 부르는 쪽이 아니라 그 곁의 사람이 읽는다.
    // `-C` 로 불렀으면 내미는 줄도 그 뿌리를 겨눈다 — 부른 사람의 셸은 여기가 아니다(`Ctx::chdir`). **`--user`
    // 로 옮겼으면 그 사람도 싣는다**(moai-0zjo 리뷰) — 빼고 친 줄은 이 기계의 git 사람으로 넘겨받거나 사람이 없는
    // 기계에서 진다. 규칙 5 의 거절문이 내미는 줄과 같은 자리다. `MOAI_ACTOR` 는 안 싣는다 — 내보낸 값인지 그
    // 한 줄에만 붙인 값인지 여기서는 못 가리고, 내보낸 값이면 모든 줄에 같은 군말이 붙는다.
    let mut head = match repo.root.to_str().filter(|_| ctx.chdir) {
        Some(root) => format!("moai -C {}", crate::text::shell_word(root)),
        None => "moai".to_string(),
    };
    if let Some(who) = &ctx.user {
        head.push_str(&format!(" --user {}", crate::text::quoted(who.trim())));
    }
    for w in &moved.theirs {
        super::tell(&format!("moai: {}", theirs_said(w, &head, to.as_str(), lang)));
    }
    // **`pstack` 규칙에서 unit 을 집으면 `Playbook:` 노트를 남기라고 한 줄 알린다**(moai-vmbd, 2026-12-01 사용자 결정).
    // argus3 에서 unit 을 집고 구현·측정을 맡기는 동안 노트가 0 개였다. **노트가 이미 있는지는 안 본다** — 저널은
    // 상태 계산에 읽히지 않는다. **기본 규칙에서는 이 자리가 비어 출력이 바이트째 그대로다**(1원칙) — 규칙은 옮긴 줄이
    // 있을 때만 읽는다. `--json` 에서는 사람의 줄이 사라지는 규약대로 내지 않고 키도 더하지 않는다.
    // **내미는 줄은 그대로 쳐서 돌아야 한다** — `theirs_said` 와 같은 `head`(`-C` 의 뿌리, `--user`)를 단다. pstack 일꾼은
    // 늘 `moai -C "<root>" mv …` 로 집으니, 빼면 그 줄이 다른 자리의 트래커나 다른 사람의 노트로 간다.
    if !ctx.json && !moved.started.is_empty() && super::split::rule(ctx, &repo) == crate::user_config::SplitRule::Pstack
    {
        let head = crate::text::one_line(&head);
        for id in &moved.started {
            super::tell(&crate::i18n::fill(
                crate::i18n::say(lang, "mv.playbook"),
                &[("head", &head), ("id", &crate::text::quoted(id))],
            ));
        }
    }

    if ctx.json {
        // **옮긴 것만 내면 나머지를 말할 자리가 없다.** 이미 그 칸이던 것과
        // 못 찾은 것은 사람 출력에는 있는데 기계 출력에만 없으면, 받는 쪽이
        // 두 표면 중 하나를 못 믿게 된다.
        #[derive(serde::Serialize)]
        struct Stands<'a> {
            id: &'a str,
            derived_status: &'a str,
        }
        #[derive(serde::Serialize)]
        struct Out<'a> {
            moved: Vec<super::Row<'a>>,
            already: &'a [String],
            missing: &'a [String],
            /// `--from` 에 걸려 안 옮긴 줄. 사람 쪽의 stderr 한 줄과 같은 것이다.
            stale: Vec<super::Stale<'a>>,
            /// 옮겼어도 계획 밖인 것과 도로 집을 줄. 사람 출력의 안내와 같은 것이다.
            shelved: Vec<super::Shelved<'a>>,
            /// 옮기려 한 묶음 가운데 **서 있는 칸이 적은 칸과 다른 것.** 사람 출력의
            /// 한 줄과 같은 것이다 — 이미 그 칸이던 묶음은 `already` 에 id 뿐이라,
            /// 여기 없으면 되풀이해 부른 쪽만 그 칸을 모른다.
            stands: Vec<Stands<'a>>,
            /// 이로써 집을 수 있게 된 일. **늘 싣는다** — 없으면 `[]`. 다른 목록 키와 같은
            /// 모양이라 받는 쪽이 키가 있는지 가르지 않는다.
            unblocked: Vec<super::Row<'a>>,
            /// 이제 닫을 수 있게 된 부모. `unblocked` 와 같은 약속으로 **늘 싣는다**.
            closable: Vec<super::Row<'a>>,
            /// 같은 에픽에서 다음에 집을 것. `unblocked` 와 같은 약속으로 **늘 싣는다**.
            next: Vec<super::Row<'a>>,
            /// `--take` 로 담당을 넘겨받은 줄과 그 전의 담당(moai-0zjo). **늘 싣는다**.
            taken: &'a [Whose],
            /// `--take` 없이 시작 칸으로 옮긴 내 것 아닌 줄 — stderr 의 한 줄과 같은 것이다. **늘 싣는다**.
            theirs: &'a [Whose],
        }
        return super::json_line(&Out {
            moved: moved.done.iter().map(|(i, _)| super::Row::from(i, &moved.read)).collect(),
            already: &moved.already,
            missing: &moved.missing,
            stale: super::stale(&moved.stale),
            shelved: super::shelved(&moved.shelved),
            stands: moved
                .read
                .columns()
                .filter(|(_, col)| *col != to.as_str())
                .map(|((_, id), col)| Stands { id, derived_status: col })
                .collect(),
            // **이 셋에 `derived_status` 는 안 선다 — 그래도 `Row::from` 으로 짓는다**(리뷰).
            // 셋 다 일 줄뿐이라(`report::closable_over`·`unblocked_pick` 이 `is_work` 로 거른다)
            // `Row::of` 가 묶음이 아닌 줄의 읽은 칸을 버리는 자리에서 값이 저절로 빈다. 줄을
            // 짓는 자를 따로 두면 `Row` 에 키가 하나 더 설 때 이 셋만 빠진다.
            unblocked: moved.unblocked.iter().map(|i| super::Row::from(i, &moved.freed)).collect(),
            closable: moved.closable.iter().map(|i| super::Row::from(i, &moved.freed)).collect(),
            next: moved.next.iter().map(|i| super::Row::from(i, &moved.freed)).collect(),
            taken: &moved.taken,
            theirs: &moved.theirs,
        });
    }

    let mut out: Vec<String> = moved
        .done
        .iter()
        // **`was` 다 — `from` 이 아니다.** 바깥에 `--from` 의 칸을 쥔 `from` 이 서 있어,
        // 같은 이름을 쓰면 여기서 그것을 가리고 둘이 한 값처럼 읽힌다. 하나는 부르는
        // 쪽이 본 칸이고, 이것은 락 안에서 실제로 떠나온 칸이다.
        .map(|(i, was)| {
            format!(
                "{}  {} → {}   {}",
                paint(style::ID, &i.id),
                paint(style::status_style(was.as_str()), was.as_str()),
                paint(style::status_style(to.as_str()), to.as_str()),
                paint(style::DIM, &i.title),
            )
        })
        .collect();
    for id in &moved.already {
        let said = crate::i18n::fill(crate::i18n::say(lang, "mv.already"), &[("to", to.as_str())]);
        out.push(format!("{}  {}", paint(style::ID, id), paint(style::DIM, &said)));
    }
    // **넘겨받은 줄은 누구의 것이었는지 댄다**(moai-0zjo) — 노트에 남긴 말과 같은 것이다.
    for w in &moved.taken {
        let said = match &w.shown {
            Some(was) => crate::i18n::fill(crate::i18n::say(lang, "mv.taken"), &[("was", &crate::text::one_line(was))]),
            None => crate::i18n::say(lang, "mv.taken_unowned").to_string(),
        };
        out.push(format!("{}  {}", paint(style::ID, &w.id), paint(style::DIM, &said)));
    }
    // 묶음의 칸이 적은 칸과 다르면 한 줄. 같으면 말하지 않는다 — 멤버가 다 끝난
    // 에픽을 `done` 에 두는 것은 틀린 일이 아니다. 접는 길은 `view` 가 고른다.
    for ((_, id), col) in moved.read.columns().filter(|(_, col)| *col != to.as_str()) {
        out.push(format!(
            "{}  {}",
            paint(style::ID, id),
            paint(style::DIM, &crate::view::group_moved(id, col, to.is_done(), moved.finished.contains(id), lang))
        ));
    }
    // **미뤄 둔 줄을 옮겼으면 말한다.** 칸은 옮겨졌는데 그 줄은 보드에도
    // `ready` 에도 안 나오므로, 말하지 않으면 집어 든 일이 통째로 안 보인다 —
    // 막지는 않는다. 도로 집는 말은 `defer --undo` 하나다.
    // **닫은 줄에는 안 붙인다.** 끝난 일은 보드에도 `ready` 에도 원래 안
    // 나오므로 미뤘다는 것이 더는 그 줄이 안 보이는 까닭이 아니고, `--undo`
    // 는 끝난 일을 계획에 도로 넣으라는 엉뚱한 말이 된다 — `status` 의
    // `미뤄 둔 것` 줄도 같은 자로 닫힌 것을 뺀다.
    // 제가 미룬 줄이면 그 줄이, 물려받았으면 미룬 곳이 도로 집을 줄이다 — 말은
    // `view::shelved_by` 하나다. 한때 제 줄 쪽 안내만 id 없는 `moai defer --undo`
    // 를 대, 그대로 치면 clap 이 인자가 없다며 거절했다.
    for (id, root) in &moved.shelved {
        let said = crate::view::shelved_by(root, lang);
        out.push(format!("{}  {}", paint(style::ID, id), paint(style::DIM, &said)));
    }
    // **이 쓰기가 연 것은 한 줄씩.** 없으면 말하지 않는다 — 출력이 전과 같다.
    out.extend(crate::view::freed_lines(&moved.unblocked, &moved.closable, &moved.next, lang));
    Ok(out)
}
