//! 에이전트에게 주는 글. **한 출처다** — `init` 이 AGENTS.md 에 쓰는 블록,
//! `skill install` 이 심는 SKILL.md 와 참고 문서, 훅이 내는 거절문, 그리고 쓰기가
//! 막을 때의 거절문(`model::check_text_size`)이 모두 여기서 조각을 가져간다.
//!
//! 마지막 하나는 훅이 아니다 — `add`·`edit`·`mv -m`·`note` 가 모두 지나는 쓰기 검사라,
//! 여기서 리뷰 얘기를 길게 붙이면 제목이 큰 것을 막을 때도 그 글이 함께 나온다.
//!
//! ## 왜 한 출처인가
//!
//! 같은 것을 두 벌로 두면 반드시 갈라지고, 갈라진 둘 중 어느 것이 참인지
//! 아무도 모른다. 실제로 AGENTS 블록에는 `tui`·`edit` 이 있고 스킬에는
//! 없었으며, 스킬에는 규칙 셋이 있고 AGENTS 블록에는 없었다.
//!
//! ## 왜 그대로 복사하지 않는가
//!
//! 모양이 다르다. AGENTS 블록은 언제나 읽히는 산문이라 길어도 되고, SKILL.md
//! 는 언제 부르는가가 frontmatter 에 있고 본문이 한 화면이어야 한다. 그래서
//! **조각을 한 군데 두고 표면마다 필요한 만큼 엮는다.** 조각 안의 문장은
//! 어느 표면에서 읽어도 뜻이 서야 한다 — "위에서 말했듯" 같은 말을 넣지 않는다.
//!
//! 순수 모듈이다. 파일을 쓰는 것은 `cmd/init.rs` 와 `cmd/skill.rs` 가 한다.

/// 규칙 다섯의 이름. **스킬이 적은 규칙과 훅이 낸 거절문이 같은 이름을 댄다** —
/// 다르면 막힌 쪽이 무엇을 어겼는지 두 번 읽어야 한다.
pub const RULES: [&str; 5] = [
    "New issues stay inside what you picked up",
    "Pick something up before you change the repository",
    "A review is an issue too",
    "Never kill the person's tmux server",
    "Ask before you pick up someone else's work",
];

/// 거절문의 머리. 스킬의 규칙 제목과 글자가 같다.
pub fn rule_head(n: usize) -> String {
    format!("Rule {n} — {}.", RULES[n - 1])
}

/// 리뷰 이슈를 세운 뒤의 세 걸음. **훅의 거절문과 스킬이 이것을 그대로 쓴다.**
///
/// **여기 적힌 명령은 그대로 쳐서 지나가야 한다.** `-m` 없는 `done` 을 일러
/// 줘 결과가 없다고 막은 적이 있다 — 규칙이 제가 일러 준 명령을 막는 자리는
/// 규칙이 아니라 덫이다.
// **줄 잇기(`\`)를 쓰지 않는다.** 그것은 개행과 함께 다음 줄의 앞 공백까지
// 먹어, 첫 명령만 왼쪽 끝에 붙는다.
pub const REVIEW_STEPS: &str = concat!(
    "  moai mv <id> in_progress      when the review starts\n",
    "  moai note <id> -b - < <review text>   the reviewer's own words (summarize past 64KB)\n",
    "  moai mv <id> done -m '<what you took in, what you handed on>'",
);

/// 리뷰 원문이 한 번에 적는 상한([`crate::model::MAX_TEXT_BYTES`])을 넘을 때의 길
/// (moai-b8aj, 2026-09-19 사용자 결정). **요약하되 요약이라고 밝힌다.** 원문 노트와 판단 노트를
/// 가르는 까닭이 리뷰어가 한 말과 이쪽이 정한 것을 가르는 데 있으니, 줄인 글은 줄였다고 적혀
/// 있어야 읽는 쪽이 둘을 안 섞는다. 건의 번호와 자리를 두는 것은 판단 노트가 "3번" 으로 가리키기
/// 때문이다. 규칙 3 의 글·참고 문서·`note` 의 거절문이 이 글을 쓴다.
///
/// **울타리와 들여쓰기를 지키라는 말이 함께 선다**(리뷰 moai-4u6b.5hl). 리뷰 원문은 일한 AI 줄의
/// 꼴을 그대로 옮겨 적고, [`crate::model::work_of`] 는 울타리와 들여쓰기로 그것을 예로 읽는다 —
/// 줄이면서 울타리를 풀면 아무도 안 한 일이 토큰째 통계에 선다. 저널은 덧붙이기만 하니 되돌릴
/// 길도 없다.
///
/// **첫 줄이 원문을 가리킨다**(2026-09-19 사용자 결정, 리뷰 moai-4u6b.5hl 13번). 크기만 적던 판은
/// 줄인 글만 남기고 원문으로 돌아갈 길을 안 남겼다 — 대화록 파일 이름은 끝났다는 알림의 `task-id`
/// 에만 실려 온다. 긴 집 경로는 기계마다 달라 안 싣고 `task-id` 만 싣는다.
///
/// **두 줄이다.** 싣는 쪽이 제 들여쓰기를 붙인다 — 한 줄로 두면 AGENTS 블록과 참고 문서에
/// 옆 줄의 두 배가 넘는 줄이 서고, 낱말 하나를 고쳐도 그 줄이 통째로 diff 에 뜬다.
pub const REVIEW_OVER_LIMIT: &str = concat!(
    "If the text runs past 64KB, summarize it — put `Summary: original <size>KB agent-<task-id>` on\n",
    "the first line, keep every finding's number and place, and shorten only the sentences. Leave fences and indentation alone",
);

/// 리뷰 이슈에 붙는 태그. 훅은 리뷰 줄을 이 글자로 가르고, 가르치는 글은 같은
/// 글자로 세우게 한다 — 둘이 다르면 시킨 대로 세운 리뷰를 규칙이 못 알아본다.
pub const REVIEW_TAG: &str = "review";

/// 리뷰 이슈를 세우는 줄. `anchor` 는 `--parent <id>` 나 `-e <에픽>` 이다 — 규칙
/// 셋의 글과 두 거절문이 이 한 줄에서 나온다.
pub fn make_review(anchor: &str) -> String {
    format!(
        "moai add 'review — <what you are looking at>' -t {REVIEW_TAG} {anchor} -b '<what you are looking for and why>'"
    )
}

/// 리뷰를 닫기 앞에서 묻는 한 줄(moai-4s5n.svp). 위키 스킬의 "Lessons" 와 같은 물음이다 — 리뷰가 낸 지적 가운데
/// 규칙 하나로 막을 수 있었던 것이 있는가. 아무것도 막지 않는다: 답이 "없다" 면 그대로 닫는다.
const LESSON_ASK: &str = "Could one rule have stopped any finding above? If so, write the lesson on the branch before it merges — `moai wiki search` it, then follow Lessons in `moai-wiki`";

/// 리뷰를 닫는 두 걸음 — `REVIEW_STEPS` 에서 시작 걸음을 빼고 **실제 id** 를 넣은
/// 것. 닫기 거절문과 세션을 닫을 때의 붙듦이 쓴다. 손으로 다시 적던 두 자리는
/// 이미 서로 다른 글을 내고 있었다.
///
/// **`moai` 는 겨눌 트래커를 단 머리로 받는다**(moai-j2vp) — 남의 트래커를 보는 판에서 규칙 1 은
/// `moai -C /other` 를 대는데 이 줄만 맨 `moai` 를 내던 판은, 옮겨 친 두 줄이 이 트래커를 겨눠
/// 거기 없는 리뷰를 닫으라고 했다. 이 자리의 트래커면 맨 `moai` 다.
pub fn close_steps(id: &str, moai: &str) -> String {
    // 머리는 줄마다 같다 — `map` 안에서 짓던 판은 줄 수만큼 다시 지었다. 줄의 **첫** `moai ` 만
    // 바꾼다: `REVIEW_STEPS` 의 줄은 들여쓰기 뒤 곧바로 그 낱말로 시작한다
    // (`the_skill_names_each_rule_as_the_hook_does` 가 그것을 못박는다).
    let head = format!("{moai} ");
    let mut steps: Vec<String> =
        REVIEW_STEPS.lines().skip(1).map(|l| l.replace("<id>", id).replacen("moai ", &head, 1)).collect();
    // 물음은 닫는 명령 바로 앞이다 — 리뷰 원문과 판단을 두 노트로 가르는 걸음은 그대로고, 닫는 줄이 늘 마지막이다
    // (`closing_offers_a_held_review_the_steps_rule_three_lets_through` 가 마지막 줄을 닫는 명령으로 친다).
    // 명령이 아니라 물음이라 `moai ` 머리를 갈지 않는다.
    let at = steps.len().saturating_sub(1);
    steps.insert(at, format!("  {LESSON_ASK}"));
    steps.join("\n")
}

/// 난이도 한 낱말 — **개발의 역할과 에픽 끝 리뷰의 `max` 를 함께 가르는 그 축**이다. 낱말·역할·잣대 셋.
/// 에픽 밖 이슈 하나는 그 낱말이 곧 리뷰 등급이고, 에픽은 멤버를 따로 안 보니 이 잣대로
/// 멤버를 재어 에픽 끝의 `max` 를 가른다(`EPIC_MAX`, moai-bx6t).
///
/// **둘째 칸은 모델이 아니라 역할이다**(2026-10-12 사용자 결정, moai-9tqo). 역할의 모델은 사람마다 달라
/// 사용자 설정의 `[models]` 에 두고(`moai models --json`, moai-9tqo.3la) 스킬 글에 굽지 않는다 — project 범위로
/// 심은 스킬은 커밋되어 남에게 간다. 옛 사다리(`haiku → sonnet → opus`)는 haiku 에 개발을 맡겼는데, 그 결정이
/// haiku 를 개발·문서에서 뺐다. 그래서 `low`·`medium` 은 같은 `develop` 이다.
///
/// 감독이 읽는 표와 일꾼이 받는 글이 같은 잣대를 두 벌 적으면 한쪽만 고쳐도 아무도
/// 안 붉어진다 — 실제로 두 벌이 서 있었고 이미 낱말이 갈라져 있었다. 두 표면 모두
/// 여기서 글을 받는다.
///
/// **잣대의 글은 이 저장소 CLAUDE.md 의 리뷰 표와 같다** — 같은 축이라고 적어 두고 high 에서
/// `동시성` 이 빠져 있었다. 한 파일 안의 동시성 고침이 medium 으로 읽혀 싼 모델과 싼 리뷰를
/// 받는다. `the_rubric_is_the_review_table` 이 둘을 견준다.
const DIFFICULTY: [(&str, &str, &str); 3] = [
    ("low", "develop", "text, comments, a one-line fix; behaviour unchanged"),
    ("medium", "develop", "a behaviour change inside one file, ringed by tests"),
    ("high", "complex", "several files, the write path, concurrency, the storage format, hooks; hard to undo"),
];

/// 역할 하나의 기본 모델(또는 등급·effort) — **기본값의 자리는 `user_config::MODELS_DEFAULT` 하나다**(moai-9tqo.3la).
/// 스킬 글이 기본값을 예로 들 때 여기서 읽는다. 손으로 적으면 설정의 기본값을 바꾸는 날 글이 옛 값을 가르친다.
fn model_default(key: &str) -> &'static str {
    crate::user_config::MODELS_DEFAULT
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("MODELS_DEFAULT 에 {key} 가 없다"))
}

/// 감독이 읽는 역할 표(moai-9tqo) — 역할·하는 일·effort 의 키. **모델 칸은 없다** — 모델은 사람의 설정에서
/// 읽고(`moai models --json`), 기본값은 [`models_defaults`] 한 줄에만 선다. 역할 이름은 설정의 키와 글자째
/// 같아야 한다 — `the_roles_are_the_models_table` 이 견준다.
const ROLES: [(&str, &str, &str); 7] = [
    ("plan", "planning — splitting a request into an epic and its issues", "`effort_plan`"),
    ("develop", "development — most work", "`effort`"),
    (
        "complex",
        "the write path, concurrency, the storage format, hooks, or a contract across several files",
        "`effort_complex`",
    ),
    ("review", "the epic-end review, once per epic", "`review_grade` (the grade)"),
    ("docs", "a backlog that only touches the wiki or the CHANGELOG", "`effort`"),
    ("bulk", "sorting and summing up, a review text past 64KB, the same mechanical fix many times", "`effort`"),
    ("codex", "a Codex worker — never a subagent (\"Codex workers\")", "—"),
];

/// [`ROLES`] 의 표 — 머리까지 여기서 낸다([`difficulty_table`] 과 같은 까닭).
fn roles_table() -> String {
    let rows = ROLES.iter().map(|(role, what, effort)| format!("| `{role}` | {what} | {effort} |"));
    ["| Role | What it is for | Effort key |".to_string(), "|---|---|---|".to_string()]
        .into_iter()
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 사람의 표가 아무것도 안 적었을 때의 값 한 줄 — **스킬 글에서 모델 이름이 서는 자리는 이 줄과 "default" 를
/// 단 문장뿐이다**(값을 굽지 않는다, moai-9tqo). `the_supervisor_bakes_no_model` 이 그것을 잰다.
fn models_defaults() -> String {
    let pairs: Vec<String> =
        crate::user_config::MODELS_DEFAULT.iter().map(|(key, value)| format!("`{key}` `{value}`")).collect();
    format!("With nothing written and no repository table, the defaults are {}.", pairs.join(" · "))
}

/// 서브에이전트 일꾼이 모델이 모자라 집기 전에 멈출 때 내는 머리(moai-9tqo.rsl·p1p). 감독의 4 가 이 머리로 읽고
/// 일꾼의 "The assignment" 가 이 머리로 낸다 — 두 자리가 한 글이다.
const RAISE_HEAD: &str = "Model: raise to complex";

/// 서브에이전트 일꾼이 설계 결정에 막혀 멈출 때 내는 머리(moai-9tqo.rsl·p1p). 서브에이전트에는 `AskUserQuestion`
/// 이 없다(moai-9tqo.fxp 5) — 그래서 감독이 사람에게 묻고 답을 `SendMessage(to: <agentId>)` 로 보낸다. 이 저장소
/// CLAUDE.md "막혔을 때" 의 꼴(상황·선택지·권장)을 영어 머리로 옮긴 것이다 — 스킬은 모든 저장소에 심긴다.
const DECISION_HEAD: &str = "decision needed: <id>";

/// 에픽 끝 리뷰를 한 칸 올리는 멤버 — **`review_raise = "write-path"` 일 때만 올린다**(2026-11-03 사용자 결정,
/// moai-p9dh.lyc). 기본 `never` 에서는 `review_grade` 그대로다. 그 전에는 늘 `max` 로 올렸다. 일꾼 브리프 7 과 이 저장소 CLAUDE.md 의 리뷰 표가 같은
/// 글을 쓴다 — 손으로 두 벌 적은 첫 판은 둘 다 `high` 잣대의 `동시성` 을 빠뜨렸다(위
/// `DIFFICULTY` 가 한 번 겪은 그 샘이다). `the_rubric_is_the_review_table` 이 둘을 견준다.
const EPIC_MAX: &str = "any member touched the write path, concurrency, the storage format or hooks";

/// 에픽 둘에 걸친 묶음의 등급(moai-h89f, 2026-09-22 사용자 결정). 옆 워크트리가 파일을 쥐어
/// 서로 다른 에픽의 멤버가 한 가지에 실리는 판이 2026-09-20 에만 두 번 섰는데, 리뷰 표는
/// `에픽 끝` 과 `에픽 밖 이슈 하나` 둘만 재어 그 판을 아무도 안 잰다 — 그날은 감독과 일꾼이
/// 그때그때 골라 둘 다 `max` 였다. 맞았지만 규약이 시킨 것은 아니다.
///
/// **한 에픽처럼 잰다.** 그 위에 한 칸 더 올리는 것은 `review_raise = "write-path"` 일 때뿐이고 [`EPIC_MAX`] 와
/// 합쳐 한 번만 오른다(2026-11-03 사용자 결정, moai-p9dh.lyc). 그 전에는 늘 한 칸 더 올렸다(moai-h89f).
/// 이 저장소 CLAUDE.md 의 리뷰 표와 `the_rubric_is_the_review_table` 이 이 글을 견준다.
const BUNDLE: &str = "A worktree that carries members of two epics is measured as one epic";

/// 리뷰가 되풀이해 잡는 다섯 자리(moai-jza6). 2026-09-20~21 에 리뷰가 잡았지만 브리프에는
/// 없던 것들이고, 다섯 다 한 번이 아니라 여러 판에서 되풀이됐다 — 그때까지는 감독이 브리프마다
/// 손으로 실었고, 실으면 잡히고 안 실으면 리뷰가 그때그때 운으로 잡았다.
///
/// **어제의 버그 목록이 되지 않게 되풀이된 것만 싣는다**(backlog `moai-53wq` 가 며칠 묵힌 까닭이
/// 그것이다). 한 번 잡힌 것을 여기 박으면 브리프가 그날의 고침 목록으로 자란다.
///
/// **관점을 대신하지 않는다.** 이 에픽이 실제로 한 일이 관점의 본체고, 이 다섯은 그 위에
/// 얹는다 — 이것만 적은 `-b` 는 어느 에픽에나 같은 글이라 다음 사람이 읽을 것이 없다.
///
/// **`-b` 에만 적으면 리뷰에 안 닿는다.** 이슈의 관점은 다음 사람이 읽는 글이고 리뷰 명령은
/// 이슈를 안 읽는다 — 그래서 마지막 문단이 다섯을 리뷰 쪽으로 보내는 길을 댄다. 그 문단에
/// 리뷰 명령의 이름을 적지 않는 것은 `the_supervisor_picks_a_model_by_difficulty` 가 브리프의
/// `/code-review` 를 하나로 매기 때문이다.
const REVIEW_ANGLE: &str = r#"**Five places the review keeps finding.** They do not stand in for the angle — what this
epic actually did is the angle, and these go on top of it
1. A struct or function inserted above another takes over the doc block of the item below
   it, and that comment now sits on code it does not describe
2. Does a test actually go red on a revert — is what it measures in one place. A count
   held per row whose inside is a `OnceCell` is 0 or 1 whatever happens, so the timing it
   was meant to pin went back whole with nothing red
3. Is there only one place that sets it up — a value put in place once at start-up is put
   back to its default by every other path that builds the same thing again
4. Do the comments and the docs say what the code actually does
5. Does anything newly open on a path that never opened it — not "is a lock held while
   opening", which is half of it. A read path that never opened the config and now parses
   it stops on a config that is a FIFO, lock or no lock

**They have to reach the review itself, not only `-b`.** The angle on the issue is what the
next person reads; the review command does not read the issue. Hold these five against what
came back before you take the findings in"#;

/// 감독이 읽는 표 — 머리까지 여기서 낸다. 머리는 표면에, 칸의 차례는 여기에 두던 판은
/// 칸을 바꿔 끼워도 머리가 엉뚱한 칸을 이름 짓는 채로 아무도 안 붉어졌다.
///
/// **리뷰 칸은 없다.** 감독이 보내는 일은 늘 에픽으로 펼쳐지고 멤버는 따로 안 본다 —
/// 난이도마다 같은 이름의 리뷰 등급을 적어 두면 아무도 안 부르는 `low` 리뷰를 가르친다.
fn difficulty_table() -> String {
    let rows = DIFFICULTY.iter().map(|(level, role, how)| format!("| `{level}` | {how} | `{role}` |"));
    ["| Level | How it is measured | Role |".to_string(), "|---|---|---|".to_string()]
        .into_iter()
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n")
}

/// 일꾼이 받는 글의 잣대. 역할 칸은 뺀다 — 일꾼의 모델은 머리의 `Model:` 줄이 준다.
/// 들여쓰기는 부르는 쪽이 `indent` 로 한다.
fn difficulty_rubric() -> String {
    DIFFICULTY.iter().map(|(level, _, how)| format!("`{level}` — {how}")).collect::<Vec<_>>().join("\n")
}

/// 난이도 낱말들 — `` `low`·`medium`·`high` ``.
fn difficulty_levels() -> String {
    DIFFICULTY.iter().map(|(level, _, _)| format!("`{level}`")).collect::<Vec<_>>().join("·")
}

/// 제일 무거운 개발 역할. 읽어 보니 `high` 인 일은 이 역할의 모델로 간다.
fn top_role() -> &'static str {
    DIFFICULTY[DIFFICULTY.len() - 1].1
}

/// Epic-end review grade follows the person’s settings; escalation is opt-in.
fn epic_review_rule() -> String {
    let (model, grade, raise) = (model_default("review"), model_default("review_grade"), model_default("review_raise"));
    format!(
        "**The epic-end review runs on the `review` model at `review_grade`** — read both and `review_raise` from\n\
         `moai models --json` (defaults `{model}`, `{grade}`, `{raise}`).\n\
         With `review_raise = \"write-path\"`, raise one step if {EPIC_MAX}, or if the worktree carries members of two epics. Raise at most once, capped at `max`; `never` leaves the configured grade unchanged.\n\
         {BUNDLE}. If a worker's proposed grade differs, the supervisor corrects it from the settings and records why in the review issue angle."
    )
}

/// 메시지 머리의 `Model:` 줄 — 감독이 2-1 에서 골라 채운다. 새 일과 거둔 일(감독 0)이 **같은 줄**을 싣는다 — 손으로 두
/// 벌 적던 판은 거둔 쪽이 일꾼에게 없는 감독의 절(2-1)을 가리켰다.
///
/// 자리 이름은 `<difficulty>` 다. `<grade>` 는 7 에서 개발해 본 일꾼이 고르는 리뷰 등급의 자리라, 감독이 채우는
/// 목록에 같은 이름을 넣으면 읽기 전의 제안이 그 명령에 박힌다.
const MODEL_SLOT: &str = "Model: <model> (<difficulty> — <why>)";

/// 메시지 머리의 `Effort:` 줄(moai-9tqo.rsl) — 일꾼 역할의 effort(`moai models --json` 의 `effort`·`effort_complex`). `plan`
/// 의 `effort_plan` 은 이 줄이 아니라 2-2 의 `Agent` 부름에 바로 선다.
/// 서브에이전트는 띄울 때 그 값으로 서고, 세션은 그 창의 사람이 정한다. [`MODEL_SLOT`] 과 같은 까닭으로 한 자리다.
const EFFORT_SLOT: &str = "Effort: <effort>";

/// 메시지 머리의 `Worker:` 줄(moai-9tqo.rsl) — 이 일꾼이 서브에이전트인가 세션인가. 일꾼 글은 이 줄로 걸음을
/// 가른다(서브에이전트에는 `EnterWorktree`·`AskUserQuestion`·`/model` 이 없다, moai-9tqo.fxp). 자리 이름이
/// `<worker>` 가 아닌 것은 감독의 `SendMessage(to: <worker>, …)` 가 그 이름을 일꾼의 이름으로 이미 쓰기 때문이다.
const WORKER_SLOT: &str = "Worker: <worker kind>";

/// 메시지 머리의 `Subagents:` 줄(moai-nzmp.x2h) — 일꾼이 일의 조각을 맡길 제 서브에이전트의 모델, 역할마다.
/// 2026-10-14 saycode-extensions 회차의 감독이 "일꾼 세션 안에서도 서브에이전트를 쓰라" 를 메시지마다 손으로 덧붙였다 —
/// 손으로 적은 줄은 회차마다 낱말이 달라, 어느 조각을 어느 모델에 맡기는지가 일꾼마다 갈렸다.
///
/// **역할의 모델은 사람의 표에서 온다**(2026-10-12 사용자 결정) — 감독이 그 회차에 읽은 `moai models --json` 을 옮겨 싣고
/// 일꾼은 다시 안 읽는다. 사다리는 `bulk`·`develop`·`complex` 셋이다: `plan`·`docs`·`codex` 는 일꾼 안의 조각이 아니고,
/// `review` 는 7 의 몫이다.
const SUBAGENTS_SLOT: &str = "Subagents: <subagent ladder>";
const WRITING_SLOT: &str = "Writing: <writing>";

/// 그 줄을 일꾼이 어떻게 읽는가 — 일꾼 글([`worker`])의 "The assignment" 에 선다(moai-obxm). 메시지의 머리에는
/// 자리만 싣고 읽는 법은 그 아래 일꾼 글에 둔다.
///
/// **모델은 사람만 바꾼다.** 에이전트는 붙박이 명령을 못 부르고, 설정 파일의 모델은 새 세션에만 든다 — 그래서
/// 바꾸기는 창을 보는 사람에게 청한다(`/model`). 제 손으로 치라고 하면 일꾼은 올렸다고 믿고 9-1 에 안 돈
/// 모델을 적는다. 결정은 "맞추거나 올린다" 였다 — 제안과 다른 모델로 뜬 창은 먼저 맞춘다.
///
/// **올릴 때는 다시 잰 난이도의 짝으로 간다**(2026-09-18 사용자 결정). "한 단계 올린다" 만 주던 판은 `low` 로 받아
/// 읽어 보니 `high` 인 일이 가운데 모델에 멈춰, 쓰기 경로를 싼 모델이 했다 — 난이도 한 낱말이 모델을 정한다는 축과
/// 어긋난다.
///
/// **사다리는 Claude 의 것이다** — 감독 스킬이 Claude Code 에만 심기니(moai-obxm) 받는 창도 Claude Code 다.
///
/// **서브에이전트는 제 모델을 못 바꾼다**(moai-9tqo.rsl, fxp). 모델과 effort 는 `Agent` 가 띄울 때 박히고, `/model`
/// 을 칠 손도 물을 사람도 없다. 그래서 무거우면 **집기 전에** 멈춰 [`RAISE_HEAD`] 한 줄을 돌려준다 — 감독이 그
/// 메시지로 `complex` 역할의 모델로 새 일꾼을 세운다. **`Model:`·`Effort:` 줄은 고쳐 싣는다** — 그대로 실으면 새
/// 일꾼도 같은 `Model:` 보다 무겁다고 읽어 같은 머리를 돌려주고, 올리기가 끝없이 돈다. 집은 뒤에 드러난 것은 그
/// 일꾼이 그대로 하고 보고에 적는다: 집은 줄을 남기고 멈추면 그 줄이 주인 없이 선다.
///
/// **역할이고 모델 이름이 아니다**(2026-10-12 사용자 결정) — 역할의 모델은 사람의 설정에 있고 스킬은 그것을 굽지 않는다.
fn model_rule() -> String {
    let top = top_role();
    format!(
        r#"`Model:` is a suggestion picked by difficulty before anyone read the code; it is the model
of a role in the person's table (`moai models --json`), and `Effort:` goes with it.
**In a session** the model is changed by the person with `/model`, never by you — if this
window is not on that model, ask the person watching the window to match it, and if it reads harder than it
looked, raise it the same way to the model that pairs with the difficulty you just measured —
the model of that role, not one step at a time. Handed `low` but it is `high`, the role is `{top}`.
**In a subagent** the model and the effort were fixed when you were raised, and nobody can
change them. If it reads heavier than `Model:` says, stop before you pick anything up and hand
back one line, `{RAISE_HEAD} — <why>`; the supervisor raises a new worker on the `{top}` model
with the same message, its `Model:` and `Effort:` lines changed to that role's. What shows only
after you picked up, you carry on and name in the report.
Whether the epic-end review (7) is raised a step — only when `review_raise` allows it — is measured on this same rubric, member by member"#
    )
}

/// 메시지 머리의 옆 일 줄(moai-alsi). 새 일과 거둔 일(감독 0)이 **같은 줄**을 싣는다 — 4-3 이 "메시지의
/// `Work running alongside`" 를 가리키니, 거둔 일의 메시지에 없으면 이어받은 일꾼은 가리키는 줄이 없는 규칙을 받는다.
pub(crate) const BESIDE: &str = "Work running alongside: <other work> — do not touch those files (4-3)";

/// 루트 HEAD 를 대조하는 글(moai-gokz, 2026-09-18 사용자 결정). 일꾼 글([`worker`])의 걸음 앞에 한 번 선다 — 새 일과
/// 거둔 일이 같은 스킬을 읽으니 두 벌이 없다(moai-snyk). 그 전에는 감독 글이 새 일과 거둔 일의 머리에 따로 실어,
/// 한쪽에 없으면 그 일꾼의 트래커 커밋이 대조 없이 엉뚱한 HEAD 에 섰다.
///
/// **대조하는 가지는 루트의 가지다**(2026-10-08 사용자 결정, moai-nvju). 마일스톤 일의 `<base branch>` 는
/// `milestone/<id>` 라 루트가 설 수 없는 가지다 — 그 가지는 마일스톤 워크트리에 체크아웃돼 있다. 그래서 루트는
/// `<root branch>` 와 견주고, 마일스톤 일의 병합은 그 워크트리에서 같은 대조를 받는다.
const BRANCH_CHECK: &str = r#"Before you commit or merge in the root, **only check** that the root still stands on
`<root branch>` — run `git symbolic-ref -q HEAD` **in the root**. If it is not `refs/heads/<root branch>`
(detached, or someone switched the branch), do not run that commit or merge: tell the supervisor and
stop. A merge that lands on the wrong HEAD leaves no reference at all once `branch -d` runs.
Work inside a milestone merges in the milestone's worktree, not in the root, and that worktree
gets the same check before the merge ("The milestone branch").

**Ask it where you already are.** You stay in the root ("Stay in the root" — in a session,
as long as every `cd` into the worktree stood in parentheses), so the merge and the tracker
commits (8, 11) and this check are plain commands there.
Before a tracker commit in the root, look at `git status -- .moai/` first. The path keeps the
commit from sealing someone's open merge; the rows other sessions have not committed yet ride
along, and that is expected — they stand in the shared file already, and the next tracker
commit is where they go into history"#;

/// 트래커가 git 밖인지 묻는 한 줄(moai-nzmp.ush). `.moai` 를 `.gitignore` 나 `.git/info/exclude` 에 둔 저장소가 있다 —
/// 2026-10-14 saycode-extensions 회차의 감독이 일꾼마다 "트래커 커밋을 건너뛰라" 를 손으로 덧붙였다. 거기서 경로를 준
/// `git commit -- .moai/` 는 "pathspec did not match" 로 지고, 글이 시킨 걸음이 실패로 읽힌다.
///
/// **무시되는가가 아니라 추적되는가를 묻는다.** 제외 줄을 나중에 더한 저장소는 이미 추적되던 파일을 계속 추적하고, 그때
/// 커밋은 그대로 돈다 — `check-ignore` 는 그 판을 "건너뛰라" 로 잘못 읽는다. 루트는 `.moai` 가 선 자리라(감독 2) 모노레포
/// 하위 프로젝트에서도 상대 경로가 같다 — **`-C <root>` 로 그 자리에 맨다**(리뷰 moai-nzmp.nfj): 감독 2 의 뿌리 찾기는
/// 뿌리 밑 어디서든 위로 걸어 올라가니 감독이 하위 디렉터리에 설 수 있고, 거기서 맨 상대 경로는 추적되는 트래커를
/// "git 밖" 으로 읽어 모든 트래커 커밋을 건너뛴다. 감독과 일꾼이 **같은 줄**을 싣는다 — 한쪽만 건너뛰면 감독의 라운드 끝
/// 커밋이나 일꾼의 닫기 커밋 하나가 진다.
const TRACKER_IN_GIT: &str = "git -C \"<root>\" ls-files --error-unmatch -- .moai/issues.jsonl";

/// 셸에 채울 경로의 규칙은 감독과 되살리기가 같은 글로 싣는다(moai-1m21.cqb).
const PATH_QUOTES: &str = r##"`<root>` and `<cwd>` stand in double quotes on every shell line here, so a path with a
space stays one word. Double quotes still read `"`, `$`, a backtick and `\`: a path holding
any of them is not one these lines can carry — build none, and tell the person which path
it is. A Windows path (`C:\Users\…`) is the one exception for `\`: double quotes keep a
single `\` between two names as it is. Inside cmux's `--command '…'` the path sits inside
single quotes as well: write each `'` in it as `'\''` there."##;

/// 그 답을 일꾼이 어떻게 읽는가 — "Before the steps" 에 한 번 선다. **한 걸음의 커밋에 매지 않는다**(리뷰 moai-nzmp.nfj) —
/// 그때는 2 가 집기를 커밋해 `from "Carrying on stalled work"` 로 든 일꾼은 2 를 안 지나 묻지 않은 채 8·10 의 커밋에서
/// "pathspec did not match" 로 졌다. 집기 커밋을 걷은 뒤(moai-p8e9) 트래커 커밋은 11 의 하나와 8 이 부를 수 있는 하나다.
fn tracker_out_of_git() -> String {
    format!(
        r#"**Some repositories keep the tracker out of git** — `.moai` in `.gitignore` or
`.git/info/exclude`. Ask once, in the root, before your first tracker commit — the one in 11,
or one an earlier step makes (8 can call for it)

    {TRACKER_IN_GIT}      a non-zero code: the tracker is not in git
On a non-zero code every tracker commit in these steps — each "commit with a path, as in 11" —
does not exist: the `moai` writes still land in the root's file, and there is nothing to commit.
Skip them and nothing else; the merge and the branches still go through git. A zero code is the
usual case, and every step stands as written"#
    )
}

/// **루트에 서서 워크트리를 절대 경로로 다룬다**(moai-9js2, 2026-10-25 사용자 결정) — 세션 일꾼도 서브에이전트처럼.
/// `.worktrees/` 로 드는 `EnterWorktree` 는 부를 때마다 사람에게 "permission-root relocation" 승인을 묻는다(Claude Code
/// v2.1.206 부터) — allow 규칙도 "don't ask again" 도 안 끄고 `bypassPermissions` 만 건너뛴다. 자리는 세 벤더가 함께 쓰는
/// `.worktrees/`(moai-5s9l)라 되돌리지 않는다. 그래서 감독이 보낼 때부터 들지 말라고 시킨다.
///
/// **들지 않으니 격리 가드도 안 선다** — 가드는 워크트리에 든 세션의 것이다. 옛 글(`GIT_SHAPES`, moai-rgp9)은 그 가드가
/// 거절하는 git 꼴(복합 명령·heredoc·치환·`git -C <루트>`)을 일렀는데, 루트에 선 세션에는 그 거절이 없어 걷었다.
/// 가드의 몫 — 루트 소스에 잘못 쓰는 것 — 은 훅의 규칙 2 가 진다(moai-9js2.3xn, `hook::homed`).
///
/// **루트로 돌아오는 것은 서브에이전트뿐이다**(리뷰 moai-9js2.s4s). 서브에이전트의 Bash 는 부름마다 루트에서 다시
/// 서지만, 세션의 셸은 `cd` 가 옮긴 자리에 다음 부름까지 남는다(Claude Code 의 기본값이고, 훅의 `cwd` 도 따라간다).
/// "부름마다 루트로 돌아간다" 를 둘에게 함께 이르던 판은 세션이 8 의 대조·병합, 9 의 워크트리 지우기, 11 의 트래커
/// 커밋을 워크트리 안에서 치게 두었고 — 병합은 "Already up to date" 로 지나가 10 이 안 든 멤버를 닫는다 — 그 셸에서는
/// 절대 경로로 루트를 고쳐도 규칙 2 가 안 섰다. 그래서 세션은 `cd` 를 하위 셸에 가둔다. 하위 셸의 `cd` 는 훅도 뒤로 안
/// 잇는다(`hook::aimed`). `cd` 로 옮긴 창에 `ExitWorktree` 는 아무것도 안 한다 — 그 도구는 `EnterWorktree` 가 연 판만 닫는다.
const STAY_IN_ROOT: &str = r#"## Stay in the root

**Never call `EnterWorktree` — in a session or in a subagent.** Every call into `.worktrees/`
asks the person watching to approve it, and no allow rule turns that off; a subagent has no
such tool at all. You stay in the root, so where a step goes into the worktree, aim at it
instead: `cd "<root>/.worktrees/<epic>" && …` or `git -C "<root>/.worktrees/<epic>" …`, and every
Read and Edit takes an absolute path under it. That holds for resolving a conflict too.

**Only a subagent's Bash starts in the root again on every call. A session's shell stays
wherever a `cd` left it**, so in a session put that `cd` in parentheses —
`(cd "<root>/.worktrees/<epic>" && …)` — and the shell itself never leaves the root. Where a
step says you are back in the root, you are there only if it never left: if a session's
shell did stay in the worktree, `cd "<root>"` before the step. The branch check, the merge,
removing the worktree and the tracker commit all run in the root — merged from inside the
worktree, the merge says "Already up to date" and lands nothing, and a shell standing in the
worktree you remove is left in a directory that is gone.

**Rule 2 of the hook watches the root for you** while the shell stands there. While everything
you hold has its worktree standing, a write to the root checkout — a relative `src/x.rs`, say
— is refused, and the refusal names the same file inside the worktree (each worktree, when
what you hold stands in several — write in the one your work is in). Write there instead;
never work around it.

A window that already stands inside a worktree comes out first, as "The assignment" says —
`ExitWorktree(keep)` if this session went in with `EnterWorktree`, `cd "<root>"` if a `cd`
took it there (`ExitWorktree` does nothing then)."#;

/// 밖의 backlog 를 도는 마일스톤 안으로 들이는 한 줄(moai-6qgz). 감독의 1 과 일꾼의 1 이 **같은 줄**을
/// 받는다 — 감독은 "들일 것인가" 를 정하고 일꾼이 실제로 단다. 한쪽만 고치면 감독이 들이기로 한
/// 일이 밖에 선 채로 돌거나, 일꾼이 무엇을 달지 모른다. `promote` 에는 이 플래그가 없다.
const MILESTONE_ATTACH: &str = "moai edit <epic> --milestone <milestone>";

/// 그 마일스톤 id 를 **어디서 베끼는가**(리뷰 moai-9tlp.67r 3번·11번). 혼자 펼치는 세션의 글과
/// 감독의 3 이 같은 자리를 대므로 한 자리에서 나오게 둔다 — 다음에 화면이 바뀌어도 고칠 곳이 하나다.
///
/// **2026-09-25 에 가리키는 자리가 바뀌었다**(리뷰 moai-pdlp.4ox 2번). 도는 마일스톤을 제 손으로
/// 달지 않기로 한 뒤에는 `moai ready` 가 대는 **도는** 릴리스가 베낄 값이 아니다 — 베낄 것은 그
/// 생각이 이미 선 릴리스이고, 그것을 내주는 자는 `moai show --milestone` 하나다(그 절이 같은 말을
/// 한다). 옛 자리를 그대로 두면 글이 시키는 대로 베낀 값이 곧 규칙이 막는 값이 된다.
const MILESTONE_FROM: &str = "the release `moai show --milestone` stands that backlog under";

/// 모노레포 하위로 드는 한 줄(moai-ay3b). 새 일의 3 과 거둔 일의 워크트리 걸음이 같은 줄을 쓴다 —
/// 거둔 일은 3 을 안 받아(4-1 부터), 여기 없으면 이어받은 일꾼만 워크트리 꼭대기에 선다.
///
/// **자리를 감독이 채운다**(리뷰 moai-rgp9.sdj 1번). 옛 줄은
/// `cd "$(git -C <root> rev-parse --show-prefix)"` 였는데, 그 한 줄이 격리 가드가 거절하는 두 꼴을
/// 동시에 들었다 — `$(…)` 로 만든 명령과 워크트리 밖을 겨눈 `git -C <root>` 다. 감독은
/// 2 의 스크립트에서 이미 그 상대 경로를 `subdir` 줄로 읽으므로, 값을 채워 보내면 일꾼은 `cd` 만
/// 한다. 꼭대기 프로젝트에는 그 줄이 안 서고 이 걸음도 없다.
///
/// **절대 경로로 겨눈다**(moai-9js2) — 일꾼은 워크트리에 들지 않고 루트에 서므로([`STAY_IN_ROOT`]), Bash 마다
/// 워크트리 안의 그 하위를 `cd` 로 겨눈 뒤 명령을 잇는다.
const SUBDIR: &str = "cd \"<root>/.worktrees/<epic>/<subdir>\" && …";

/// **`moai read` 는 여기에 안 든다**(사용자 결정 2026-09-18, `moai-ha5d`). 이 저장소의 에이전트는
/// 사람과 같은 git 신원·HOME 으로 돌아 사람의 `[read]` 표를 같이 쓴다 — 브리프가 `moai read --all`
/// 을 가르치면 에이전트가 방금 바꾼 줄에서 **사람의 `[NEW]` 가 내려간다.** 읽음은 사람마다 다른
/// 값이라는 것이 `cmd/read.rs` 의 전제인데, 신원이 하나면 그 전제가 선 채로 깨진다. 가르치려면
/// 에이전트용 신원(`MOAI_CONFIG` 를 가르는 길)이 먼저다.
/// `moai ctl read` 도 사람의 열린 창에서 같은 읽음 표를 바꾸므로, 아래의 `CTL` 은 사람이
/// 시켰을 때만 쓰라고 가르친다.
const CHEATSHEET: &str = r#"    moai status                            board · warnings · flow (start a session here)
    moai prime                             what you hold and what is next, nothing else
    moai ready                             what you can pick up right now
    moai show <id>                         body, children, history. Why it was decided is here
    moai show -g <keyword>                 find out whether it is written down already
    moai image add <file> --to <id>        attach a picture (shrunk) to an issue
    moai wiki search '<words>'             what the manual (and the lessons) say about it
    moai show -s todo -t bug               filters (comma = or, repeated flag = and, except -a: or)
    moai show --tree                       epic → issue → child
    moai ready --worktree                  overlay what the other worktrees picked up
    moai stats                             counts: columns, flow, lead and cycle time, AI work
    moai tui                               walk the explorer. SPC n parks a thought
                                           on a group row: l one step · Tab expand all · h fold
    moai ctl ls · moai ctl state          open windows and their state
    moai ctl sort|group|filter|find|wiki … · propose  change a view or ask first
    moai add '<title>' -p 1 -t bug -e <epic>   create
    moai mv <id> in_progress               pick up  →  review  →  done
    moai mv <id> in_progress --take        take over someone else's row (ask first)
    moai edit <id> --tag parser            change
    moai note <id> '<what you found>'      a memo for whoever comes next
    moai defer <id> -m '<why>'             take work out of the plan for now

Every command takes `--json`. `ready --json` gives `{"ready":[…],"others":[…],"held":[…]}` —
`ready` is yours to pick up, `others` is ready work that is someone else's or nobody's
(ask first), and `held` is what is deferred or blocked behind an empty group, and where
to pick it up again. A session a person opened reads that shape to choose its next row —
the moai binary never launches or drives a session itself. Only the supervisor skill, inside
tmux, cmux or herdr, may clear a worker's pane, paste into it, or open one once the person says yes.

**A key that cannot be absent is never absent.** `kind` and `priority` hold a default,
and the file leaves a default out, but `--json` fills it back in — `jq -r .priority`
on a row gives `2`, never `null`. Keys that genuinely can be absent (`epic`,
`milestone`, `deferred_at`) stay absent, and that absence is the answer.

**Which epic a row is in, you read from `derived_epic`.** `epic` is what the file
says, and a row whose id sits under an epic (`<epic>.<body>`) reads its epic from
that id and writes no `epic` of its own — so on those rows `epic` is absent and
`derived_epic` names the epic. On a row that carries it, absence means the row is in
no epic at all, and on a group row it never stands. One row reads the two keys against
each other: where the same id stands twice and the other line is a different `kind`,
this line is counted into no group anywhere — the tree draws it under `(lost)`, `-e`
picks it up for no epic, and `derived_epic` is absent even when `epic` is written.
`duplicate_id` on the board names that id. A row below an id that stands twice, where
the lines hand down different answers, is counted into no group either — which line
it hangs from cannot be told — and `twin_parent` names it. Two surfaces carry neither key —
`rm --json` hands the removed lines back exactly as the file held them, and `tui
--json` prints the explorer's own shorter row — and there you read the epic off the id.

**When several sessions share one repository, pick up with
`moai mv <id> in_progress --from todo`.** It moves only while the column you saw
still holds, so it never overwrites work someone else picked up first — the loser
gets one line on stderr (`stale` under `--json`) and a non-zero exit code, and
moves on. `defer` takes the same `--from`. Without it nothing is blocked, as before.
**Pass one id only** — several at once mix winners and losers into a single exit
code, so you pick a row up and then throw it away.

**A `moai` run inside a linked git worktree reads and writes the main checkout's
tracker.** Editing the worktree's `.moai` makes that file conflict on the merge,
and then the only way out is outside the tool — one line on stderr says where it
wrote. So that worktree's `.moai/issues.jsonl` stays as it was when the worktree
split off, and the current rows are in the main checkout's file."#;

const CTL: &str = r#"### The person's open explorer

`moai ctl` reaches only a person's already open `moai tui` or visible `moai web`
tab from another terminal. It opens no window and drives no agent session. To show
the person a view or a finding, run `moai ctl ls`, then `moai ctl state`. The verbs
are in `docs/ctl.md` and `moai ctl --help`.

The view belongs to the person. Sort, view, cell and pane choices persist in their
settings; unless asked to change one, `moai ctl propose '<why>' --then '<verb>'`
asks first. `[NEW]` is theirs too: use `moai ctl read` only on request, since an
agent sharing their identity clears their read marks. On `person_busy`, wait once
or propose; never retry in a loop. ctl refuses to close their window. Tests set
`MOAI_CTL_DIR` to an isolated directory so they cannot reach it.

Column moves and notes use `moai mv` and `moai note`, not ctl verbs. To suggest one
in the person's open window, use `moai ctl propose '<why>' --wait <seconds>` and no
`--then`, then run the tracker command on acceptance. For someone else's row,
acceptance is permission:
`moai mv <id> <column> --from <seen column> --take -m 'accepted proposal <proposal id> in the explorer'`."#;

/// 승인 게이트가 없다는 말 — **한 자리만 판다**(moai-0zjo, 2026-10-02 사용자 결정): 남의 줄이나 담당
/// 없는 줄을 집기 전에는 사람에게 묻는다. 그 밖은 여전히 묻지 않는다.
const NO_GATE: &str = "There is no approval gate — create anything, move anything. Do not ask a human, \
except before you pick up work that is someone else's or nobody's (hook rule 5).";

const FORKS: &str = r#"**1. `add` or `backlog`** — what decides is *whether you would pick it up now.*
If you would, `moai add`; if it is for later, `moai backlog add '<what came to mind>'`.
A backlog item stands on neither the board nor `ready`, so it does not blur the plan.
**Walking past it without writing it down is the worst of all.**

If it came out of an epic, ask one more question first — *can this epic deliver
what it promised without this?* If not, it is not for later: it is this work,
unfinished. Even when you cannot do it now (waiting on a person's decision, the
work beside you holds that file), create it as a member with `-e <epic>` and
leave it in the first column — a member still standing keeps the epic from
closing by itself. Send it out as a backlog item and the epic stands `done` without
having delivered what it promised. To `defer` such a member is to decide to give
that promise up.

**2. `defer` or `done`** — never move to `done` what you decided not to do.
`moai defer <id> -m '<why>'` changes neither the column nor the kind, and
`--undo` brings the same row back as it was. A backlog item is "not work yet"; a defer
is "work, but not now".

**3. Is it worth splitting into an epic** — in Claude Code, use `/moai-plan` for this step with the plan model.
For Codex and Antigravity, do it in this session. If the request does not end inside one
file, show the person **once**, before writing code, a plan split into one epic
plus three to seven issues, and ask. On a "yes", create it in one go with
`moai add --from -` (`--dry-run` shows it first).

```sh
moai add --from - <<'PLAN'
# Epic title
- [p1] first issue #enhancement
- [p2] second issue
PLAN
```

**A running milestone is the person's to fill.** When one is running, ask in the same
breath as the plan whether this bundle belongs in it, and attach it only on a yes —
`moai add --from - --milestone <id>`. It goes onto the epics the plan creates and the
members inherit it; without it the whole plan stands outside the release, and of it
`moai ready` then hands out only what is `p0`. Do not hang a running release on a plan
because the plan looks urgent: that is the release changing size while it runs.

**Ask when it is due, in that same breath.** A deadline is never required, but it is
always asked about — for a plan, an epic, an issue or a backlog item that comes out of
the person's own request. Write the answer as `@YYYY-MM-DD` at the end of the plan line
it belongs to (`# Epic title @2026-10-31`, `- [p1] first issue @2026-10-20`), or give
`--due <day>` to put it on every epic the plan creates that carries no `@` of its own.
When the person also names a day to begin, write the range — `@2026-10-25~2026-10-31`
(start to deadline), or `@2026-10-25~` for a start alone — and `--start <day>` goes on
epics the way `--due` does. A start is the person's too: never make one up.
A row made alone takes the same `--due` on `moai add` or `moai backlog add` (and
`--start` likewise) — an `@` in a single title stays text. `--due +3` is three days from today.
**No answer, no deadline** — leave it empty, never make one up. A review issue and a
backlog item you park mid-work are not asked about.
Nothing checks this: it is a question for you to ask, not a gate.

**`--body` says why these issues are one bundle.** It goes onto the first epic the
plan creates, which is where `moai show <epic>` reads it from. `--body <text>` takes
the text itself (a file path there becomes the body as written), `--body -` reads
stdin, and only `--from <file>` reads a file. `--body -` and `--from -` cannot both
read stdin, so either put the plan in a file and stream the body —
`moai add --from plan.md --body -` — or keep the plan on stdin and pass the body as
text — `moai add --from - --body '<text>'`."#;

/// 에이전트가 이슈에 적는 글의 모양(moai-j8aq). **권고다** — 어겨도 아무것도 막히지 않는다.
/// 훅이 이것을 검사하지 않는 것은 결정이다(사용자, moai-mthy): 글 스타일 검사는 린트이고,
/// 린트는 곧 게이트다.
const WRITING: &str = r#"**Pass the title and the body separately.** The title is an argument; the body is
markdown streamed in from stdin with `-b -` — a heredoc is easiest. Do not repeat
the title inside the body.

- **Keep the title short.** One line on what went wrong. The board, `ready` and the explorer list show the title alone
- **Do not write the body as a narrative.** Instead of laying out what happened in paragraphs, split it into a list —
  what went wrong, what you saw, where it gets fixed
- **Do not use emoji** — not in the title, not in the body. Their width differs per terminal, so the board and the tables come out crooked

The one thing that matters is that the next session reads this with
`moai show <id>`. These three are advice for that reason, not rules anything checks."#;

const DETAILED_BODY: &str = "goal · context (files and lines, the precedent) · what is decided · steps · acceptance (which tests) · out of scope · order and the files it shares · role";

const REVIEW_FOCUS: &str = "Review focus / 리뷰에서 볼 것";
/// 계획이 쓰는 에픽의 머리. 멤버의 머리는 [`DETAILED_BODY`] 그대로에 둘을 더한 것이다 — 따로 적으면 감독의 펼치기
/// 브리프가 한 글 안에서 두 머리 목록(`what is decided` 와 `decisions`, `order and the files it shares` 와
/// `order and shared files`)을 시킨다. `the_detailed_example_carries_every_heading` 이 막으려던 그 갈림이다.
const PLAN_EPIC_BODY: &str =
    "why this bundle · the person's decisions · promises · order and the files it shares · review focus";
const PLAN_MEMBER_EXTRA: &str = "where and how (files, functions, structures) · important contracts and pitfalls";

const MARKDOWN: &str = r#"### Markdown moai draws

Most bodies and notes need only lists. Use richer markdown when it carries more:

- Footnotes: `claim[^1]` and `[^1]: source` keep sources or asides out of a list.
  All surfaces number these; inline `^[aside]` is rendered only on the web and
  stays as written in the explorer and `moai show`.
- Math: `$x$`, `$$x^2$$`, or a fenced `math` block for formulas. Terminals show
  TeX source styled as code. Put shell variables and prices such as `$HOME` and
  `5$` in code spans so they are not mistaken for math.
- A fenced `` ```mermaid `` block, for example `graph TD; A-->B`, suits flows, states or
  exchanges a list cannot convey. The web draws it; terminals show code headed
  `▸ mermaid`. Keep labels short; math in labels remains TeX even on the web.
- A snippet on its own line, `<<< path#region{1-3 rust}`, shows current checkout
  text in a body or wiki page; paste fenced code instead to preserve a snapshot.
  Body paths start at the checkout root, wiki paths at the page folder; `@/` or
  a leading `/` starts at the checkout root. Without `#region` the whole file is
  shown; `{1-3}` does not select lines. Up to 32 directives per body and 256 KiB
  per text file are allowed; sensitive files, `.git` and `.moai` are refused.
  `moai show` leaves snippets as text; the explorer does so inside lists. Notes
  never expand snippets. GitHub leaves directives as written.
- CJK emphasis next to punctuation, such as `**"인용"**이다`, renders on the web;
  terminals leave its asterisks as written.
- Pictures suit screen states or visual bugs; keep logs, code and errors as text
  for search and terminals. `moai image add <file> --to <id>` stores the picture
  (PNG and JPEG reduced) under `.moai/images/` and appends it to the body; commit
  it with the tracker. For a
  wiki page, `moai image add <file> --wiki <slug>` prints a reference relative to
  that page; paste it there. Only supporting terminals draw pictures.

Web history renders notes as markdown; the explorer and `moai show` print notes
as written, and pictures in notes appear only in web history. Keep notes readable
as plain text and machine-readable lines such as `model:` and `Next:` unchanged at
line start."#;

/// 두 계획 브리프의 공통 글. **물음을 어디로 보내는가는 여기 두지 않는다** — 감독의 펼치기는 정하지 못한 설계
/// 물음을 멤버 본문에 열어 둔 채 일꾼에게 넘기고(그 보고에는 `gap:` 줄이 없다), `moai-plan` 의 초안은 `gap:` 줄로
/// 돌려준다. 공통 글에 "gap 으로 돌려 달라" 를 두면 감독의 펼치기가 아무도 안 읽는 줄을 낸다.
fn plan_core() -> String {
    format!(
        "Read the request, its evidence and enough code and tracker context to ground the split. Write short titles and concrete, actionable bodies with file and function locations, constraints, acceptance tests and review focus. For detailed writing use, for the epic: {PLAN_EPIC_BODY}; for a development member: {DETAILED_BODY}, adding {PLAN_MEMBER_EXTRA} after `what is decided`. Name the epic review section `{REVIEW_FOCUS}` (choose the English or Korean heading). For brief writing give what, where and tests. Classify each member using the difficulty rubric and explain why. Do not ask the person questions.\nKeep the person's decisions and exclusions, storage, concurrency, path security and output contracts, numbers and budgets, member order and review focus. Give entry-point files and functions as navigation hints; line numbers, proposed signatures and types are hints, not contracts. Describe acceptance tests by the failure conditions they must catch, not exhaustive test function names. Under `acceptance (which tests)`, write those failure conditions; test names are optional navigation hints. Make example commands executable with configured column names, the first column, spaces and shell quoting; when unknown use a placeholder such as `<first column>`. Put shared files and order in the epic once; a member's `order and the files it shares` names only its own place and files and points to the epic — do not repeat file lists or explanations in every member.\nBodies are markdown: use footnotes, math, Mermaid, snippets or pictures only where they carry more than a list; the `moai` skill's `references/commands.md` gives the syntax."
    )
}

fn plan_brief_draft() -> String {
    format!(
        r#"Draft a plan from the interview record at <interview path> and the repository at <root>. Writing: <writing>. Work only in <plan dir>, the absolute task directory supplied by the caller; do not write to the tracker or change repository files.
{core}
Write a plan file, an epic body file and one body file per member under <plan dir>. Preserve the mapping from each plan title to its body file. Return first `Model ran: anthropic/<your real model name>`, then `plan: <absolute file>`, `epic body: <absolute file>`, and for each member `<title> <low|medium|high> — <reason>; body: <absolute file>`. Return each unresolved decision as `gap: <what>`; do not ask the user.
{rubric}"#,
        core = plan_core(),
        rubric = difficulty_rubric()
    )
}

/// Advice only: the person's setting is read at runtime and never baked into generated files.
const DETAIL: &str = r#"**How much to write is the person's — `detailed` unless they say otherwise.**
`[writing] detail` in the user config wins over a repository recommendation. The board names
the setting; `moai writing --json` gives its `detail`. If the board was not injected, run that
command before writing. Pass the value in prompts to subagents.

- `detailed`: give issue and member bodies headings and lists for goal, context (files and
  lines and precedent), decisions, steps, acceptance tests, out of scope, order and the files
  it shares, and role. In a plan body explain the bundle, agreements and order. Notes say what
  was done, where, what remains and the next commands; decisions include options and reasons.
  Review closes name findings taken in and handed on by number and issue ID. Backlog bodies
  record the thought, where it arose and when to start.
- `brief`: use a few lines for what, where and next; notes and closing lines can be one line,
  and backlog entries can use the title alone.

Both keep short titles, lists, no emoji and required IDs, commits and test names. Keep the
machine-readable lines `model:`, `Lesson:`, `Report-checked:`, `Review-ready:`, `Regression-of:`,
`Summary:`, `Sent:`, `Next:`, `report:`, `Model ran:`, `Subagent ran:`, `Unfolded:`,
`Decided alone:` and `Plan stopped:` in their original format: detail goes only where that
format leaves room (the reason inside `model:`'s parentheses, the text after `Next:`) or on the
lines below it, never ahead of a value read off the line. Do not shorten a reviewer's own words.
This applies to tracker bodies, notes, review closes and reports; commits, wiki, CHANGELOG and
conversation follow their own conventions. Nothing checks this — it is how much to write, not a
rule anything enforces."#;

/// 글 스타일의 예시(moai-1xf2). **참고 문서에만 둔다** — AGENTS 블록과 SKILL.md 는 언제나
/// 읽히는 자리라 예시 한 벌이 모든 세션의 값이 된다. 규칙은 짧게 늘 보이고, 예시는 부를 때 온다.
///
/// **예시는 moai 의 동작을 주장하지 않는다.** 이 글은 모든 저장소에 심긴다 — 읽는 쪽의 코드를
/// 두고 쓴 예시라야 어디서 읽어도 뜻이 서고, 이 저장소의 파일 이름을 박으면 남의 저장소에서는
/// 아무것도 안 가리킨다. 첫 판은 `moai edit --tag` 가 빈 태그를 그대로 쓴다고 적었는데
/// (`src/cmd/edit.rs` 와 `query::split_tags` 는 처음부터 빈 낱말을 걸렀다) 없는 버그를
/// 예시로 내민 셈이었다. 자리는 `<파일>:<줄>` 처럼 자리 표시로 둔다.
const WRITING_EXAMPLE: &str = r#"The rule is under "What to write in an issue" above. This is one set that keeps it.
The title goes as an argument, the body through `-b -`.

```sh
moai add 'an empty tag slips past the filter' -t bug -e <epic> -b - <<'BODY'
- What: normalizing tags leaves an empty word in place
- What I saw: a list filtered by that tag filters nothing and returns everything
- Where: where tags are normalized (<file>:<line>). Dropping the empty word ends it
BODY
```

That is `brief`. A `detailed` body gives the next session enough to start:

```sh
moai add 'an empty tag slips past the filter' -t bug -e <epic> -b - <<'DETAILED'
## Goal
- Ignore empty tags when filtering.
## Context
- Normalization at <file>:<line> leaves an empty word; the existing filter is the precedent.
## What is decided
- Drop the empty word before filtering.
## Steps
- Update normalization at <file>:<line>.
## Acceptance
- Run the empty-tag filter test.
## Out of scope
- Changing tag display.
## Order and the files it shares
- Do this before the filter integration work; both touch <file>:<line>.
## Role
- Development, low difficulty.
DETAILED
```

Three common ways it goes wrong.

- **The title carries the whole story** — "yesterday while I was … it … so I think … needs checking".
  The board and `ready` cut that line off, and what went wrong is usually not in the part that survives
- **The body is written in paragraphs** — the next session has to dig "where it gets fixed" back out of them.
  Split the call, the evidence and the next step into lines and one `moai show` is enough
- **Emoji mark what is urgent** — urgency goes in the priority (`-p 1`). That is the one `ready` reads"#;

/// 담아 둔 생각을 펼치는 절. **펼치기 뒤의 두 걸음이 여기 함께 선다**(moai-fww7).
///
/// 마일스톤 걸음은 감독 길에만 있었다(moai-6qgz) — 감독 없이 혼자 펼치는 세션이 읽는 글에는
/// 없어, 도는 마일스톤 밖에 에픽이 그대로 섰다. 다는 줄은 [`MILESTONE_ATTACH`] 하나에서 나온다.
///
/// 본문 걸음은 어느 글에도 없었다. `promote` 는 본문을 안 데려가, 2026-09-22 에 한 번에 펼친
/// 에픽 셋이 모두 0자로 섰고 사람이 손으로 채웠다.
fn backlog() -> String {
    format!(
        r#"    moai backlog add '<what just came to mind>'       park it
    moai backlog add '<a longer thought>' -b -        the body comes from stdin
    moai backlog ls                                   see what has piled up
    moai show -g <keyword>                         find out whether it is written down already

When the time comes, unfold one into an epic and issues. Unfolding closes the thought.

```sh
moai backlog promote <id> --from - <<'PLAN'
# Epic title
- [p1] first issue #enhancement
PLAN
```

**A line in the plan becomes the issue title verbatim.** Copy over a backlog item title
that grew long while you parked it and that length spreads into the issues, so
write a short new title when you unfold — the original text stays on that backlog,
and the history line about being unfolded from it leads back there.

**The backlog's milestone and body go onto the new epic.** An explicit `--body`
replaces the epic body. When the plan has one member, that member also receives the
original backlog body, including when unfolding into a standing epic. When it has
several members, each receives `Unfolded-from: <backlog id>` so its source is easy
to find. The original remains on the closed backlog. The backlog item's own deadline
comes over onto the epic too, unless the plan's `#` line carries an `@` of its own — onto
the epic only, since a deadline bounds the members without being inherited.

**The milestone that comes over is the one `moai show --milestone` stands the backlog
under**, not whatever its own field says — a backlog item parked inside an epic comes over
in that epic's release even with an empty field of its own, and a field of its own
that loses to the epic it sits in never reaches the new epic. One reader answers
where a row belongs, on every surface.

**Unfolding into a standing epic (`-e <epic>`) carries no milestone or deadline.**
That epic is already the owner — its members inherit its milestone, and writing the backlog's
over theirs would stand one bundle in two places.

**If what came over is not the release that is running, leave it where it stands.**
Work is never pulled into a running release, so the epic stays outside it and what
you do is say so — the person attaches it, with this line, if it belongs in the
release:

    {MILESTONE_ATTACH}

`promote` carries the release the backlog stands in whatever state that release is in,
so a backlog item parked with no milestone, one parked under a release that has since
shipped, and one parked under a milestone since deferred all come over exactly as
they stood. **A dead one you do clear yourself** — nobody chose it here and it hides
the new epic: `moai edit <epic> --milestone none` on a release that has shipped or
been deferred. What standing outside costs meanwhile: every member under that epic
is work picked up from outside the running release, of which `moai ready` hands out
only what is `p0`; and under a deferred milestone the whole plan is out of the plan
the moment it is created — not in `ready`, not in `held`, and no warning says so.
**A dead release is said out loud**: unfolding into a deferred or closed milestone
prints one line on stderr naming it, and nothing is blocked.

The id in that line is {MILESTONE_FROM}. Only its shape is checked, so `moai-zzzz`
goes in with exit 0 — but one line on stderr says there is no such milestone,
and `moai status` counts the row as `dangling_milestone`.

**A milestone inherited from an epic is said out loud too.** When the one it carries is
not the backlog item's own field — it stood inside an epic, and that epic's release won —
`promote` prints one line on stderr naming the milestone and that epic, living or dead
(a dead one gets its own line as well), and `--dry-run` prints the same. Nothing is
blocked and the exit code stays 0; `moai edit <epic> --milestone none` takes the epic you unfolded out of that release."#
    )
}

/// 머지 드라이버는 **클론마다 한 번** 심는다(moai-x129). 심는 법이 `moai merge-driver --help`
/// 에만 있어, 그 명령을 아는 사람만 심을 수 있었다 — 안 심은 클론은 이슈 줄이 이웃이라는
/// 이유로 부딪치고, 그 충돌을 손으로 푼다.
///
/// **심는 자리의 경고도 함께 옮긴다.** 안 심는 것은 무르지만 잘못 심는 것은 무르지 않다 —
/// 적히는 경로가 사라지면 git 이 표식 없는 파일을 남기고, 그것을 `git add` 하는 순간 저쪽이
/// 통째로 사라진다. 치는 법만 옮기고 그 줄을 `--help` 에 두고 오면, 이 글을 읽고 치는 쪽은
/// 그 덫을 못 본 채 친다.
const MERGE_DRIVER: &str = r#"In `.moai/issues.jsonl` one line is one issue and the file is sorted by id, so two
branches that changed different issues collide for no reason other than their lines
being neighbours. Install the merge driver and git resolves that per issue, 3-way.

    moai merge-driver --install

**Run it once per clone.** git reads the driver command from config only, and
config is not committed. In a clone without it, `merge=moai` in `.gitattributes`
is simply ignored and git's default merge runs — merging is exactly as it was
before. `moai status` still says one line about it not being installed: a reminder
not to quietly miss the one thing each clone needs, and it blocks nothing.

**If the path it recorded disappears, merging falls back to git's default.** What
gets recorded is the absolute path of the binary that was running. When that path
is empty git treats it as a conflict but leaves this side's file as it was, and
without markers in it whoever runs `git add` throws the other side away whole —
which is why the install writes neither an answer nor markers and re-merges the
failed run with `git merge-file`. The markers stand, and the worst case is the
same as a clone with nothing installed. Keeping the path alive is still better:
the fallback loses the per-issue resolution. The place it records (`--local`) is
shared by the clone, so running it from a linked worktree's `target/` puts every
checkout in that state the moment the worktree is removed. Pass `--as` with a
path that will not disappear. What is merged and how is in
`moai merge-driver --help`."#;

const ARCHIVE_STORAGE: &str = r#"    moai archive --dry-run     preview eligible closed bundles
    moai archive               move them to .moai/archive/<year>.jsonl
    moai archive --drop <id>   remove the stale archive copies of a live row

Moving is explicit; ordinary writes never archive work. An epic and its members,
and a parent and its children, move together only once the whole bundle has
stood closed for `archive_days`. A row under a milestone moves only once that
milestone has stood closed for `archive_days` too. Milestones stay in the active snapshot.
`status`, `ready`, `prime` and hook boards count the active snapshot and read
archived rows only as context: parents, blockers and milestones. `show <id>`,
`show --archived`, search, statistics and the explorer can list archived rows.
Reopening an archived row with `moai mv <id> todo --from done` restores only that
selected row. Its former bundle stays archived. `moai defer <id> --undo` on an
archived row — a deferred epic whose member you reopened — brings that row back the
same way. Archived IDs stay reserved, and
`status` names an ID that stands both live and archived as `archive_duplicate_id`;
`moai archive --drop <id>` repairs it and keeps the live row.
Yearly archive files use the same `merge=moai` driver as the active snapshot."#;

const DEFERRING: &str = r#"    moai defer <id> -m '<next quarter>'    take it out of the plan for a while
    moai defer <id> --undo                 take it back
    moai show --deferred                   see only what is deferred

Neither the column nor the kind changes — the same row comes back as it was.
What is deferred drops out of `moai ready`, the board and the warnings, and
`moai status` shines one line on it. Defer an epic, a milestone or a parent and
the work under it drops out with it."#;

const GROUPS: &str = r#"    moai epic add '<storage layer>'                an epic
    moai milestone add 'v0.1' --start 2026-09-05 --due 2026-09-20
    moai add '<title>' -e <epic> --milestone <milestone>
    moai show <epic|milestone id>                  what stands under it
    moai show --milestone <id>                     everything attached to that milestone

**Any row can carry a deadline and a start.** `--due` and `--start` take a calendar day,
`YYYY-MM-DD`, or `+N` days from today (stored as the day it lands on), and
`moai edit <id> --due none` clears one (`--start none` the same). The start is the
planned day to begin; a start after the deadline is refused.
A milestone's deadline that has passed, and one falling due within `status_due_days`
(3 unless your config says otherwise), is one warning line on the board, and so is
an open issue or epic whose own deadline has passed (`overdue`); **nothing is blocked and
the exit code never changes.**

**A deadline cannot pass the one above it** — milestone, then epic, then parent. A
write that gives a row a later day than the earliest of those, or moves a row that
carries a deadline under one due earlier, is refused, and the refusal names the day to
give instead. Pulling the one above in is never refused: the rows it overtakes are
named in one line on stderr and stand as `due_beyond_parent` on the board until their
own deadlines come in. A start obeys the same ceiling: it cannot be later than the
earliest deadline above it, but it may be earlier than the parent's start. `moai show --sort due` puts the nearest first, and
`--filter due_on=<from>~<to>` picks rows by their own deadline (`starts_on=` by their
own start). A deferred ancestor, or one under a deferred group, sets no ceiling and lends
`moai due apply` no deadline until its deferral is undone — the rows past it then stand
as `due_beyond_parent`.

**Sort and group words.** Use `--sort release`, `urgent`, `recent`, `due`, or `people`;
`--group` accepts `structure`, `none`, `status`, `assignee`, `priority`, `tag`, `kind`,
`milestone`, or `epic`. A field order without a layer applies to all layers. To set layers
independently, quote `--sort 'milestone=created:desc;item=priority,due'`. Fields take
`:asc`, `:desc`, and `:nulls-first`; otherwise empty values come last.

| Request | Command |
| --- | --- |
| 판 차례로 | `moai ctl sort release` |
| 급한 것 먼저 | `moai ctl sort urgent` |
| 담당별로 묶어 | `moai ctl group assignee` |
| 마일스톤은 만든 순 | `moai ctl sort 'milestone=created:desc'` |

**A near deadline raises priority, by one verb.** `moai due apply` (`--dry-run` shows it
first) raises an open, not deferred issue or backlog item by the deadline it follows —
its own deadline and the earliest deadline of its open, not deferred milestone, epic
and parents. It uses the deadline that calls for the higher priority; ties use the earlier day. A group's column comes from its members, including archived members: a closed
group lends no priority deadline, and an empty group stays in the first column. Deadline limits
enforced on writes still count closed ancestors. If needed archive context cannot be read, this command
refuses without writing; repair the archive with `moai show --archived` and try again. One
day left or less (today and past included) is `p0` for the row’s own deadline, two or
less `p1`, seven or less `p2`; inherited deadlines raise only as far as `p1`. It leaves on the row a note `Due-priority: pX → pY (N days left, due D)` in the same
write, ending in `from <id>` when the deadline came from an ancestor. It only raises, never
lowers, so the value a person set is never fought over and the old one stays in that
note. A group row is never raised itself — its members are: the deadline a plan's
`--due` puts on an epic raises its members as it nears. Reading never writes, so nothing
raises by itself — when `moai status` says rows lag their deadline, run
`moai due apply`. The thresholds are `due_p0_days`,
`due_p1_days` and `due_p2_days` in `.moai/config.toml` (1, 2 and 7), and
`due_priority = "off"` stops future raises. A row raised to `p0` outside a running
milestone takes the hotfix slot in `moai ready` — that is the point of raising it.

**`moai show <milestone>` also says how long it took.** That is read from the
closed members' start and finish right then — no field holds it. It comes with
the number it could measure ("2 of 3 closed"), because a member with no
`started_at` is *unknown*, not zero, and it is wall clock, not effort: sessions
running beside each other overlap, and waiting on a person counts too.

**Belonging is inherited.** A child inherits its parent's epic, an issue inherits
its epic's milestone. A child created with `--parent <epic>` belongs to that epic.
Do not write it again on every issue — move the epic and the members come along.

**A plan gives its members the epic's own id.** `moai add --from` and `moai backlog
promote` mint `<epic>.<body>` for every issue in the plan, the way `--parent
<epic>` always did for a review — one subject, one id. The member carries no
`epic` field of its own, so `jq -r .epic` on it is `null` while `jq -r
.derived_epic` names the epic; `moai show <epic>` lists it under `members` and
`moai show -e <epic>` picks it up. Rows created before keep the ids they have:
nothing is ever relabelled.

**An id cannot move, so such a member cannot leave its epic.** `moai edit
<member> -e none` says so and changes nothing; `-e <another epic>` does move it,
and the id it keeps still reads `<first epic>.<body>`. Aim a plan before you
unfold it — for a member that has to stand somewhere else, create it there.

**A group's column is read from its members.** Do not `moai mv` an epic or a
milestone — pick up one member and it stands `in_progress`, finish them all and it
stands `done`, by itself. To give up on a group while members are left, `moai defer`
those members — and if no member ever finished, deferring them leaves it in the
first column, so defer the group itself to take it out of the plan.

**While a milestone is running, what is inside it comes first.** Whether it is
running is read the same way as above — if even one member stands in a started
column, it is running. There is no command that opens it and no new field.

- `moai ready` gives out the work inside it and leaves only `p0` outside. What is
  running, and how many it held back, is one line under the list; on the board it is a `moai status` notice
- **`p0` gets picked up whether or not it is in the milestone** — that is the hotfix
  slot. In the ordering `p0` comes first and the milestone second
- **Work is never pulled into a running milestone.** What ships was decided before it
  started, and three doors put work in afterwards — the person opens two of them. They
  attach it (`moai edit <id> --milestone <milestone>`); or they say yes to a plan you
  showed them and you attach it in that same breath (fork 3); or it came out of a member
  you are working on and is created inside that member's epic (`-e <that epic>`), where
  the release is inherited. Writing `--milestone <the running one>` on a row that stood
  outside, or moving such a row under an epic that is in it, is none of those three: it is
  you deciding what the release contains, so say it to the person and leave the row where
  it is
- **Nothing is blocked.** A `moai mv` that picks up work from outside goes straight
  through, and so does a `--milestone` that carries a row in — the rule above is a rule
  for you, not a refusal. What is already picked up is simply finished — the same ground as never taking work back late
- If two milestones are running, both are inside, and the ordering within them is the one below (`p` · deadline · age)
- **Within one `p` the nearer deadline comes first**, whether a milestone runs or not, and a
  row with none comes last. It follows the earliest deadline of the row and its open,
  not deferred milestone, epic and parents — the ancestors `due apply` reads. Group closure includes
  archived members. Where a milestone runs, its work still comes before outside work of the same `p`
- **A setup with only two columns has no running milestone** — there is no column
  that says "started but not finished", so the rule itself does not stand. In that
  setup `ready` and the board are as they were"#;

/// 여러 프로젝트. **`main` 에 있는 것만 적는다** — 탐색기의 프로젝트 층이나
/// 프로젝트 색처럼 아직 서지 않은 것을 적으면, 시킨 대로 친 명령이 없는 것을 찾는다.
const PROJECTS: &str = r#"    moai project add <dir>                 register it in my config (accepted even without `.moai`)
    moai project ls                        what is registered and how it stands

Called outside a `.moai`, `moai`, `moai status` and `moai ready` give an overview
of every registered project, one block each. Add `--worktree` and each project
overlays its sibling worktrees too. Other commands cannot tell which project you
mean, so call them as `moai -C <dir> <command>`. In `moai tui`, `0` puts every
registered project into one list — a header row per project with that project's
rows under it. Outside a `.moai` it opens there; inside one it opens within that
project. The top header numbers each project, and pressing that number jumps
straight to it — `0` is the single list.
On a header row, `l`/`→` expands it (that is when the project is read) and `h`/`←`
folds it; `Enter` goes inside. Parking (`SPC n`) and marking read (`r`) go to the
project of the row under the cursor, and search and filters apply within a project only.
From there, `SPC p a` picks a directory to register (a monorepo subdirectory
counts separately) and `SPC p d` takes one off the list. With nothing registered,
opening outside still shows an empty list that points at `SPC p a`."#;

/// 화면의 말(moai-acy5). AGENTS.md 에만 적혀 있어 스킬만 읽는 세션은 `MOAI_LANG` 을 몰랐다 —
/// 조각으로 빼 참고 문서도 같이 읽는다.
const LANGUAGE: &str = r#"English is the default. For another language, pass it as in `MOAI_LANG=ko moai status`,
or write `lang = "ko"` under `[i18n]` in your user config (the environment variable
wins over the config). The languages are en, ko, zh, ja and es, and text a language
does not carry yet comes out in English — the two that are full right now are en and ko.
**The system locale (`LANG`, `LC_ALL`) is not read**: it changes only through one of
those two ways. How to add a translation is in the moai repository's `i18n/README.md`."#;

/// 새 판을 묻는 일과 그것을 끄는 두 길(moai-5gka). **손잡이가 코드에만 있으면 끄는 법을 아무도
/// 모른다** — 에이전트가 도는 기계에서 그것을 끄는 사람이 이 글을 읽는 사람이다. `MOAI_API_URL`
/// 은 안 적는다: 거울과 시험이 쓰는 자리지 사람이 고를 손잡이가 아니다.
const UPDATES: &str = r#"The explorer asks GitHub once a day whether a newer release is out, and the version
line in its header says which of four it is — a new release, the latest, ahead of the
latest (a build from source), or not asked. **Nothing is blocked**: it is one line, and
the exit code never changes.

It only asks where a person is watching. `--json`, a pipe and anything that is not a
terminal never ask, so a machine running agents does not knock on the outside every run.
The answer, when it was asked and where it was asked are held next to your user config
in `latest.toml`. Ask somewhere else and the answer from the other place is not reused.

    [update]
    check = false        # in your user config: never ask on this machine
    repo = "owner/name"  # where releases come from — buzzni/moai unless written

    MOAI_NO_UPDATE_CHECK=1 moai tui     # or just for this run

`moai update` upgrades the moai that is running: it runs that repository's
`install.sh` over the binary's own directory. `MOAI_REPO` wins over `repo` for one
run, and the repository's `.moai/config.toml` is never read for it. A build from
source and a directory you cannot write are refused before anything is fetched."#;

/// 커밋과 이슈를 잇는 고리(moai-wqm7). **새 저장소는 이 저장소의 CLAUDE.md 규약을 모른다** —
/// 여기 안 적으면 커밋 칸(`show <id>`·탐색기 상세)이 늘 빈다.
///
/// **예시 제목의 id 는 `<id>` 로 둔다.** 이 글은 모든 저장소에 심긴다 — 이 저장소의 이슈 id 를
/// 박으면 남의 저장소에서는 아무것도 안 가리키고, 접두사가 다른 저장소에 `moai-` 를 가르친다.
const COMMITS: &str = r#"Put the id of the issue a commit touched in the commit subject — `feat: draw the blocked line (<id>)`.
moai does not store commits on the issue. `moai show <id>` and the explorer detail
find that issue's commits on the spot, **by the id written in the subject**. Do not
copy hashes into notes — one squash or rebase makes them stale, and the commit that
closes an issue does not know its own hash in advance.

- Put it **in the subject**. In the body, only lines that open with a trailer word count — `Refs:`, `Closes:`, `Fixes:`.
  An id written anywhere else in the body does not (a tracker commit lists a whole run of
  ids, and they must not all stand as that issue's commits)
- **A repository that squashes adds the trailer.** A squash moves the subjects of the
  commits it folded into the body, so by subject alone those commits vanish whole —
  one `Refs: <id>` line keeps them
- Ids match whole-word. A child's commit (`<id>.x1y`) is not the parent's — a commit
  that takes review findings in belongs to the review by the review issue's id, and the
  `merge: … (<id>)` that folds a worktree in belongs to the work
- A commit that carries nothing but a pick-up or a close starts with `chore(tracker):`.
  The detail leaves those out of the drawing (they stay in `--json`'s `commits`, flagged `tracker`)
- `commits` in `moai show <id> --json` is **always there.** An empty array means "no
  commit names that id", and `commits_error` stands only when git could not be read —
  it is there so a machine can tell "nobody has touched it yet" from "it could not be
  asked here". That value is an object with `kind` and `said`. What you branch on is
  `kind` (`no_git`, `not_a_repo`, `stream`, `encoding`, `failed`); `said` is one line
  for a person to read, so do not match on its words"#;

/// 일한 AI 한 줄(moai-8f2g). **꼴은 `model::parse_work` 가 읽는 그것이다** — 이 글과 9-1 의
/// 노트 줄이 다른 꼴을 가르치면 감독 아래의 일이 모두 회사·토큰이 빈 줄을 적어 통계가 빈다.
/// 저장하지 않는다: 적는 것은 `note` 이고 `work` 는 그 글을 읽은 값이다.
const WORK: &str = r#"Before you close it, leave one line on the issue naming the AI that actually did the
work. It is a note, not a field.

    moai note <id> 'model: <vendor>/<model> (<grade> — <why>)'

- The vendor is `anthropic`, `openai` or `google`; the model is its real name (`opus-5.5`, `sonnet-5.5`); the grade uses the same words as the review grades
- **No token count.** The line carries no `tokens=` — what a window or an agent shows is not what the work cost, and a false number is worse than none. A line written with one before still reads
- **Quote free text with single quotes** — inside double quotes the shell expands
  backticks and `$(…)` as commands, so the text is cut off and the call ends in 0.
  If the text itself contains a single quote, stream it from stdin with `-b -`
- `work` in `moai show <id> --json` reads those lines out. It is **always an array**,
  and a line that does not fit the form simply does not become a value — it stays a
  note. Only lines that start at the beginning of a line count; indented lines and
  lines inside a fence are read as examples
- A list, `moai show [filters] --json`, gives the same `work` on every row — when you
  are adding several issues up, call the list once instead of calling per id, with
  `--archived` so every closed row is in (`--all` leaves out what has stood in done
  for `archive_days`), or let `moai stats --json` add them up: its `work` counts the
  lines by model and by grade"#;

/// 통계(moai-1hka). **세는 자는 `report::stats` 하나다** — CLI 와 탐색기(`SPC g s`)가 같은 값을
/// 읽으므로, 여기 적는 계약은 둘 다의 것이다. 읽는 것은 스냅샷의 필드와 노트의 `model:` 줄뿐이고
/// 저널의 칸 옮김은 접지 않는다(CLAUDE.md "저널은 상태 계산에 읽히지 않는다").
const STATS: &str = r#"    moai stats                           columns, priorities, flow, lead and cycle time, AI work
    moai stats -e <epic> --by tag,assignee   one epic, two axes in full
    moai stats --bucket day --last 14    flow per day for the last fourteen days
    moai stats --json                    the same numbers for a machine

It takes the filters `moai show` takes and counts one kind — `issue` unless
`--type` names another; a group is measured through its members (`-e`,
`--milestone`). Done, deferred, backlog and the archive are opened, because a
count of history that hides what closed would say nothing closed. In the explorer
`SPC g s` opens the same numbers as bars, narrowed by the filter that is hung.

- **Unknown is not zero.** A done row with no `started_at` (it closed before that
  field existed) is counted under `unknown` in `cycle_time`, never as 0 minutes.
  Durations are wall clock in minutes, not effort. AI work is counted in lines;
  tokens are not added up
- **When a row closed** is the time `--done` reads — rows standing in done now, at
  the time they got there. A reopened row is not counted as closed
- **Flow buckets are cut in the screen's time zone**, the zone `--created <day>`
  reads; `flow.zone` names it. Weeks start on Monday
- **An axis need not add up to `rows`.** A row counts once per tag, and a row
  that stands in no group — a twin's eclipsed line, which `-e none` leaves out
  too — is under no epic and no milestone, not under `null`
- **Every key is always there** except `by` (narrowed by `--by`), `email` on an
  assignee with none, and `journal_error` (only when a journal could not be read)
- `moai show <milestone>`'s "Spent" folds closed children into their parent's
  span and ends at `done_at`; `stats` takes each row as its own sample and ends
  when the row entered done (the time `--done` reads). So the two can differ on
  the same milestone — where children closed, and on rows whose `done_at` and
  column time disagree (closed before `done_at` existed, or edited by hand)"#;

const PEOPLE: &str = r#"**The assignee comes for free** — whoever created it is the assignee. To hand it to
someone else, `-a "Name (email)"`; to leave it unowned, `-a none`. The name and
email come from `git config`, and when they are not there you pass them with
`--user "Name (email)"` or `MOAI_ACTOR`.

**Work that is not yours is asked about.** `moai ready` and `moai prime` hand out
only your own rows; a row assigned to someone else, or to nobody, stands apart under
`others` (`owner` is `theirs` or `unowned`). Ask the person before you pick one up,
and on a yes take it over and say who said yes:

    moai mv <id> in_progress --from todo --take -m '<who said yes>'

You become the assignee in the same write and a note `Taken-over: <who it was|none>`
keeps whose it was — it also takes a row that already stands in that column, so give
`--from` the column you saw: if the owner picked it up meanwhile, nothing is taken. Without
`--take` a person in a terminal still moves it (one line on stderr says whose it is);
the hook refuses it (rule 5). Who you are is matched by name or email, the same as
`-a me`; when it is unknown nothing is set apart."#;

const CLOSING: &str = r#"Run `moai status` once more and see whether the warnings grew. Warnings block
nothing — they shine a light on issues with no epic, reviews stalled for a long
time, and how much you have open at once. Backlog piling up and what is deferred are
not warnings; they stand apart as notices (`notices`).

If you end the session still holding something, leave one line on that issue for
the next session to take over from. The next session reads it in the history under
`moai show <id>`.

    moai note <id> 'Next: <what comes next>'

If this session made a mistake the next one would make too, write it down as a lesson while
you still hold the row it came from (the page is a change to the repository, as rule 2 counts it) —
`moai wiki search '<its words>'` first, then `moai wiki learn`; `moai-wiki` says which mistakes count."#;

/// 위키를 AGENTS 블록과 참고 문서에 알리는 조각(moai-bl3x). **짧게 둔다** — 어떻게 쓰는가는
/// 셋째 스킬 [`wiki`] 에 있고, 언제나 읽히는 블록에 그 본문을 얹으면 모든 세션이 그 값을 낸다.
/// 여기는 "있다·어디 있다·누가 고친다·아무것도 안 막는다" 네 가지만 말한다.
const WIKI: &str = r#"The repository's manual is markdown pages under one directory — `docs` unless `wiki_dir`
in `.moai/config.toml` says otherwise. `moai wiki ls` lists them and `moai wiki show <slug>`
prints one. When an epic changes what a person does, the window that did it fixes the page
on its branch before the merge, and `moai skill install` plants a skill for it, `moai-wiki`,
that says how — and sweeps the wiki when a person calls it. Nothing checks this.
Before you touch a place, `moai wiki search '<words>'` finds it; read the sections under the
`Wiki` block of `moai show <id>` (`wiki` in `--json`) first."#;

/// 위키를 고칠지 가르는 물음의 낱말 — **에픽이 사람의 쓰임을 바꿨는가.** 일꾼 브리프 7-4 와 위키
/// 스킬이 같은 물음을 묻는다. 두 벌로 적으면 한쪽에만 낱말이 늘어, 브리프로 물은 일꾼과 스킬로
/// 물은 창이 같은 에픽을 다르게 가른다.
const CHANGED_USE: &str = "a key, a command, a flag, a file, a format, a procedure";

/// 위키 페이지를 머지에 태우는 커밋 줄. **일꾼 브리프 7-4 와 위키 스킬이 이 한 줄을 쓴다** — 7-3 의
/// CHANGELOG 줄처럼 손으로 두 벌 적으면 한쪽만 고쳐져, 브리프를 따른 일꾼과 스킬을 따른 창이
/// 다른 제목과 다른 경로로 커밋한다. `<wiki dir>` 은 `moai wiki ls --json` 의 `dir` 이다.
///
/// **`add` 가 앞에 선다**(리뷰 moai-bl3x.vbw 1번). `git commit -- <디렉터리>` 는 git 이 아직 모르는 파일을
/// 안 담는다 — 고친 페이지가 하나라도 있으면 새 페이지만 빠진 채 0 으로 끝나고, 새 페이지뿐이면
/// "nothing added" 로 진다. 새 페이지는 위키 걸음이 가장 자주 쓰는 것이라, 빠진 페이지는 머지에 안
/// 실리고 `git worktree remove` 가 그 untracked 파일로 멈춘다. 두 줄로 두는 것은 `&&` 로 이은 한 줄을
/// 워크트리 세션의 셸 가드가 통째로 거절해서다.
const WIKI_COMMIT: &str = r#"git add -- <wiki dir>
git commit -m "docs(wiki): <what changed> (<epic>)" -- <wiki dir>"#;

/// [`WIKI_COMMIT`] 에 위키 디렉터리를 채운 것 — `moai wiki learn` 이 페이지를 쓴 뒤 끝 줄로 낸다(moai-4s5n.n7j).
/// 브리프 7-4·위키 스킬과 같은 줄이라야 교훈 페이지도 같은 제목·같은 경로로 머지에 실린다.
pub fn wiki_commit(dir: &str) -> String {
    WIKI_COMMIT.replace("<wiki dir>", dir)
}

/// 집은 채 닫을 때 남기는 한 줄. `CLOSING` 과 세션을 닫을 때의 붙듦이 같은
/// 글을 내야 한다 — 안내가 가르친 줄과 훅이 내민 줄이 다르면 둘 다 안 믿는다.
///
/// **`status` 가 이것을 비추지 않는다.** 마지막 note 는 저널을 훑어야 나오는
/// 값이라, 비추는 순간 저널이 `status` 에 읽힌다. `show` 를 한 번 더 치는 것이
/// 실제로 불편해지면 그때 스냅샷 필드를 논의한다 (moai-0rui).
pub fn handoff(id: &str) -> String {
    format!("moai note {id} 'Next: <what comes next>'")
}

/// 갈림길 1 의 둘째 물음 — 규칙 1 의 글과 그 거절문(`hook::create_in`)이 함께 쓴다. 손으로 옮겨
/// 적던 두 벌은 한쪽만 고쳐도 안 붉어졌다(moai-nxw8). 앞의 임자(`에픽이`·`<id> 가`)는 부르는 쪽이 붙인다.
pub const PLEDGE: &str = "cannot deliver what it promised without this";

/// 낱말표의 열 — 스킬을 심는 세 에이전트(moai-xs2h, 2026-10-04 사용자 결정). 차례가 [`Verb::words`] 의 차례다.
pub const VENDORS: [&str; 3] = ["Claude Code", "Codex", "Antigravity"];

/// 그 에이전트에 없는 걸음, 또는 moai 가 아직 모르는 걸음.
const NO_VERB: &str = "—";

/// 벤더 낱말표의 한 줄(moai-xs2h.r2d) — 걸음 하나를 **하는 일**로 이름 짓고, 세 에이전트가 그것을 치는 글을
/// [`VENDORS`] 의 차례로 든다.
pub struct Verb {
    pub step: &'static str,
    pub words: [&'static str; 3],
}

/// 리뷰를 부르는 걸음. 규칙 3 의 글이 칸을 여기서 읽는다 — 표와 규칙에 따로 적으면 한쪽만 고쳐진다.
///
/// **리뷰는 일꾼의 대화형 세션 안에서 돈다**(2026-10-04 사용자 결정, moai-5kk1). Codex·Antigravity 칸에 적었던
/// `codex review`·`agy -p` 는 새 에이전트 프로세스를 띄우는 길이었다 — 감독도 일꾼도 에이전트를 직접 실행하지 않고
/// 헤드리스로 돌리지 않는다. 그 세션에 리뷰 기능이 있으면 그것을, 없으면 일꾼이 스스로 diff 를 읽는다. 두 칸은
/// 같은 글이다 — 규칙 3 은 그것을 한 번 싣는다.
const REVIEW_VERB: Verb =
    Verb { step: "Review the work", words: ["`/code-review`", REVIEW_IN_SESSION, REVIEW_IN_SESSION] };

/// Claude Code 밖의 리뷰 — 그 세션 안의 리뷰, 없으면 일꾼 스스로. [`REVIEW_VERB`] 의 두 칸이다.
const REVIEW_IN_SESSION: &str = "the review this session has, else read the diff yourself";

/// **벤더 낱말표**(moai-xs2h.r2d, 2026-10-04 사용자 결정) — Claude Code 에만 있는 걸음을 세 에이전트의 열로 가른다.
/// 스킬 본문은 하는 일로 말하고 칸을 이 표에서 읽게 한다. 에이전트마다 SKILL.md 를 따로 내면 같은 글이 세 벌이 되어
/// 반드시 갈라진다(이 모듈 머리의 "왜 한 출처인가") — 그래서 세 트리가 같은 글을 받고, 다른 것은 이 표의 열 하나다.
///
/// **칸의 글은 기획 노트(마일스톤 moai-5m2h)의 조사와 사용자 결정에서 왔다** — Codex 의 `request_user_input`,
/// Antigravity 의 `/clear`(2026-10-04 사용자 결정, 이 컨테이너에서는 못 쟀다 — 에이전트를 띄우지 않는다). Codex 의
/// `/clear` 는 그 조사가 고른 `/new` 를 갈아 낀 것이다(2026-10-27 사용자 지시, moai-2t9u) — `/new` 는 새 대화를 어디서
/// 돌릴지 묻는 작업 디렉터리 메뉴를 띄워, 감독이 사람 없이 창을 못 비웠다. 못 확인한
/// 것은 지어 적지 않고 [`NO_VERB`] 로 둔다: 지어낸 명령은 치면 실패하고, 빈 칸은 표 아래 한 줄(사람에게 알리고
/// 건너뛴다)이 받는다.
///
/// **세션 사이 통신은 표에 없다**(moai-obxm) — moai 는 통신을 안 든다. 깨우기 줄(`moai send --wake`)은 우편함과 함께
/// 걷었고, tmux 밖에서는 창을 비우는 것이 사람의 몫이다(tmux 안의 감독은 [`tmux`] 스킬로 칸을 비운다, moai-u99i).
///
/// 표를 싣는 것은 `moai` 스킬 하나다([`verbs_section`]) — 세 벤더에 다 심기는 스킬이다. 감독 스킬과 그 일꾼 글은
/// Claude Code 에만 가니(moai-obxm) 도구를 바로 적는다.
pub const VERBS: [Verb; 9] = [
    // **Claude 는 들지 않는다**(moai-9js2, 2026-10-25 사용자 결정) — `.worktrees/` 로 드는 `EnterWorktree` 는 부를
    // 때마다 사람에게 승인을 묻고, allow 규칙으로 안 꺼진다. 그래서 칸이 도구가 아니라 "들지 말고 겨눈다" 다.
    Verb {
        step: "Work in the worktree",
        words: [
            "stay in the root and aim every call at its absolute path — not `EnterWorktree`, which asks the person to approve each call into `.worktrees/`",
            "`cd` into it and run every command there",
            "`cd` into it and run every command there",
        ],
    },
    Verb {
        step: "Come back to the root",
        words: [
            "nothing if the shell never left; `cd` to the root if a `cd` moved it — the shell keeps it — and `ExitWorktree(keep)` only after an `EnterWorktree`",
            "`cd` to the root and run every command there",
            "`cd` to the root and run every command there",
        ],
    },
    Verb {
        step: "Ask the person watching",
        words: ["`AskUserQuestion`", "`request_user_input`", "ask in the conversation and wait"],
    },
    Verb {
        step: "Plan a request",
        words: ["`/moai-plan`", "follow fork 3 in this session", "follow fork 3 in this session"],
    },
    REVIEW_VERB,
    Verb { step: "Change the model (the person does it)", words: ["`/model`", "`/model`", NO_VERB] },
    Verb { step: "Clear the window (the person does it)", words: ["`/clear`", "`/clear`", "`/clear`"] },
    Verb {
        step: "Call a skill (the person does it)",
        words: ["`/<skill>`", "`$<skill>`", "ask for the skill by name"],
    },
    Verb { step: "Stop what a review left running", words: ["`TaskStop`", NO_VERB, NO_VERB] },
];

/// 낱말표 절 — `moai` 스킬이 싣는다(사용자 결정 2026-10-04, moai-obxm 에서 감독·일꾼이 빠졌다). 머리까지 여기서 낸다 —
/// 열의 차례는 [`VENDORS`] 에 있어, 머리를 표면에 따로 적으면 열을 바꿔 끼워도 머리가 엉뚱한 열을 이름 짓는다
/// ([`difficulty_table`] 이 한 번 겪은 자리다).
fn verbs_section() -> String {
    let head = format!("| Step | {} |", VENDORS.join(" | "));
    let rule = format!("|---|{}", "---|".repeat(VENDORS.len()));
    let rows: Vec<String> = VERBS.iter().map(|v| format!("| {} | {} |", v.step, v.words.join(" | "))).collect();
    format!(
        r#"## Words per agent

moai plants this skill for Claude Code, Codex and Antigravity alike, so a step that differs
per agent is named by what it does — each row of this table is one. Each agent types a step
its own way — read your own column.

{head}
{rule}
{rows}

A `{NO_VERB}` is a step that agent does not have, or one moai does not know yet: tell the
person watching and go on without it."#,
        rows = rows.join("\n")
    )
}

/// 규칙 다섯. 제목은 `RULES`, 리뷰 걸음은 `REVIEW_STEPS` 에서 온다.
fn rules() -> String {
    let [one, two, three, four, five] = RULES;
    let steps = indent(REVIEW_STEPS, "  ");
    let make = make_review("--parent <the issue>");
    // **세 칸을 다 싣는다**(리뷰 moai-xs2h.dir 9번) — 표를 가리키기만 하던 판은 낱말표가 든 스킬이 안 심긴 창을
    // 없는 표로 보냈다. 이 글은 이제 참고 문서([`reference`])에만 서고(moai-w0zr), AGENTS 블록의 규칙 3 은 같은 두
    // 칸(Claude Code 의 `/code-review`, Codex·Antigravity 의 제 리뷰)을 제 줄로 싣는다 — 블록만 읽는 창이 같은
    // 자리에 서지 않게. Codex 와
    // Antigravity 의 칸은 한 글이라([`REVIEW_IN_SESSION`]) 한 번 싣는다 — 둘이 갈리면
    // `the_skills_carry_the_words_table_and_rule_three_points_at_it` 가 빠진 칸을 댄다.
    let [claude, elsewhere, _] = REVIEW_VERB.words;
    let stand_in = crate::skill::CMUX_STAND_IN;
    format!(
        r#"**1. {one}.** The issue in focus is the one you picked up — it has left the
first column and is not closed yet (`in_progress`·`review`).
Anything that comes out of that work belongs in the same epic (`-e <epic>`) or
under that issue (`--parent <id>`). If the epic {PLEDGE}, it is one of those two
even when you cannot do it now (fork 1). If it is not for now, park it with
`moai backlog add` — a backlog item is always free of this rule, and so is
`moai add --from` (what it creates is an epic and its children, one unit on its own).
Creating a milestone is also free of this rule: it groups a release rather than creating an issue.

**2. {two}.** `moai mv <id> in_progress`.
What counts is work inside the repository — `.moai/`, `.claude/`, `.agents/`, `.codex/`,
`.worktrees/`, `target/` and anything outside the repository (scratchpad, temporary
files) do not. Shell writes (`>`, `>>`, `sed -i`, `tee`, the destination of `cp`·`mv`·`install`)
count as much as `Edit` and `Write`. If it was not in the plan, create it with `moai add 'a title'`
and pick that up. A session holding work is refused a write into another epic's worktree, even
while a row it holds has no worktree yet; one whose held work all has its worktree standing is
also refused a write that lands in the main checkout — wherever its shell stands. The refusal
names the same file where the work it belongs to lives. A worktree carrying the
pickup mark of a row this session surely picked up is also that row's worktree.

**3. {three}.** Before you call a review, create a review issue tied to
what you are reviewing. The review is {claude} in Claude Code; in Codex and
Antigravity it is {elsewhere}.
It runs inside your own session — never start another agent program for it. The other
steps that differ per agent are under "Words per agent" in the `moai` skill.

    {make}
{steps}

The angle (`-b`) and the closing line (`-m`) are **actually required.** Calling
without them is refused, and the refusal hands you the command to fix it.
**Do not ask a human** — running that command as given goes through.

**Keep the reviewer's words and your own call in two notes** — what the reviewer
said and what you decided are different texts. Write what you handed on **with
the issue id**. A line that only says "handed on" is never read again. Where the
review text lives is in the skill's `references/commands.md`.
{REVIEW_OVER_LIMIT}.

**4. {four}.** `tmux kill-server` and `kill-session` without `-L`/`-S`, and
`pkill`/`killall` aimed at tmux, are refused. When the session runs inside tmux
`$TMUX` is set, so a bare `tmux` ignores `TMUX_TMPDIR` and attaches to that
server — one line kills every session in it. A tmux you are testing gets its
own server.

    {TMUX_OWN}

Under cmux claude-teams (`$TMUX` starts with `{stand_in}`) the `tmux` on `PATH` is cmux's shim: it
drops `-L`, `-S` and `-f`, so `new-session`, `new-window`, `split-window`, `send-keys`,
`respawn-pane` and the `kill-*` commands open, close and type into workspaces and tabs in the
person's cmux, and `env -u TMUX` takes away only the fake `$TMUX`. The hook refuses
those through the shim. Call a real tmux by its absolute path instead — `type -a tmux` lists the
candidates; take one whose `readlink -f` has no `cmux` in it:

    {TMUX_OWN_REAL}

**5. {five}.** A `moai mv` into a started column on a row whose assignee is
someone else — or nobody — is refused unless it carries `--take`. Ask the person
watching first. On a yes, take it over and say who said yes:

    {TAKE_OVER}

You become the assignee in the same write, and a note `Taken-over: <who it was|none>`
keeps whose it was. `moai ready` hands out only your own rows and sets the rest
apart (`others`), and what someone else picked up is not your focus. When who you
are is unknown, nothing is refused.

**Where no hook stands, the rules are words only.** The hooks stand where
`moai skill install` planted them for your agent — Claude's plugin, Codex's
`.codex/hooks.json` once a person has trusted it in `/hooks`, Antigravity's
`.agents/hooks.json`. An agent without them, and a tool call that sends no hook
(Codex sends them only for its shell, `apply_patch` and MCP calls) or that the
hooks do not read (input typed into a command already running), is refused
nothing — keep the five yourself. Rules 4 and 5 most of all: they guard the
person's other sessions and other people's work, and nothing else will."#
    )
}

/// 남의 줄을 넘겨받는 줄 — 규칙 5 의 글(`rules`)이 싣는다(moai-0zjo). 꼬리는 [`TAKE_YES`] 다.
pub const TAKE_OVER: &str = "moai mv <id> in_progress --from todo --take -m '<who said yes>'";

/// 넘겨받는 줄의 꼬리 — 규칙 5 의 거절문(`hook::take_in`)과 `mv` 의 알림(`cmd::mv`)이 이것으로 줄을 짓고,
/// [`TAKE_OVER`] 가 이것으로 끝난다(`the_take_over_line_ends_with_its_tail` 이 맨다). 손으로 따로 적던 판은
/// 이 상수의 글이 거절문에 닿는다고 적어 두고 실제로는 어디에도 안 닿았다(moai-0zjo 리뷰).
pub const TAKE_YES: &str = "--take -m '<who said yes>'";

/// 시험용 tmux 를 띄우는 줄 — 규칙 4 의 글과 거절문이 함께 쓴다.
pub const TMUX_OWN: &str = "env -u TMUX tmux -L <unique name> …";

/// cmux 의 가짜 `$TMUX` 아래(`cmux claude-teams`)에서 시험용 tmux 를 띄우는 줄(moai-e7vm.83t) — 그 아래의 `tmux` 는
/// `-L`·`-S` 를 버리는 shim 이라 [`TMUX_OWN`] 이 그대로는 사람의 cmux 에 닿는다. `<real tmux>` 는 shim 이 아닌
/// tmux 의 절대 경로다. 규칙 4 의 글·일꾼 걸음과, 가짜 아래의 모든 규칙 4 거절문(`hook::own_line`)이 함께 쓴다.
pub const TMUX_OWN_REAL: &str = "env -u TMUX <real tmux> -L <unique name> …";

/// 안내 전문이 사는 파일(moai-cbfz) — `init --guide file` 이 쓴다. 트래커 디렉터리 안이라 뿌리를 안 어지르고,
/// 추적 여부를 `.moai` 와 함께 따른다.
pub const GUIDE_FILE: &str = ".moai/guide.md";

/// 안내 전문의 첫머리 — 제목과 첫 문장이다. **`.moai/guide.md` 가 moai 의 안내인지 이 글로 알아본다**(리뷰 moai-8gwh
/// 5번): `--guide block` 이 그 파일을 걷을 때 사람이 같은 이름으로 둔 메모까지 지우지 않으려는 것이다. 그 파일이
/// 생긴 판(moai-cbfz)부터 [`agents`] 가 이 두 줄로 열었으니(제목과 첫 문장은 moai-54k2 의 영어 통일부터 그대로다)
/// 어느 판이 쓴 전문이든 이것으로 연다. 바꾸면 옛 판이 쓴 파일을 못 알아봐 남긴다 — 시험이 [`agents`] 의 첫머리와 맨다.
pub const GUIDE_OPENING: &str = "## Issue tracker — moai\n\nThis repository's work lives in `.moai/issues.jsonl`.\n";

/// 링크 블록의 끝줄 머리 — **링크 모드는 이 줄로 알아본다**(리뷰 moai-zynt.63u). 블록이 `.moai/guide.md` 라는
/// 글을 품는지로 가르던 판은 그 경로를 적은 손질 한 줄에 블록 모드 저장소를 링크 모드로 갈아 끼웠다.
pub const GUIDE_MARK: &str = "<!-- moai:guide";

/// `init --guide file` 이 AGENTS.md 블록에 두는 몇 줄. 파일이 없는 자리(그 파일을 안 담은 클론)를 위해 같은
/// 글을 내는 명령을 함께 댄다 — 바이너리만 있으면 어디서든 같은 글을 얻는다.
///
/// **끝줄이 가리키는 전문의 해시를 든다**(리뷰 moai-zynt.63u). 전문이 바뀌면 링크도 바뀌어야 블록의 마커가
/// "어느 바이너리가 쓴 그대로" 를 가린다(`Stale::Binary`, moai-mj45) — 바이너리마다 같은 링크를 두던 판은
/// 새 바이너리가 쓴 전문을 옛 바이너리가 "손으로 고쳤다" 로 읽어, 따라 친 `init` 이 새 안내를 옛 글로 되돌렸다.
pub fn agents_link() -> String {
    format!(
        "## Issue tracker — moai\n\n\
         This repository's work lives in `.moai/issues.jsonl`, and moai is the tool for it.\n\
         Read [`{GUIDE_FILE}`]({GUIDE_FILE}) before you start — it says how to work here.\n\
         If that file is not there, `moai init --print` prints the same text.\n\
         {GUIDE_MARK} hash:{:08x} -->\n",
        crate::text::fnv1a32(agents().as_bytes())
    )
}

/// `init` 이 AGENTS.md 의 마커 사이에 쓰는 블록. **언제나 읽히는 산문이다.**
///
/// 한때 여기에 "정적이라 `bd prime` 같은 명령을 따로 두지 않는다 — `moai status` 가
/// prime 이다" 가 적혀 있었다. `moai prime` 이 서면서 그 말이 틀렸는데(moai-5ok8), **이
/// 블록이 곧 에이전트가 읽는 글이라** 고치지 않으면 도구가 제 명령을 없다고 가르친다.
/// 나뉜 자리는 이렇다 — 보드(`status`)는 사람이 한 화면으로 훑는 것이고, `prime` 은
/// 세션 첫머리와 접힌 뒤에 **다시 주입되는** 짧은 한 판이다. 둘 다 이 블록의 짧은 명령표와 [`CHEATSHEET`] 에 선다.
///
/// **언제나 지킬 약속만 싣는다**(moai-w0zr) — 나머지는 `moai` 스킬의 `references/commands.md`([`reference`])로
/// 내렸다. 그 파일은 `moai skill install` 이 심을 때만 서고(`init --yes` 는 안 심는다), 블록은 저장소 뿌리에서
/// 읽히니 경로를 뿌리부터 적고 스킬이 없을 때의 길(`--help`)을 함께 댄다. 규칙 제목은 [`RULES`] 에서 온다 —
/// 훅의 거절문과 같은 글이다.
pub fn agents() -> String {
    let [one, two, three, four, five] = RULES;
    let (claude_dir, agents_dir) = (crate::skill::DIR, crate::skill::AGENTS_DIR);
    format!(
        r#"## Issue tracker — moai

This repository's work lives in `.moai/issues.jsonl`.
Do not use TodoWrite or a markdown TODO list. {NO_GATE}
Start a session with `moai status`. `moai ready --json` separates your ready work,
other people's or unowned work (`others`), and deferred or blocked work (`held`).

    moai prime · moai ready                 what you hold and can pick up
    moai tui                                open the explorer
    moai show <id> · moai show -g <keyword> details and search
    moai add '<title>' -p 1 -t bug -e <epic> create
    moai mv <id> in_progress                pick up → review → done
    moai note <id> '<what you found>'        leave a memo
    moai backlog add '<thought>'            park work for later
    moai wiki search '<words>'              search the manual

Every command accepts `--json`; use `moai <command> --help` for details.
`references/commands.md` below is the installed `moai` skill's reference —
`{claude_dir}/skills/moai/` for Claude, `{agents_dir}/moai/` for Codex and Antigravity.
`moai skill install` plants it; without it, command help is the reference.
In shared repositories pick up one id at a time with `moai mv <id> in_progress --from todo`;
a stale move fails rather than overwriting another session. `defer` also accepts `--from`.
A linked worktree's `moai`
reads and writes the main checkout's tracker; do not edit its `.moai` snapshot.

### The three forks

1. Use `moai add` for work you would pick up now; use `moai backlog add` for later.
   If an epic cannot deliver its promise without it, create a member in that epic even
   when it cannot be done now; do not park or defer that promise.
2. Use `moai defer <id> -m '<why>'` for work not done now; never mark it done.
3. If a request spans files, show one plan with an epic and three to seven issues and ask
   before coding. Use `/moai-plan` in Claude Code, or plan in this session in Codex and
   Antigravity. Ask about the deadline and any running milestone in the same breath;
   attach the milestone only on a yes. Ask when a requested issue or backlog item is due too;
   no answer means no deadline, and a start date is the person's to choose. On a yes use
   `moai add --from -`. See `references/commands.md` for plan syntax and exceptions.

### What to write in an issue

Pass a short title and a separate markdown body (`-b -`); use lists, not narrative or emoji.
The person's `[writing] detail` wins; default to `detailed`. Read `moai writing --json`
if the board did not say it. Detailed bodies cover goal, context, decisions, steps, tests,
out of scope, order, shared files and role; brief ones give what, where and next. Notes
record what was done and what remains. Keep machine-readable lines `model:`, `Lesson:`,
`Report-checked:`, `Review-ready:`, `Regression-of:`, `Summary:`, `Sent:`, `Next:`,
`report:`, `Model ran:`, `Subagent ran:`, `Unfolded:`, `Decided alone:` and `Plan stopped:`
in their original format. Do not shorten a reviewer's own words.
Bodies and wiki pages support footnotes, math, Mermaid, snippets and pictures (`moai image add`), notes
all but snippets; use them when lists fall short. See `references/commands.md` for syntax and surface limits.

### The five things the hook watches

1. **{one}.** Create them in the same epic or under
   the issue; park later work in backlog. An epic's unfinished promise remains a member.
2. **{two}.** `moai mv <id> in_progress`.
   Shell writes count too; tracker, agent settings, worktrees, target and scratch do not.
3. **{three}.** Create it before calling a review:
   `moai add 'review — <what>' -t review --parent <id> -b '<angle>'`. Pick it up, record
   the reviewer's words separately from your decision, and close with `-m '<decision>'`.
   In Claude Code review with `/code-review`; in Codex and Antigravity use the review this
   session has, else read the diff yourself. Never start another agent program for review.
4. **{four}.** Test on a separate server with
   `env -u TMUX tmux -L <unique name> …`; under cmux the shim drops `-L` and `-S`, so
   use a real tmux by absolute path: `env -u TMUX <real tmux> -L <unique name> …`.
5. **{five}**, including an unowned row; on yes use
   `moai mv <id> in_progress --from todo --take -m '<who said yes>'`.

Hooks do not cover every agent or tool call; keep these rules yourself. Details and the
commands for refusals are in `references/commands.md`.

### Commits and closing

Put the issue id in the commit subject; squash commits need a `Refs: <id>` trailer.
A commit containing only a pickup or close starts `chore(tracker):`.
Before closing, record the AI that did the work without token counts:

    moai note <id> 'model: <vendor>/<model> (<grade> — <why>)'

Run `moai status`, leave `moai note <id> 'Next: <what comes next>'` for unfinished work,
and record repeatable mistakes with `moai wiki search` and `moai wiki learn`.

### Further details

- Explorer control: `references/commands.md` and `moai ctl --help`.
- Backlog promotion, deferral, groups and deadlines: `references/commands.md` and command help.
  While a milestone is running, work inside it comes first; `p0` is the outside hotfix slot.
  The tool does not block outside work; never pull work into a running milestone yourself.
- Projects, language, update checks, merge driver and archive: `references/commands.md`.
- Supervisor, workers and wiki: `references/commands.md` and the relevant installed skill.
- Refresh this block with `moai init`; `moai init --check` reports whether it is stale.
"#
    )
}

/// 스킬의 SKILL.md. **본문은 한 화면이다** — 전체 명령은 `reference` 로 내린다.
///
/// 발동어는 frontmatter 의 `description` 이다. 항상 켜져 있는 비용이 이 한
/// 줄이라, 여기에 낱말을 더하는 것은 모든 세션에 값을 매기는 일이다.
///
/// **이 줄은 산문이 아니라 짝맞추개다**(moai-54k2 리뷰). 심는 글을 영어로 통일하면서 한국어
/// 발동어를 걷었더니, 한국어로 묻는 저장소에서 "뭐부터 할까" 가 짝맞출 글자를 잃었다 — 그러면
/// 이 스킬이 안 서고 세션은 이 줄의 마지막 문장이 막는 TodoWrite 로 돌아간다. 읽는 글은 영어로
/// 두고 **발동어는 두 말을 함께 싣는다**: 여기서 아끼는 것은 토큰이 아니라 발동이다.
/// `the_skill_description_keeps_its_korean_triggers` 가 그것을 못박는다.
///
/// **본문이 한 화면이어도 약속 하나는 싣는다**(moai-w0zr 리뷰) — `--guide hook`·`none` 인 저장소에는 AGENTS 블록이
/// 없고, 훅은 "쓰는 법은 `moai` 스킬에 있다"(`hook.unguided`)고 보낸다. 그 세션이 62KB 짜리 참고 문서를 다 읽기 전에도
/// 승인 게이트가 없다는 것([`NO_GATE`])과, 블록의 글을 아무것도 안 쓰고 받는 길(`moai init --print`)은 안다.
pub fn skill() -> String {
    format!(
        r#"---
name: moai
description: Use for this repository's work and issue tracking. "what should I do first", "sort out the to-dos", "create an issue", "how is it going", "let us do this later", "뭐부터 할까", "할 일 정리", "이슈 만들어", "진행 상황", "이거 나중에 하자", when a feature request has to be split into several parts, or when something out of scope comes to mind mid-task. Use this instead of TodoWrite or a markdown TODO list.
---

# moai — this repository's issue tracker

The work lives in `.moai/issues.jsonl`. {NO_GATE}

Follow the repository's moai instructions — the moai block in `AGENTS.md`. When no such
block is loaded, `moai init --print` prints it without writing anything; follow it.
Search the manual with `moai wiki search`. Start with `moai status` and use `moai ready`
to find work. For command details, the three forks, writing, hook rules, per-agent verbs,
and closing steps, read `references/commands.md`.
"#
    )
}

pub fn worker_setup() -> String {
    let full = worker_full();
    // 셋째 조각은 걸음 1 하나다 — 제 머리 없이 이으면 "The milestone branch" 절의 끝으로 읽힌다.
    format!(
        "{}\n## Step 1 — unfold a backlog\n\n{}",
        guide_slice(&full, "## The milestone branch", "## The steps"),
        guide_slice(&full, "1. Unfold it in the root", "2. Pick the members")
    )
}
pub fn legacy_worker_review() -> String {
    "# Review moved\n\nRead `worker.md` step 7 and The review brief.\n".to_string()
}
pub fn legacy_worker_finish() -> String {
    "# Follow-up moved\n\nRead `worker.md` steps 7-1 through 7-4.\n".to_string()
}
pub fn legacy_supervisor_step(step: &str) -> String {
    format!("# Supervisor step moved\n\nRead `../SKILL.md` step {step}.\n")
}
#[cfg(test)]
pub fn worker_review() -> String {
    let full = worker_full();
    guide_slice(&full, "7. Before merging", "7-1. Before merging").to_string()
}
#[cfg(test)]
pub fn worker_finish() -> String {
    let full = worker_full();
    guide_slice(&full, "7-1. Before merging", "8. Merge from the root").to_string()
}
pub fn worker_tmux_tests() -> String {
    let full = worker_full();
    guide_slice(&full, "4-2. **If you test tmux", "4-3. **If you would have to touch").to_string()
}
fn worker_review_brief_section() -> String {
    let brief = indent(&review_brief(), "    ");
    format!(
        r#"## The review brief

In a subagent, 7 raises the review on this prompt — copy it whole and fill every slot.
Create `<scratchpad>/<epic>/` first and save the filled prompt as
`{REVIEW_BRIEF_AT}`. Pass that absolute path to the review subagent with
instructions to read the whole file before starting. Use this epic's directory for all
review scratch files; a shared `<scratchpad>/brief.md` lets parallel epics overwrite each
other's prompts.

{brief}"#
    )
}
pub fn worker() -> String {
    let mut text = worker_full();
    text = text
        .replace(", and, in a subagent, the review brief of 7 (\"The review\nbrief\")", ". The review brief is below");
    text = text.replace(STAY_IN_ROOT, r#"## Stay in the root

**Never call `EnterWorktree`**, in a session or subagent: every call into `.worktrees/` asks the person for approval, no allow rule turns it off, and subagents have no such tool. Aim each command at `<root>/.worktrees/<epic>` with `git -C` or `(cd "<root>/.worktrees/<epic>" && …)` and every Read and Edit at an absolute worktree path, including conflict resolution. A session's shell retains `cd`; parentheses keep it in the root. A subagent's Bash starts in the root each call.

Run the root branch check, merge, worktree removal and tracker commits in the root. If already in a worktree, return with `ExitWorktree(keep)` if you entered it that way, otherwise `cd "<root>"`. A merge run inside the worktree lands nothing; removing your current directory strands the shell. Rule 2 refuses root writes when all held work has worktrees and names where to write instead; never work around it."#);
    // The assignment supplies the writing setting; the shared moai guide owns its detail.
    text = text.replace(&indent(DETAIL, "  "), "  Follow `Writing:` and the moai block's issue-writing rules; the moai skill's\n  `references/commands.md` has the detailed and brief formats.");
    for (start, end, pointer) in [
        (
            "## The milestone branch",
            "## The steps",
            "## The milestone branch\n\nFor a milestone base, read `worker-setup.md` — The milestone branch.\n\n",
        ),
        (
            "1. Unfold it in the root",
            "2. Pick the members",
            "1. For a backlog assignment, unfold it in the root as `worker-setup.md` step 1 says.\n",
        ),
        (
            "7. Before merging",
            "7-1. Before merging",
            r#"7. Review the whole epic once before merging — still this session, not another agent program. In Codex follow `worker-codex.md` step 7 instead. Read `review`, `review_grade` and `review_raise` from `moai models --json` and use `review_grade`. Only with `review_raise = "write-path"` raise it one step, once and capped at `max`, when a member touched the write path, concurrency, the storage format or hooks, or this worktree carries members of two epics (measured as one epic); `never` keeps the configured grade. Ask the person to put a session on the `review` model if it is not.

   Put the epic's `Review focus / 리뷰에서 볼 것` section (either heading) first in the angle, then development focus and the grade and reason. Use `<scratchpad>/<epic>/angle.md` and `-b -` for multiline or quoted angles; never share scratch directories. The range starts at `git -C "<root>/.worktrees/<epic>" merge-base <base branch> HEAD`, after pulling the base in 6. Create the review issue under the epic (rule 3):

       moai -C "<root>" add 'review — <what you are looking at>' -t review --parent <epic> -b '<what you are looking for and why>'

   In the same breath move finished members one id per call:

       moai -C "<root>" mv <member> review --from in_progress

   A member left in the first column (4-3, 7-1) answers with a non-zero code and stays — that is the pass-over, not a lost pick-up as in 2; one already in `review` stays too. moai answers in the screen's language, so read what it says: if it refuses `review` itself as not a column, leave the members in `in_progress`. Then **pick the review issue up**, and only then call the review:

       moai -C "<root>" mv <review id> in_progress --from todo

   In a session call `/code-review <grade> --fix <root>/.worktrees/<epic>`. In a subagent fill "The review brief" above, save it as `<scratchpad>/<epic>/brief.md` and raise it on the `review` model:

       Agent(subagent_type: "general-purpose", model: <review model>, description: "review <epic>", prompt: "Read <scratchpad>/<epic>/brief.md whole before you start, then follow it")

   It leaves its fixes uncommitted and its own words on the review issue. If a hook refuses, run its correction. **If the review stays refused** — picked up, every correction run, rule 3 still tying it to a row not this epic's — do not work around the hook and start no other agent program: review by hand as "When the review stays refused" in `worker-branches.md` says.

   **Five places the review keeps finding.** Add them to the angle and hold them against the actual review: a new item taking another's doc block; a test that cannot go red on a revert; setup duplicated across paths; comments or docs disagreeing with behavior; and a path newly opening a file it did not open before. The angle does not reach the review command by itself.

   While review runs do not touch, reset, rebase or amend the branch or worktree. Wait for it, stop anything it left running with `TaskStop` and inspect the worktree. Take fixes in a separate `fix:` commit; note handoffs with issue IDs. Merge with `--no-ff`, never squash or rebase: commit subjects identify issues and milestone merge hashes remain stable.

"#,
        ),
        (
            "7-1. Before merging",
            "8. Merge from the root",
            r#"7-1. Before merging, inspect backlog parked mid-epic (`moai -C "<root>" show --type backlog -e <epic>`) and review handoffs. If the epic cannot deliver without one, it is an unfinished member, even if it waits on a decision or a sibling's file. Do not promote an already closed backlog. Unfold only `- issue` lines into the standing epic:

    moai -C "<root>" backlog promote <backlog id> -e <epic> --from -
   Leave reclaimed members in the first column, not deferred and not in this merge: review 7 did not see them. Name them in the `Next:` note (11); the session that closes the epic reviews it again.

7-2. If the epic ran in a milestone, sort handed-on work by the release bar. Bug-level work stays in the epic or another epic in that milestone; work the release can do without goes outside:

    moai -C "<root>" edit <that row> -e none --milestone none
   Both flags matter because the milestone is inherited. Use the existing `#bug` tag and `Regression-of:` test to judge bug-level; do not invent another tag or field.

7-3. If there is a CHANGELOG, check the upcoming release section and add this epic's entry in the worktree before merging. Aim the commit at `git -C "<root>/.worktrees/<epic>"`. Commit all of the epic's entries once after members and review fixes; if a later fix changes what ships, update its entry in that fix, not a second changelog commit. Nothing blocks an empty section.

    git commit -m "docs(changelog): <what this epic changed> (<epic>)" -- CHANGELOG.md

7-4. If there is a wiki (`moai wiki ls`), ask whether a person-facing key, command, flag, file, format or procedure changed. If so follow `moai-wiki` in the worktree and commit there before merging; aim wiki calls at `moai -C "<root>/.worktrees/<epic>"` because bare calls read the root, and both git lines below at `git -C "<root>/.worktrees/<epic>"`. `<wiki dir>` is `dir` in `moai wiki ls --json`. If not, write nothing; nothing checks this. If one rule could have stopped a review finding, follow Lessons in `moai-wiki` in the same commit.

    git add -- <wiki dir>
    git commit -m "docs(wiki): <what changed> (<epic>)" -- <wiki dir>

"#,
        ),
        (
            "4-1. **The tracker you edit is always the root's.**",
            "4-2. **If you test tmux",
            "4-1. **The tracker you edit is always the root's.** Follow the moai block's worktree tracker rule. `<root>` is the message's `Root:` — do not guess it from inside the worktree. Use `moai -C \"<root>\"` to make the target explicit; never set `MOAI_HERE`. Give review subagents the same rule. Put `-e <epic>` on backlog parked mid-epic so 7-1 finds it. If this worktree's `.moai` changed, undo it in the worktree with `git -C \"<root>/.worktrees/<epic>\" checkout -- .moai`; never undo the shared root tracker. If already committed, undo that commit too and park again from the root.\n\n",
        ),
        (
            "4-2. **If you test tmux",
            "4-3. **If you would have to touch",
            // 잔걸음(`4-3.`·`7-1.`…)은 `1.` 이 아닌 표시라 문단을 못 끊는다 — 앞뒤에 빈 줄이 서야 위 걸음에 안 붙는다
            // (`the_worker_steps_follow_the_markdown_list_rules`, 심는 글로도 잰다).
            "4-2. If testing tmux, follow `worker-tmux-tests.md` before starting a test server.\n\n",
        ),
    ] {
        let part = guide_slice(&text, start, end).to_owned();
        text = text.replacen(&part, pointer, 1);
    }
    text.replacen("## The steps", &format!("{}\n\n## The steps", worker_review_brief_section()), 1)
}

// Conditional procedures are kept as exact slices of the canonical text, and the main
// skill points to the file at the step where the condition becomes relevant. The steps
// every path runs are not slices: `worker()` and `supervise()` overwrite them with condensed
// text (moai-mm6m), so the canonical full text no longer matches what is installed there —
// a test that guards one of those steps has to read `super::worker()`/`super::supervise()`.
fn guide_slice<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).expect("guide section start");
    let to = from + text[from..].find(end).expect("guide section end");
    &text[from..to]
}

// The root-dir lines ("Either way, …") and the start-again scan ("A report reaches only the
// name …") run in every round, subagent rounds included, so they stay in `SKILL.md` and are
// not cut into this session-only file (moai-mm6m.u08).
pub fn supervise_sessions() -> String {
    let full = supervise_full();
    format!(
        "{}\n{}\n{}\n{}",
        guide_slice(&full, "## Workers in sessions", "## Before the round"),
        guide_slice(&full, "**A session.**", "Either way, the root checkout"),
        guide_slice(&full, "**A session's report comes back", "**A report reaches only the name"),
        guide_slice(&full, "For a session worker, if the supervisor is in the root", "**5. Check the report")
    )
}
#[cfg(test)]
pub fn supervise_reclaim() -> String {
    let full = supervise_full();
    guide_slice(&full, "**0. Reclaim first", "**1. Pick.**").to_string()
}
#[cfg(test)]
pub fn supervise_planning() -> String {
    let full = supervise_full();
    guide_slice(&full, "**2-2. Unfold", "**3. Send.**").to_string()
}
#[cfg(test)]
pub fn supervise_send() -> String {
    let full = supervise_full();
    guide_slice(&full, "**3. Send.**", "**4. Wait.**").to_string()
}
pub fn supervise() -> String {
    let mut text = supervise_full();
    for (start, end, pointer) in [
        (
            "**Each work has a base branch**",
            "## One round",
            r#"**Each work has a base branch** — read the release from `moai show --milestone` in 1. Outside a live milestone (including shipped or deferred), use the root branch. Inside a live milestone use `milestone/<milestone id>`, even before it starts, when `<milestone>` in 3 says `none`. The worker raises a missing milestone branch in `.worktrees/milestone-<milestone id>` and merges there; the root takes it only at release. Keep that worktree until the release. For stalled work read the release on its epic. Fill `<base branch>` in the message and check in 5; the worker must not infer it from its own worktree.

"#,
        ),
        (
            "**0. Reclaim first",
            "**1. Pick.**",
            r#"**0. Reclaim first — work that lost its place.** Before new backlog, inspect `moai status --json` for `stranded` warnings and `moai show <id>` for `Place` (use `--worktree` for both inside a worktree). Only `none` is reclaimed; `not showing yet` is fresh and `<path> (<branch>)` is active there. A root pickup may show `none` without being abandoned, so ask a busy session or the person what it holds. An epic or issue id in a worktree directory or branch (`<id>` or `worktree-<id>`), or its pickup mark, determines place; sibling snapshots do not. Pickups under an hour old do not show. `broken_worktrees` and sibling-trouble warnings report overlay errors, not stranded work.

A worktree can remain after its session dies and then is not `stranded`. A missing `ListAgents` name does not prove the window ended: a resumed session gets a new name, and an idle one may await its person. Find it by worktree, ask the person which window owns it and hand it on only after they say it ended. Move the old name's sends and refusals to its new name if it returns. When carrying on, send one idle worker before new backlog, using message 3 with `<other work>` filled and these first lines:

    You are handed the stalled work in <epic> — the previous session did not finish it. Read <steps file> and follow its steps from "Carrying on stalled work".
    Read first: moai show <epic> (history and notes) · moai show <member> (the place too — a place stands on work only)

Ask the person before putting work down (`moai mv <id> todo` or `moai defer <id> -m '<why>'`); do not send carried work again until its report is checked.

"#,
        ),
        (
            "Fill in `<id>`, `<title>`, `<steps file>`,",
            "    You are handed backlog <id>",
            r#"Fill every message slot: `<id>`, `<title>`, `<steps file>`, `<root branch>`, `<base branch>`, `<milestone>`, `<due>`, `<model>`, `<difficulty>`, `<why>`, `<effort>`, `<worker kind>`, `<subagent ladder>`, `<writing>`, `<other work>`, `<root>`, `<person>`, and `<subdir>` only for a subdirectory project — with no `subdir` line in 2, leave the `Subdir:` line out. Use the root dir from 2, the branches decided before the round, and this round's `moai writing --json` detail.

`<milestone>` is the living release the backlog stands under in `moai show --milestone`, or `none` if absent, closed, deferred or nothing is running. Never choose a release for it. A stale but well-formed id is accepted and reported as `dangling_milestone`; copy it from the show result. `<due>` is the backlog's `due_on`, else the day the person gives when asked; ask for work with no deadline, never invent one, and use `none` without an answer (including `Person: away`). The epic's deadline bounds members and raises their priority via `moai due apply`.

Copy `<model>`, `<difficulty>`, `<why>` and `<effort>` from 2-1; do not put a single quote in `<why>`. Copy the ladder as `bulk <model> (<effort>) · develop <model> (<effort>) · complex <model> (<effort>)` from this round; `none` for Codex or when the person says workers do the work themselves. Add no other subagent directive. The `Worktree:` line goes unchanged. `<other work>` names sibling worktrees, concurrent sends and the files they hold, or `none`; the worker leaves a needed held file as a member (4-3). `<person>` is `here`, or `away` only when the person says so. Leave `<grade>` and `<vendor>` for the worker's review and close, not in the message.

"#,
        ),
        (
            "## Workers in sessions",
            "## Before the round",
            "## Workers in sessions\n\nWhen using sessions, read `references/supervise-sessions.md` before selecting workers.\n\n",
        ),
        (
            "**A session.**",
            "Either way, the root checkout",
            "**A session.** Read `references/supervise-sessions.md` for session selection and delivery.\n\n",
        ),
        (
            "**A session's report comes back",
            "**A report reaches only the name",
            "For a session report, read `references/supervise-sessions.md` before checking it.\n\n",
        ),
        ("For a session worker, if the supervisor is in the root", "**5. Check the report", ""),
    ] {
        let part = guide_slice(&text, start, end).to_owned();
        text = text.replacen(&part, pointer, 1);
    }
    text
}
pub fn session_map_reference() -> String {
    format!("# Session map\n\n```sh\n{SESSIONS}\n```\n")
}
/// 감독 스킬 곁의 Codex 규약 — `moai-tmux`·`moai-cmux`·`moai-herdr` 의 "Codex workers" 절이 이리로 보낸다. 글 안의 절 이름
/// ("When a worker stalls" 따위)과 붙여 넣는 길은 보낸 스킬의 것이라, 따로 읽혀도 어디의 것인지 머리에 적는다.
pub fn codex_worker_reference() -> String {
    format!(
        "# Codex workers — shared rules\n\n\
         The \"Codex workers\" section of `moai-tmux`, `moai-cmux` or `moai-herdr` sends you here. The sections named below\n\
         (\"When a worker stalls\", \"What never happens\") and the paste path are that skill's; `references/`\n\
         paths are this skill's (`moai-supervise`).\n\n{CODEX_WORKER_RULES}\n"
    )
}
fn terminal_shared(text: String) -> String {
    text.replace(
        &format!("```sh\n{SESSIONS}\n```"),
        "Read `../moai-supervise/references/session-map.md` and run its session map.",
    )
    .replace(
        CODEX_WORKER_RULES,
        "Read `../moai-supervise/references/codex-workers.md` for the shared Codex model and review rules.",
    )
}
pub fn tmux() -> String {
    terminal_shared(tmux_full())
}
pub fn cmux() -> String {
    terminal_shared(cmux_full())
}
pub fn saycode() -> String {
    terminal_shared(saycode_full())
}
pub fn herdr() -> String {
    terminal_shared(herdr_full())
}

/// 스킬의 참고 문서. 부를 때만 읽힌다.
pub fn reference() -> String {
    let backlog = backlog();
    format!(
        r#"# Every command

`moai --help` and `moai <command> --help` are the truth. This file is a summary of
them, so where they differ the help wins.

## Core workflow and contracts

{CHEATSHEET}

{CTL}

## The three forks

{FORKS}

## What to write in an issue

{WRITING}

{DETAIL}

{MARKDOWN}

## The five things the hook actually watches

{rules}

{verbs}

## Before you close the session

{CLOSING}

## When a feature request comes in

1. Look at the epics that already exist with `moai status`. If it may overlap, `moai show -g <keyword>`, and `moai wiki search <keyword>` for what the manual says.
2. Show a plan split the way fork 3 says, once, ask when it is due in the same breath,
   and on a "yes" create it in one go. No answer leaves the deadline empty.
3. Pick it up with `moai mv <id> in_progress`, and move it to `done` when it is finished.
4. Park what you find along the way that is out of scope with `moai backlog add` — if the
   epic promised it, it is not a backlog item even when you cannot do it now (fork 1).
5. Why it was decided goes on the issue with `moai note <id>`. The next session reads
   it with `moai show <id>`.

## Refreshing the guide

When the tool grows and this block goes stale, call `moai init` again. It touches
neither the issues nor the journal; it rewrites this block only. To see only
whether it is stale, `moai init --check` — it writes nothing and answers
`current`, `stale` or `missing`.

## The supervisor and its workers

In Claude Code, `moai skill install` also plants `moai-supervise`. A person calls it in
one window to hand the backlog that have piled up, one at a time, to workers and take
their reports. A worker is a subagent the supervisor raises with Claude Code's `Agent`, on
the model its role calls for — which model each role runs on is the person's, `[models]` in
their user config, and `moai models` shows it. When the person wants to watch the workers'
windows, and for a Codex worker, the workers are the idle sessions of this repository that
`ListAgents` shows instead — nobody registers. Either way the supervisor sends each one its
assignment with a line naming the file of the worker's steps to read, and the worker
reports back. moai carries no messaging, and the moai binary never
launches or drives a session. When the supervisor runs inside tmux, its companion skill
`moai-tmux` lets it clear a worker's pane, paste a message into it, and open new worker
panes — an ordinary interactive `claude` the person sees, opened only after the person says
yes. Inside cmux (0.65.0 or later) `moai-cmux` does the same with cmux's tabs, inside herdr
(0.8.0 or later) `moai-herdr` does the same with herdr's panes, and inside a
Saycode session `moai-saycode` does it through Saycode's `happy agent` and comes first. Each is
planted only where it is chosen: `moai skill install --with moai-tmux` (or `--with moai-cmux`,
`--with moai-herdr`, `--with moai-saycode`) plants it and `--without` takes it out. Nothing runs headless. The supervisor picks, sends and checks; it does not fix and it
does not merge.

## There are two kinds of group

{GROUPS}

## Filters

A comma means "or"; the same flag twice means "and" — except `-a`, where twice
means either one, since a row has one assignee.

    moai show -s todo -t bug          todo and bug
    moai show -s todo,review          todo or review
    moai show -a raven -a joshep      raven's or joshep's
    moai show -e none                 the ones with no epic
    moai show --deferred              only what is deferred
    moai show --stale 7               stuck in the current column for more than seven days
    moai show --tree                  epic → issue → child

## Seeing the worktrees together

When agents each take a git worktree, this worktree's board knows nothing of what
was picked up and moved beside it. Add `--worktree` to `status`, `ready` or `show`
and the sibling worktrees' issues are overlaid. The explorer (`moai tui`) opens with
them overlaid and `SPC v w` turns it off and on.

    moai ready --worktree             work picked up beside you drops out and stands under "held"
    moai status --worktree            the board header says "⎇ <worktrees> overlaid"
    moai show --worktree --json       only rows from beside you carry a "branch" key

For the same id, the row that changed its place in the plan last wins — the later
column move (`status_since`) or defer / undefer (`planned_at`); on a tie the later
`updated_at`; on a tie again the row on the current branch. So a field-only edit does
not undo a pick-up made beside you, and a later defer made beside you is not hidden
behind a column you picked up here first.
A row `rm`-ed here does not come back as the sibling's row — if it existed at the
point they split (`git merge-base`), it is read as deleted here. A row picked up or
changed beside you after that does stand.
A memo (`moai note`) does not change the snapshot, so it does not count as a change —
a row that only got a memo beside you stays hidden, and that memo surfaces from the
journal when the branches are merged.
A row that is not on the current branch carries `⎇ <branch>` before its title.
**They are overlaid for showing only** — no file changes.

**Writes go to the root's tracker.** A `moai` called inside a linked worktree reads
and writes the main checkout's `.moai` — editing the worktree's snapshot makes that
file conflict on the merge, and then the only way out is outside the tool. One line
says where it wrote. To edit that worktree's tracker on purpose, pass `MOAI_HERE=1` —
that is the place that builds a state where the sibling snapshots have diverged.

## Contested pick-up — `--from <column>` on `mv` and `defer`

When several sessions share one `.moai`, a session beside you picks up the same row
between your `ready` and your `mv`. `--from <column>` moves it **only while the
column you saw still holds** — it is re-read inside the lock, so a row that changed
in between is not touched. Without it nothing is blocked, as before.

In shell, as one turn of a loop that takes the next row each time round, it is this —
`col` is the column of that row as `ready` gave it, and `moved` says whether you got it.

```sh
row=$(moai ready --json | jq -c '.ready[0]')
id=$(jq -r '.id' <<<"$row")
col=$(jq -r '.status' <<<"$row")
claim=$(moai mv "$id" in_progress --json --from "$col") || {{
  [ -n "$claim" ] || exit 1          # empty stdout is a failure, not a lost contest
  continue                           # lost — on to the next
}}
[ "$(jq '.moved | length' <<<"$claim")" -gt 0 ] || continue
```

- **Pass one id at a time.** Several at once mix the rows you won and the rows you
  lost into **one exit code** — the won rows have already moved while the caller
  believes it picked up nothing
- A lost row stands as one line on stderr (`moai: <id> already stands <column> — not moved`)
  and as `stale: [{{"id":…,"status":<the column it stands in>}}]` under `--json`. The
  `already <column>` on stdout is **a different thing** — that row was already in the column
  you asked for, and the exit code is 0. Both lines come out of the language bundle, so they
  read in whatever language the screen is set to — tell the two apart by the exit code and
  by `--json`, never by the words
- **Not every non-zero code means "lost".** No identity, the lock being held, a
  mistyped column and a broken row all come back with the same code. Losing a contest
  puts the row on stdout; a failure puts `{{"code":…}}` on stderr and leaves stdout
  empty — read a failure as "someone else took it" and the same row comes round again
  and stops with the wrong reason
- **`--from` matching is not the same as picking up.** In a setup where the first
  column is also the working column, the column matches, nothing moves, and it exits 0
  with `already` — look at `moved` as well
- **`--from` cannot be used on a group (epic, milestone)** — it is refused
  (`bad_status`). A group's column is read from its members while the write goes to the
  column on the row itself (`deferred_at` for a defer), so the axis you measure and the
  axis you write diverge and **both** contestants win. A guard that pretends to bite is
  worse than no guard — pick up a member, or give up on the group with `moai defer` and
  no `--from`
- `defer`'s `--from` also looks at the **column**. A defer does not change the column,
  so it filters out a row whose column moved because it was picked up beside you, but a
  contest where **both sides defer** is not decided by it
- `--from` takes **a column it knows, or a column some row actually stands in**. A name
  nobody stands in is refused (`bad_status`) — read a typo as "it did not match" and it
  does nothing while returning a code, and the caller cannot read why. What the refusal
  is aimed at is the typo, not staleness, so after you rename a column in `config` a row
  still standing in the old name can be picked up by that old name

## Creating in one go

A `#` line is an epic; a `-` line is an issue of the epic just above it. `[pN]` and
`#tag` are optional. If a title starts with `[` or ends with `#word`, write it as
`\[` / `\#` (`- \[WIP] issue \#12`).

```sh
moai add --from - <<'PLAN'
# Storage layer
- [p1] write atomically #enhancement
- recover a truncated line #bug
PLAN
```

`--dry-run` keeps a heredoc typo from creating six of the wrong things. It also says
which epic a `--body` would land on, and refuses a body the write would refuse.

`--body` says why these issues are one bundle. It goes onto the first epic the plan
creates, which is where `moai show <epic>` reads it from. `--body <text>` takes the
text itself — a file path there becomes the body as written — `--body -` reads
stdin, and only `--from <file>` reads a file, so a file goes in as the body with
`--body - < <file>`. `--body -` and `--from -` cannot both read stdin: put the plan
in a file and stream the body, or keep the plan on stdin and pass the body as text.
`moai add --from plan.md --body -` and `moai add --from - --body '<text>'` both work.

Keep a plan you repeat in a file and fill `{{{{name}}}}` with `--var name=value` (the
name takes letters, digits, `_` and `-`, no spaces). By convention it lives in the
repository at `.moai/templates/<name>.md` and is called with `--from <path>`.
Every variable is required — a name you did not fill, an empty value, a value with a
newline in it, a name not in the plan, and the same name twice are all refused and
create nothing. The value becomes the title text exactly as written, so put variables
in title positions only (in a tag or priority position it is refused). To put a literal
`{{{{` in a template title, write `\{{{{`. A backslash immediately before `{{{{` is counted
in pairs — for a literal backslash followed by a variable, write `\\{{{{name}}}}`
(`C:\\{{{{dir}}}}`). `backlog promote --from` takes the same `--var`.

    moai add --from .moai/templates/release.md --var version=1.2 --dry-run

## Several projects

{PROJECTS}

## The language on screen

{LANGUAGE}

## Checking for a new release

{UPDATES}

## Unfolding a parked thought

{backlog}

## Deferring

{DEFERRING}

## People

{PEOPLE}

## What to write in an issue — an example

{WRITING_EXAMPLE}

## Name the id in the commit

{COMMITS}

## When the issue file has to be merged

{MERGE_DRIVER}

## Move old closed work into archive files

{ARCHIVE_STORAGE}

## Name the AI that did the work

{WORK}

## Statistics

{STATS}

## The wiki

{WIKI}

## How to find what a review said

The full review text stays in a file. The notice that it finished carries a
`task-id`, and that is the file name.

    ~/.claude/projects/<project>/<session>/subagents/agent-<task-id>.jsonl

The full text is the **`message` of the last `SubagentHandback` call**. Only when
there is no such call is it the **last `text` block**.

```sh
python3 -c "
import json,sys
sys.stdout.reconfigure(encoding='utf-8')
b=[c for l in open(sys.argv[1], encoding='utf-8')
   for c in json.loads(l).get('message',{{}}).get('content') or []
   if isinstance(c, dict)]
h=[(c.get('input') or {{}}).get('message') or '' for c in b
   if c.get('type') == 'tool_use' and c.get('name') == 'SubagentHandback']
t=[c['text'] for c in b if c.get('type') == 'text']
print(h[-1] if h else t[-1] if t else '')" <that file> | moai note <review id> -b -
```

**Where the report was handed back, the last `text` block is not the review text.**
A subagent that handed its report over through that call writes one more closing line
after it, something like "report sent" — take the last `text` only and a 200-byte
closing line stands in as the review text, and the size check measures that instead.
It goes wrong quietly, so the one-liner above looks at the handed-back report first.

**Do not simply take the last line.** One turn's blocks are written line by line with
thinking and tool calls mixed in, so the last line is sometimes not text at all. Then
an empty text is passed on and `moai note` stops, saying the memo is empty. It stops loudly with a
non-zero exit code, so nothing is lost — but do not match on the words: that line is screen text
and comes out in whatever language the screen speaks. Getting it right the first time is better.

**Do not keep the summary and throw the original away.** A summary is your own call;
the original is what the reviewer said. A call can be made again; a discarded original
cannot be recovered.

**Shorten it only when it overflows.** One write takes up to 64KB, so `moai note`
refuses text larger than that.
{REVIEW_OVER_LIMIT}.
Saying it is a summary keeps the next person from reading it as the reviewer's words,
and the `agent-<task-id>` on the first line is the file name above, so the way back to
the original stays open. **Do not split it across several notes** — the journal only
appends, so a split stays forever, and the way the person chose is the summary (moai-b8aj).
Fences and indentation are left alone because a `model:` line copied over, standing at
the beginning of a line, puts work nobody did into `work`.

## The hook

    moai hook <event>    An agent's hooks call this. A person never runs it by hand

The hooks `moai skill install` plants are what call it — Claude's plugin, Codex's
`.codex/hooks.json` and Antigravity's `.agents/hooks.json`, each with its `--dialect`.
Whatever goes wrong the exit code is 0 — a noisy hook gets turned off, and a rule that
is off is no rule.

**It may be called from inside a git hook.** git hooks and a linked worktree's
`rebase -x` export the `GIT_DIR` family, and those beat `git -C <path>`, but moai
strips those variables before it starts git. So which **repository** is read is decided
by `-C` or by the search for `.moai` — a `moai -C B` called from repository A's hook
reads only B's history for the commit column and for `--worktree`.

**The person comes from B too.** A value a hook inherits because the caller ran
`git -c user.name=…` is stripped as well — carry that through a `-C` write into
someone else's project and their name stays in B's journal forever. So a name that
exists only in A's repository config is no longer read: with no name in B and none
globally, the write cannot find a person and stops, and stopping inside a hook fails
that commit. In that spot, pin it with `--user "Name (email)"` or `MOAI_ACTOR`.

**It is the same whichever directory you call it from.** Both the person and the
commit column are read from that tracker's `.moai` root — even with another repository
nested inside the project (a submodule, `vendor`), a `moai` called in there does not
write that repository's name.
"#,
        rules = rules(),
        verbs = verbs_section()
    )
}

/// Claude Code planning skill (moai-ns7a).
pub fn plan() -> String {
    format!(
        r#"---
name: moai-plan
description: Plan a request, split an epic, or unfold a backlog with the planning model. Use for "plan this", "계획 세워", and "에픽으로 나눠".
---

# moai-plan

The host interviews the person, then a planning subagent drafts a grounded plan. The moai CLI never launches an agent.

1. Read `moai models --json` and `moai writing --json`. Compare the `plan` identifier case-insensitively: a name containing `fable` qualifies; a name containing `opus` qualifies only when `effort_plan` is `xhigh` or `max`. All other names fail. On failure stop before interviewing or creating anything; print one line naming the keys to change (`plan` and, when needed, `effort_plan`), recommending `fable` or `opus` with `effort_plan = "xhigh"`. Identify the source from `written`, then `repo`, else default; the user config overrides repository recommendations. Never substitute a model automatically.
2. Inspect the repository, tracker and wiki for what can be learned without asking. Use `AskUserQuestion` to complete the interview: goal and done state, scope and exclusions, acceptance, protected areas and settled design, milestone (including explicit consent to join a running release or a new version), deadline and start, priority, review focus and risks. Ask follow-ups until decisions are settled. Never invent a start or deadline. No answer means no deadline.
3. Create a unique task directory with `mktemp -d "<scratchpad>/plan.XXXXXXXX"` before an epic exists. Save the interview, including the person's answers verbatim, as `<plan dir>/interview.md`. Pass the absolute plan directory and interview path, root and `Writing:` detail to the subagent. Keep all drafts and combined bodies there, even after an epic is created; do not reuse the directory for another plan. Call `Agent(subagent_type: "general-purpose", model: <plan>, effort: <effort_plan>, description: "draft plan", prompt: <draft brief>)` with this brief. If `Agent` refuses the `plan` name (it takes only the names it can raise a subagent on), stop and tell the person which key to change, as in 1 — never substitute another model:

{brief}

4. Present the epic and member titles, difficulty and any `gap:` lines once. If gaps remain, ask only about those and resume the same `agentId` with the answers; the subagent never asks the person. Have that same subagent rewrite the plan and bodies to reflect the answers, removing superseded designs from the active text and collecting what was removed and why briefly in one history section at the end of the epic body. Keep drafts of removed members for the backlog: the subagent returns each as `removed: <title>; body: <absolute file>`. Present the revised plan and obtain approval before writing the tracker. The person decides whether to attach a running milestone; omit `--milestone` without explicit consent. Encode dates in the plan or use `--due` and `--start` only as answered.
5. After approval, park removed member drafts in the backlog. For each `removed:` line, pass its exact title as one argument and stream its body file with `-b -`; quote both for the shell, including any single quotes in the title. The host registers new work with `moai add --from <plan file> --body -` (stream the epic body), adding `--milestone <id>` only when approved. If the person approved a new milestone, create it after approval with `moai milestone add`, using only the agreed version and dates, then attach it. For a backlog use `moai backlog promote <id> --from <plan file>`; preserve its inherited milestone and body: combine the carried body and approved epic details into a scratch file, then replace the body with `moai edit <epic> -b - < <combined file>`. Apply an explicitly approved milestone and dates to the epic; do not override an inherited milestone without that approval. Map returned member IDs to titles and apply each body with `moai edit <member> -b - < <body file>`. Record `model: anthropic/<Model ran> (<highest difficulty> — plan: interview and detailed plan)` on the epic, using the actual model name without repeating the vendor. Do not pick up the work.
"#,
        brief = indent(&plan_brief_draft(), "    ")
    )
}

/// 셋째 스킬 `moai-wiki` 의 SKILL.md — 저장소의 매뉴얼(위키)을 개발 진척에 맞춰 고치는 걸음이다
/// (moai-bl3x, 사용자 결정 2026-10-04).
///
/// **부르는 자리가 둘이다.** 일꾼이 에픽 끝(브리프 7-4)에서 그 에픽이 사람의 쓰임을 바꿨는지 묻고
/// 고치는 것이 주된 길이고, 사람이 부르면 지난 릴리스 뒤 닫힌 에픽과 에픽 밖 이슈를 훑는다. 브리프의 7-4 는 짧게
/// 두고 본문은 여기 둔다 — 브리프는 일꾼이 매 바퀴 통째로 읽는 글이라 한 줄이 일꾼 수만큼 값을 낸다.
///
/// **아무것도 막지 않는다.** 페이지가 안 고쳐졌다고 붉어지는 자리를 만들면 그것이 게이트고, 글이
/// 릴리스를 세운다. 그래서 "하지 않는 것" 에 게이트를 첫 줄로 적는다.
///
/// **`--json` 의 키 이름은 위키 저장 에픽(moai-ihu4)이 정한 모양이다.** 그쪽이 키를 바꾸면 이 글이
/// 없는 키를 가르친다 — `the_wiki_skill_names_the_wiki_commands` 가 이 글이 대는 키를 그 목록과 견주고,
/// **그 목록은 실제 출력에 묶여 있다**(moai-ihu4.l2e): `the_wiki_skill_teaches_the_keys_the_wiki_prints` 가
/// 명령과 같은 자(`cmd::wiki::listed_json`·`page_json`)로 지은 `--json` 에서 키와 `kind` 값을 읽어 두 쪽을 견준다.
/// 명령이 키를 바꾸거나 더하면 거기서 붉어진다.
///
/// 발동어는 [`skill`] 과 같은 까닭으로 두 말을 함께 싣는다.
pub fn wiki() -> String {
    let [one, two, ..] = RULES;
    let commit = indent(WIKI_COMMIT, "       ");
    // 새 파일 이름의 자는 `moai wiki learn` 이 재는 자와 한 글이다 — 스킬이 가르친 이름을 명령이 거절하지 않게.
    let slug_rule = crate::wiki::learn::SLUG_RULE;
    format!(
        r#"---
name: moai-wiki
description: Use when the repository's manual (its wiki) has to catch up with what the work changed — at the end of an epic, or when a person asks. "update the wiki", "write the manual", "document this", "record a lesson", "위키 갱신", "매뉴얼 써", "문서화해 줘", "wiki 정리", "교훈 남겨", "실수 기록". The pages are markdown files in the repository, listed by `moai wiki ls`; nothing checks them.
---

# moai-wiki — keep the manual in step with the work

The wiki is the repository's manual: markdown pages committed beside the code. It
follows the work — **when an epic changes what a person does, the page that teaches
it changes in the same merge.** Nothing checks this and nothing is blocked. An epic
that changed nothing a person does writes nothing.

## What the wiki is

    moai wiki ls                           the pages: slug and title, and what does not resolve
    moai wiki ls --json                    the same with each page's path, for a machine
    moai wiki show <slug>                  one page, and the pages that link to it
    moai wiki search <words>               the sections that hold those words, best first (`--json`)

- **One directory.** `dir` in `moai wiki ls --json` names it — `docs` unless
  `wiki_dir` in `.moai/config.toml` says otherwise — relative to the checkout, and
  `dir_abs` is the same directory as an absolute path in this checkout (absent for
  `outside`, and where that path is not UTF-8). When it cannot be read, `error`
  stands in place of `pages`, and its `kind` says why: `no_dir` is a repository with
  no wiki yet, `outside` and `not_a_dir` are a `wiki_dir` pointing where moai will
  not read — fix the key, not the pages — and `failed` is the disk refusing to open it
- **One page is one `.md` file** — `path` in the list. Its `slug` is that path below
  `dir` without `.md`. Name a new file in {slug_rule}
  (`merge-driver.md`) so its slug reads the same on every machine. `README.md` or
  `index.md` at the top of `dir` is the home page
- **One `# Title` line opens the page.** It is the `title` the list shows; without it
  the file name stands in
- **Pages link with plain relative links** — `[the explorer](explorer.md)`. Not
  `[[wiki links]]`: GitHub does not draw them, and one link with two spellings is one
  vocabulary too many
- **A link can land on a heading** — `[epic](glossary.md#epic)`, or `[above](#epic)`
  on the same page. The part after `#` is the heading's anchor as GitHub makes it:
  lowercase, punctuation dropped, each space a `-` (`## The --json contract` is
  `#the---json-contract`), and a repeated heading `-1`, `-2`. The same link lands on
  that heading on GitHub and in the explorer's wiki window. Link to the heading that
  says it, not to the top of a long page
- **An issue is named by its bare id**, as a whole word — not a link. moai finds it
  in prose and in inline code; an id inside a fenced or indented code block is read
  as an example and is not counted
- **The pages ride the branch.** Unlike `.moai/`, nothing moves them to the main
  checkout: a page written in a worktree stands in that worktree and is merged with
  the code, by git's own 3-way merge

Every row under `pages` also says what to fix: `issues` (each `id`, and `exists`
false for an id that names no issue), `links` (the links to other pages — each `text`,
`to` as the slug it lands on, and `resolved` false when no such page stands; a link
with a `#` also carries `anchor`, the part after it, and `anchor_resolved` false when
that page has no such heading — absent when the page could not be read, so nobody can
tell — and a same-page `#anchor` stands with `to` naming its own page) and
`conflict` (true while merge conflict markers stand in the page). `linked_from` turns
`links` around: the slugs of the pages that link to this one, in list order, `[]` when
none does. A page other than the home page that nothing links to is found only through
the list — link it from the page that should lead there. Judge that from
`moai wiki ls --json`, not from one page: a page that could not be read links nowhere,
and only the list shows it, with its `error`. `moai wiki show <slug> --json` says when
its own count may be short — `linked_from_partial` stands `true` when some other page
could not be read or the walk left a spot out, and is absent when every page was
counted. A page that could
not be read still stands in the list, under its file name, with an `error` of its own
whose `kind` says why — `too_large`, `refused` or `failed`. What the walk had to
leave out stands under `skipped`, each with its `path` and a `kind` — `dir_link` (a
link to a directory, not followed), `not_utf8` (a file name that cannot be a slug) or
`unreadable` (a directory it could not open or list to the end, or a name whose kind it
could not read); with nothing left out the key is absent,
and with it the exit code is non-zero although `pages` is whole. Branch on `kind`, not
on the words beside it. Look at all of these after you write.

## Two kinds of page

- **Reference — generated.** A page whose first paragraph says it is generated and
  not to be edited by hand ("Generated from … Do not edit by hand") is written by
  the generator that paragraph names. Never edit it: when its source changed, run
  the generator and commit what it wrote
- **Guides — written by hand.** A guide teaches what a person does: what they came
  to do, the steps in order, why, and what goes wrong. **Do not copy `--help` into
  a guide** — name the command and say when to reach for it. The help is the truth
  for flags, and a copy goes stale the day a flag changes

## At the end of an epic

Most pages are written here — the window that did the epic is the only one that knows
what changed and why. It runs on that epic's branch — in its worktree, where it has
one — after the review and the CHANGELOG line and before the merge.

1. Read four things: `moai show <epic> --json` (the body and the notes say why it was
   decided), the CHANGELOG line the epic wrote if the repository keeps one, the
   `--help` of each command the epic touched, and `moai wiki ls --json`
2. Ask once: **did this epic change what a person does** —
   {CHANGED_USE}. A refactor
   inside, or a fix that left the behaviour as it was, changed nothing a person
   does. If nothing changed, stop — write nothing
3. Change the page that teaches it — find it in `moai wiki ls`, or grep `dir` for the
   command or the key. If no page covers it, write one from the template below. A
   page ends with one `Decided in:` line naming the epics whose decisions it carries;
   put this epic's id on it
4. Commit on that branch, before the merge — the pages then ride the same merge, and
   the merge diff is where they get read

{commit}

   `<wiki dir>` is `dir` from `moai wiki ls --json`. **Do not skip the `add`**: with a
   path, `git commit` leaves out a file git does not know yet, so a new page stays
   behind without a word
5. Name the pages you changed in your report, or say that none changed

## Lessons

A lesson is a mistake written down so the next window does not make it. It is a wiki
page of its own, `lessons/<slug>.md` below `dir`, one lesson to a file — so lessons
written on two branches never meet in the same lines. There is no index page: the list
is `moai wiki ls`, the search is `moai wiki search`. `moai show <id>`
puts the lessons that bear on a row under its `Wiki` block (`lessons` in `wiki`, and
`lesson: true` on a search hit); read them when you pick the row up.

**Write one when**, and only when:

- a review finding was one a single rule would have stopped
- a person corrected you — so they never have to say it twice
- the same hook refusal caught you twice
- a test failed because of a premise that was wrong

**Search first**: `moai wiki search '<a word of the mistake>'`. If the lesson stands
already, write nothing new — it was met again, and that goes on the issue, not the page:

    moai note <id> 'Lesson: lessons/<slug>'

If none stands, write it. The same call makes the page and then puts the note on the
issue:

    moai wiki learn 'End a check on the step that must pass' --issue <id> -b - <<'LESSON'
    ## What happened
    ...
    ## Why
    ...
    ## Do this instead
    ...
    LESSON

- The title is one line, as an instruction. The body must hold `## Do this instead` —
  it is the part the next window reads. `## What happened` and `## Why` are worth a
  few lines. Do not tell it as a narrative: a list, as in an issue body
- `--slug` names the file in {slug_rule} when the title is not ASCII; `--issue`
  names the row it came from — pass it every time: without it the note goes to the one row
  held under your name, and sessions sharing one git identity hold each other's rows. `--dry-run` shows
  the page first
- Nothing is committed. The page rides the branch like any other: commit it with the
  same `docs(wiki):` commit as the end of an epic, `add` first
- A page already standing is never overwritten. Edit the file if it is wrong

**Do not write**:

- a failure that was the machine's — a binary that was not installed, credentials that
  were missing
- a flat "this tool does not work" — a negative claim goes stale the day the tool is fixed
- a transient error that a retry cleared
- a story tied to one PR or one error string
- logs or code pasted whole
- what CLAUDE.md, AGENTS or the wiki already say

**The page is never marked when a lesson is met again** — the note on the issue is the
mark, so two branches never edit one line. How often a lesson stood is read from those
notes: `seen_count` on each page of `moai wiki ls --json` (`0` for a lesson nobody has
noted), and `seen` on `moai wiki show lessons/<slug> --json` — one entry per issue,
newest first, each with the issue's `id` and the day (`at`) and person (`by`) of its
latest `Lesson:` note.

## When a person asks you to sweep

A person calls this skill to catch the wiki up — before a release, or after work
merged without touching it.

1. Find when the last release went out — `git tag --sort=-creatordate` lists the tags
   newest first; take the newest release tag, and `git log -1 --format=%cs <tag>`
   gives its day. Not `git describe`: it sees only the tags this branch can reach,
   and a release tagged on another branch (a `main` that only releases merge into)
   is not one of them. With no tag, ask the person how far back to go
2. List the epics closed since the day before that, and the issues closed outside any
   epic — `%cs` is the day on the tag's own clock and `--done` reads yours, so a day
   earlier keeps what closed in between; one row too many is only one more to ask about

       moai show --type epic --done '<day>..' --json
       moai show --type issue -e none --done '<day>..' --json

3. Ask each of them the question from the end of an epic (step 2 there), against
   the pages `moai wiki ls --json` lists, and gather what to change — one line each:
   the page, what changes in it, which epic or issue
4. **Show the person that list once** and wait for a yes. They may cut it
5. Pick the work up before you write — the pages are files in the repository, so
   the hook counts them as a change, by rule 2:
   "{two}"

       moai add 'wiki: <what>' -t docs
       moai mv <id> in_progress

   If you still hold other work, the hook refuses that `add`, by rule 1:
   "{one}". The sweep is not part of that work, so
   finish it first or ask the person
6. Write the pages where this repository does its work — in a worktree if it uses
   them — commit with `docs(wiki): <what> (<id>)`, a `git add` first as in step 4 of
   the end of an epic, and move the issue to `done`
7. Sweep the lessons too. `moai wiki ls --json` gives each `lessons/…` page a `seen_count`;
   read the pages with `moai wiki show <slug> --json` (`seen`). Then
   - merge two lessons that say one thing into one page, and remove the other. A note that
     names the removed slug stays as it is — it is history
   - take out a lesson the code now prevents: the mistake can no longer be made
   - a lesson with a `seen_count` over three has outgrown a page. **Ask the person**
     whether it becomes a rule — in CLAUDE.md, in the AGENTS block, a hook or a test.
     Promoting it is the person's decision, never yours

## Markdown for pages

{MARKDOWN}

## A new page

```markdown
# <Title — what the reader came to do>

<One paragraph: what this page is for and when to reach for it.>

## <A task>

<The steps in order. Each command in a code span, with what it is for — not its flags.>

## When it goes wrong

<What the reader sees, and what to do about it.>

Decided in: <epic>
```

## What this skill does not do

- **No gate.** Nothing checks that a page was written, and no warning stands for a
  stale one. Do not add a check — a check here is a gate, and a release does not
  wait on prose
- **No page per epic.** Pages follow what a person does, not the order things were
  built in. The history is the tracker and the CHANGELOG
- **No to-do list in the wiki.** Work not done goes into the tracker — `moai add`, or
  `moai backlog add` for later
- **No token counts.** What did the work and what it cost is a note on the issue,
  never a page — and never an estimate
"#
    )
}

/// 둘째 스킬 `moai-supervise` 의 SKILL.md. 같은 저장소에서 놀고 있는 세션에 backlog 를 하나씩 나눠 주고 보고를 받는
/// 감독의 걸음이다 (moai-hxma).
///
/// **Claude Code 에만 심는다**(2026-10-06 사용자 결정, moai-obxm). moai 는 세션 사이의 통신을 안 든다 — 우편함
/// (`moai send`·`moai inbox`)과 출석(`moai hello`·`moai agents`)을 걷었다(moai-5uwh). 감독과 일꾼은 그 벤더의 제 수단으로
/// 말하는데, 그것이 알려진 것은 Claude Code 의 `ListAgents`·`SendMessage` 뿐이다. Codex·Antigravity 에는 같은 수단이
/// 알려지지 않아 감독 스킬을 안 심는다([`crate::skill::Skill::claude_only`]).
///
/// **일꾼은 기본이 서브에이전트다**(2026-10-12 사용자 결정, moai-9tqo). 서브에이전트마다 모델과 effort 를 고를 수
/// 있어, 일의 역할이 부르는 모델로 돈다 — 세션은 창이 열린 모델로 돈다. 역할의 모델은 사람마다 달라 사용자 설정의
/// `[models]` 에 두고 바퀴마다 `moai models --json` 으로 읽는다 — 글에는 기본값이 예로만 선다(`models_defaults`).
/// **세션 길은 걷지 않았다** — 사람이 창을 보고 싶을 때와 Codex 일꾼(moai-uzhx, 세션만 된다)이 그 길이고, `moai-tmux`·
/// `moai-cmux`·`moai-saycode`·`moai-recover` 가 그 위에 서 있다. 그래서 그 글은 "Workers in sessions" 절로 옮겨 그대로 둔다.
/// 서브에이전트의 사실(이름 인자가 없어 주소가 agentId 다, 물음이 없다, `/model` 이 없다, 보고는 끝난 알림이다)은
/// moai-9tqo.fxp 가 쟀다.
///
/// **세션 길의 일꾼은 이 저장소의 놀고 있는 세션 전부다** — 감독 자신만 뺀다. 등록도, 사람에게 어느 창인지 묻기도 없다.
/// 출석부를 따로 두면 그것이 `ListAgents` 와 어긋나는 둘째 진실이 된다.
///
/// **일꾼의 걸음은 파일이고, 메시지는 그것을 읽으라고만 한다**([`worker`], 이 스킬의 `references/worker.md`,
/// 2026-10-07 사용자 결정, moai-fim6). 일꾼 창도 같은 저장소의 같은 플러그인을 읽어 그 파일이 거기 있다 — 감독은 제
/// 스킬의 기준 디렉터리("Base directory for this skill")에 `/references/worker.md` 를 붙인 절대 경로를 적는다.
/// Claude Code 는 디렉터리 마켓플레이스의 플러그인을 **그 자리에서** 읽는다 — 제 캐시의 사본에는
/// `references/worker.md` 가 없으니 그 사본을 읽는다고 보고 경로를 짓지 않는다. 그래도 `.claude/moai-plugin` 을 박지
/// 않는 것은 그 자리가 설치 범위와 저장소에 따라 달라서다 — 스킬이 읽힌 자리는 Claude Code 가 알린 그 디렉터리
/// 하나다. 글 전부를 붙여
/// 보내던 판은 32KB 를 보낼 때마다 손으로 옮겨 출력 토큰 8~10k 가 들었고, 줄이거나 바꿔 옮긴 글을 아무것도 못 잡았다.
/// `@path` 는 아무것도 안 붙이므로 경로는 일꾼이 `Read` 로 연다.
///
/// **tmux 밖에서는 창을 비우는 것이 사람의 몫이다.** tmux 칸에 `/clear` 를 쳐 넣던 5-1(약 480줄)을 통째로 걷었다 —
/// 일꾼이 보고 끝에 언제 비워도 되는지를 사람에게 한 줄로 말한다(moai-obxm).
///
/// **tmux 안의 감독은 칸을 만진다**(2026-10-10 사용자 결정, moai-u99i). `$TMUX` 가 서 있으면 [`tmux`] 스킬을 읽고,
/// 보고를 확인한 일꾼의 칸을 비우고(5), 닿지 않은 메시지를 칸에 붙이고(3), 멈춘 칸을 한 번 읽고(4), 놀고 있는 일꾼이
/// 없으면 사람에게 물어 새 칸을 연다(2). 옛 5-1 이 초안을 건지느라 480줄이 된 것을 되풀이하지 않으려고, 입력 칸에
/// 무엇이든 있으면 치지 않고 사람에게 말한다 — 그 하나로 둔다. **바이너리는 여전히 아무것도 띄우거나 몰지 않고**,
/// 헤드리스·`-p`·`--dangerously-*`·권한 모드 바꾸기도 없다. 연 칸은 사람이 보고 칠 수 있는 보통의 대화형 `claude` 다.
///
/// **Saycode 안의 감독은 `happy agent` 로 같은 다섯 자리를 한다**(2026-10-10 사용자 결정, moai-l244) — [`saycode`] 스킬이다.
/// tmux 와 함께 서면 Saycode 가 먼저고, tmux 는 Saycode 가 안 대는 일꾼과 칸 이름표에만 쓴다. tmux 와 같은 까닭으로 감독
/// 글에는 `happy agent` 줄을 하나도 안 싣는다 — 명령은 스킬에만 선다.
///
/// **backlog 를 일감으로 바꾸는 길은 `promote` 하나다** (사용자 결정). `moai edit` 에 `--type` 이 없어 제자리에서 못
/// 바꾸는데, 첫 실행의 일꾼은 `add` 로 새 줄을 세우고 backlog 를 손으로 닫았다. 길이 둘이면 일꾼마다 다르게 고르고,
/// `add` 는 집은 것이 있는 세션에서 규칙 1 에 걸린다. `promote` 는 backlog 를 저절로 닫고 출처를 저널에 남긴다.
///
/// **모든 저장소에 심긴다.** 이 저장소의 이슈 id 를 글에 적지 않고, 가지 이름을 박지 않는다 — 감독이 루트
/// 체크아웃의 지금 가지를 읽어 `<root branch>` 에 채운다(사용자 결정, moai-7ljm — 마일스톤 가지 전에는 `<base branch>` 였다). 일꾼이 뜨고 병합하는 곳이 그
/// 체크아웃이라 원격 기본 가지보다 덜 어긋난다. 루트가 detached 면 감독이 보내지 않고, 바퀴 사이에 루트의 가지가
/// 바뀌면 일꾼이 루트 커밋·병합 직전의 대조(`BRANCH_CHECK`)로 멈춘다(moai-gokz).
///
/// **마일스톤 일은 마일스톤 가지에서 뜨고 거기로 병합한다**(2026-10-08 사용자 결정, moai-nvju). 그래서 감독이 읽는
/// 루트의 가지는 `<root branch>` 이고, `<base branch>` 는 일마다 갈린다 — 마일스톤 안의 일은 `milestone/<milestone>`,
/// 밖의 일(`p0` 따위)은 루트의 가지. 병합 확인(5)도 그 일의 `<base branch>` 를 본다 — 마일스톤 일의 병합은 릴리스 전에는
/// 루트의 가지에 없다. `milestone/` 은 가지 이름이 아니라 이 규약의 앞붙이라 `the_brief_names_no_branch` 에 안 걸린다.
fn supervise_full() -> String {
    let message = message();
    let table = difficulty_table();
    let roles = roles_table();
    let defaults = models_defaults();
    let epic_rule = epic_review_rule();
    let plan = indent(&plan_brief(), "    ");
    // 5 의 4-3 멤버 보내기는 `<id>` 를 에픽으로 채운다고 이른다 — 같은 줄을 그 자리 이름으로.
    let plan_first_id = PLAN_FIRST.replace("<epic>", "<id>");
    format!(
        r#"---
name: moai-supervise
description: Use in Claude Code when handing the backlog piled up on one repository, one at a time, to workers — subagents raised on the model each role calls for, or the idle Claude Code sessions of that repository — and taking their reports. Triggers on "supervise", "hand out the backlog", "put the idle sessions to work", "감독해 줘", "backlog 나눠 줘", "놀고 있는 세션에 일 시켜".
---

# moai-supervise — hand backlog out to workers on this repository

The supervisor **picks, sends and checks.** It does not fix code, it does not merge,
and it does not settle design in a worker's place. The workers merge. Overlapping
merges are prevented by splitting the files when the supervisor sends (1), and where
they still collide the worker goes back into its worktree and resolves them.

**A worker is a subagent you raise, by default.** Claude Code's `Agent` raises a subagent
with a model and an effort of its own, so each piece of work runs on the model its role
calls for (2-1) — a session runs on whatever its window was opened with. A worker is a
session of this repository instead in two cases: **the person asked to watch the workers'
windows**, or **the work goes to Codex**. Those are "Workers in sessions", below — that path
stays as it was. The moai binary never launches or drives an agent, and nothing here runs
headless: `Agent` is Claude Code's tool, and this skill is what calls it.

**A Codex worker is never a subagent — it lives in a cmux, tmux or herdr pane: `moai-cmux` /
`moai-tmux`/`moai-herdr`, section "Codex workers".**

**The models are the person's, read once a round.** Which model each role runs on is the
person's own choice, kept in their user config (`[models]`), so it is not written into this
skill — a skill planted at project scope is committed and shared. A repository may recommend
values in a `[models]` table of its `.moai/config.toml`; the person's own keys win over it.
Read it at the start of every round; a value changed mid-round counts from the next one.

    moai models --json      one object: a model per role (plan, develop, complex, review,
                            docs, bulk, codex), review_grade, review_raise, effort, effort_complex, effort_plan,
                            written — the keys the person set — and repo — the keys the
                            repository recommended, read from repo_path; the rest are defaults

How much agents write is the person's too. Read `moai writing --json` (`detail`) with the
models at the start of each round; a change mid-round takes effect in the next one.

When a value has to change, the person changes it — in their user config for a key in `written`
or a default, and over a `repo` key by writing the same key there. The repository's file is
committed and shared: changing it changes the recommendation for everyone, so name it as that.

**One supervisor per repository.** A supervisor waiting for reports reads `idle` in
`ListAgents` like any worker, so a second one sends it backlog, and the two keep separate
books of what was sent — one backlog, or one worker, gets two jobs. Before the first round,
ask the person whether another window here runs `moai-supervise`; if one does, stop. A
session that refuses work because it is a supervisor comes out of the candidates. **You
refuse too:** a message that hands you backlog to work on came from another supervisor — do
nothing of it, reply to its `from` that you are a supervisor, and tell the person.

**The hook reads your subagent workers as you.** A subagent's tool calls carry your session,
so its pick-ups are recorded as yours: the rows it holds are your focus (hook rule 1 reads
them for what you create, too), and when your turn ends the hook's `Stop` holds them —
once a session. Those rows are the worker's: do not move them, do not defer them, do not put
a note on them; just finish the turn.

**When sessions died** — a restart or an OOM kill took the workers or a supervisor down —
and the person asks to bring them back, load `moai-recover`, inside tmux or not. A subagent
worker lives inside your session and ends with it. Its rows stay picked up and its worktree
stays, so 0 does not list them as `stranded` — the place still reads that worktree, and no
window is there to ask about. So when you start again, a `Sent: subagent <agentId>` (1) with no
`report:` after it is work whose worker has ended: hand it on from "Carrying on stalled work"
as 0 does, once the person agrees that the session it ran in is gone.

## Workers in sessions

When the workers are sessions, **moai carries no messaging.** The supervisor and its
workers talk with Claude Code's own tools:

- `ListAgents` lists the live sessions, and subagents too — each row's name, its kind
  (`interactive`, `bg`), whether it is busy or idle, and its tmux pane if it has one
- `SendMessage(to: <name>, message: …)` sends to one session. With `notify_when_idle: true`
  you also get one notice when that session goes idle; leave `message` out and it only
  subscribes
- A reply comes in as a cross-session message. Answer it by copying its `from` as `to`

**Every session here is an interactive one the person can see.** Outside tmux, cmux, herdr and
Saycode the supervisor launches no session; inside one of them it may open a worker pane or
session, only after the person says yes (`moai-tmux`, `moai-cmux`, `moai-herdr` or `moai-saycode`, below).
**A worker is every idle session of this
repository in `ListAgents`, except you** — a row whose name starts with the root
directory's slug and a `-` (2). Nobody registers and nobody is asked which windows count.
The message you send is the whole assignment, and it names the file of the worker's steps,
which the worker reads (3). A Codex worker's assignment also carries the repository's
optional `[supervise] extra_lines` just before `from:` — `moai supervise message` inserts them
(`moai-tmux`, `moai-cmux`, `moai-herdr`).

Five things about the messaging, one line each:

- A session in a different permission mode holds an incoming message for its person's
  approval — a worker that stays idle after you sent may be waiting on that
- `notify_when_idle` answers only for a session on this machine — one reason a worker is a
  session on this machine (2)
- A subagent sends under its parent session's address — a message can come from a session
  that did not write it itself
- `@path` in a message attaches nothing — a file the worker has to read is named by its
  absolute path, and the worker reads it itself (3)
- Never poll `ListAgents` in a loop — the report comes to you (4)

**Inside tmux, load `moai-tmux` too.** When `$TMUX` is set in your shell — and is not cmux's
stand-in (the next paragraph) — the skill `moai-tmux` gives you hands on the workers' panes,
at five points of the round: offer new worker panes when no worker is idle (2), label the
pane you send to and deliver a message `SendMessage` could not (3), read a stalled worker's
pane (4), and clear a reported worker's window before its next work (5). It finds each
worker's pane from its `ListAgents` name, and never types into a box that holds anything.
**Without `$TMUX` nothing of it applies** — every step below goes through messages and the
person, as written, unless you are inside cmux or herdr (the paragraphs below). `moai-tmux` is an optional
skill: it stands only where it was chosen (`moai skill install --with moai-tmux`, or its row in `moai
init`). Inside tmux without it, tell the person that one line plants it, and carry on as if
outside tmux.

**Inside cmux, load `moai-cmux` instead.** When `CMUX_SURFACE_ID` is set in your shell,
`HERDR_ENV` is not `1` and `$TMUX` is not, `moai-cmux` gives you the same hands on the workers' cmux tabs, at the same
five points, and reads the same session map. It needs cmux 0.65.0 or later and says so itself.
**A `$TMUX` that starts with `/tmp/cmux-` is cmux's own stand-in**, not a tmux server —
`cmux claude-teams` sets it for Claude Code's agent teams, and the `tmux` on its `PATH` is cmux
in disguise — so with it you are inside cmux: `moai-cmux`, unless `HERDR_ENV` is `1`, and then it
is `moai-herdr`. When both are set otherwise you run in
tmux inside a cmux tab — what you type goes to tmux, so it is
`moai-tmux`. When `HERDR_ENV` is `1` and `$TMUX` is not set or is that stand-in, you run in herdr, a
cmux tab or a `cmux claude-teams` session included — `moai-herdr`, below. **With neither, nothing of either applies.** `moai-cmux` is optional the same
way (`moai skill install --with moai-cmux`); inside cmux without it, tell the person that one
line plants it, and carry on as if outside cmux.

**Inside herdr, load `moai-herdr`.** When `HERDR_ENV` is `1` in your shell and `$TMUX` is not set or is cmux's stand-in
(`/tmp/cmux-…`), `moai-herdr` gives you the same hands on the workers' herdr panes, at the same five points: it finds a
worker's pane from its session, opens new worker panes (2) once the person says yes, labels a pane as
you send and delivers a message `SendMessage` could not (3), notices a worker that waits on the person (4), and clears a reported window (5).
It also runs a Codex worker in a herdr pane. It needs herdr 0.8.0 or later and says so itself. Inside herdr in a cmux tab you are in herdr,
not cmux. `moai-herdr` is optional the same way (`moai skill install --with moai-herdr`); without it,
tell the person that one line plants it, and carry on as if outside herdr.

**Inside Saycode, load `moai-saycode` too — it comes first.** When `SAYCODE_AGENT_ENV` is `1`
in your shell and Saycode's `whoami` answers ok, the skill `moai-saycode` drives every worker
Saycode lists at the same five points, through Saycode instead of a pane: it opens new worker
sessions (2), sends the work as a prompt and is told when the turn ends (3), reads a stalled
worker's state (4), and clears a reported worker (5). A Saycode session often runs inside tmux, or
inside herdr or cmux; then `moai-tmux`, `moai-herdr` or `moai-cmux` is only for a worker Saycode
does not list, and `moai-tmux`, `moai-herdr` or `moai-cmux` for the pane labels (the person's decision). **When several stand, Saycode comes first,
then tmux, then herdr, then cmux** (a real tmux in a herdr or cmux pane is tmux, above; and a shell in a cmux
tab or a `cmux claude-teams` session with `HERDR_ENV` set is herdr). `moai-saycode`
is optional the same way (`moai skill install --with moai-saycode`); inside Saycode without
it, tell the person that one line plants it.

## Before the round

**Work you send out is always done in a worktree** — even if the repository has no
worktree convention. Several workers share one root checkout, so fixing things in the
root mixes their edits and commits together. Worktrees stand in
`<root>/.worktrees/`, and `moai init` writes that path into the gitignore.

**Read the root branch once, at the start of the round.** Workers commit the tracker in
the root checkout and branch their worktrees from the local branches there, so that
checkout's current branch is the root branch — the remote's default branch may differ from
the root and may be stale. The root checkout is the first entry of `git worktree list`, so
the line below gives the root's branch no matter where in the repository you call it,
inside a worktree included. If nothing comes out, report the error git gave and stop.

```sh
if w=$(git worktree list --porcelain); then b=$(printf '%s\n' "$w" | sed -n '1,/^$/s|^branch refs/heads/||p'); if [ -n "$b" ]; then echo "$b"; else echo "the root is detached" >&2; fi; fi
```

**If the root is detached, do not send.** The worker's tracker commit and its merge
land on a HEAD with no branch, the check (`merge-base`) and `worktree add`
fail, and `branch -d` deletes that work's only reference. Do not read the remote's
default branch instead — the root does not stand on that branch, so it is the same
accident. Ask the person to put the root on a branch, and stop.

Fill the name you read into `<root branch>` in the message you send the worker.

**Each work has a base branch** — the branch its worktree splits from and merges back
into. It is decided per work, by the release the work stands under — the one
`moai show --milestone` lists it under, read in 1:

- **Outside every milestone** — it stands under none, or under one that has shipped or been
  deferred (a `p0` fix, say) — it is the root branch, as it always was
- **Inside a live milestone** it is that milestone's own branch, `milestone/<milestone id>`,
  even while nothing runs yet and `<milestone>` in 3 says `none` — the first epic sent is
  what starts it. Every epic of the milestone merges there, and the root branch takes the
  milestone branch in once, at the release, so what a milestone has not shipped yet does
  not stand on the root branch. The branch is checked out in a long-lived worktree of its
  own, `.worktrees/milestone-<milestone id>`, because the root stays on the root branch. The
  worker handed the milestone's first epic raises it when it is missing (its "The milestone
  branch") — you do not raise it, and you do not remove it; it goes after the release

Fill that into `<base branch>` in the message and in the check of 5. For stalled work (0)
it is the release its epic stands under (`moai show <epic>`). **The worker does not
read either again** — asked inside a worktree, git answers with that worktree's own branch.

## One round

**0. Reclaim first — work that lost its place.** When a session dies the row it picked
up stays `in_progress` and nobody carries it on. Look at this before picking new backlog.

    moai status --json                     the ids of warnings whose kind is "stranded"
                                           (inside a worktree it stands only with `--worktree`)
    moai show <id>                         the `Place` line — one of the three words below
                                           (inside a worktree this too needs `--worktree`)

`stranded` is a row that was picked up while no live worktree holds that work — either
the worktree is gone, or **the work was being done in the root with no worktree**. This
row alone does not tell the two apart: if `ListAgents` shows a `busy` session of this
repository, it may be that one, so ask what it is holding before handing the work on —
a worker with a message, any other window through the person.

The `Place` line (`place` under `--json`) has three values. **Only `none` is handed on.**

    <path> (<branch>)  at        it runs there. Aim at it and carry on
    not showing yet    fresh     just picked up — the gap while the worker raises its worktree. Leave it
    none               lost      it lost its place — only this one is reclaimed

**A place is read from two things only** — the worktree's name (a directory named `<id>`,
or a branch `<id>` or `worktree-<id>`, the row's epic counting too) and the pick-up mark
`moai mv` leaves in the worktree it was typed in. Sibling snapshots are not read for it, so
a broken one never hides a verdict. **One gap remains:** a row picked up in the root and then
carried into a worktree whose name is not its id (an agent's `worktree-agent-<hash>`) has
no mark there and shows `none` while that session may still be at work — the hook reads
the same two things and has the same gap. A worker that follows its steps raises the
worktree under its epic's name, so the name already points at the row.

**The `Trouble in sibling worktrees <n>` on the person's screen is a different matter.**
That one counts every worktree whose snapshot could not be read, and the other problems
met while overlaying too (a snapshot with unparseable rows, a worktree list that could not
be read). It says there is something to fix and leaves `stranded` as it is. Machines see
the broken worktrees by `broken_worktrees` under `status --json` — look at that key when
you are hunting for the worktree to fix.

A row picked up less than an hour ago does not show (that is the gap while a worker
raises its worktree). **A worktree that is still there while the session working in it
died does not show under `stranded`** as long as its name or mark points at the row (the
gap above aside) — it is a worktree in `git worktree list` whose
worker — the session you sent that work to — no longer answers. **A name gone from
`ListAgents` is not an ended session**: the name belongs to the process, so a window resumed
with `claude --resume` comes back under a new name, still in that worktree. A session that
still stands there, idle, has not ended either: its person may be answering it, or it may be
holding your message for approval. Look for the worker by its worktree, not its name — ask
the person which window works in it. Hand its work on
only once the person says that window has ended; until then it is that worker's. When it
comes back under a new name, move what you keep under the old one — the work you sent, a
refusal — to the new name (2).

- When there is such work, hand carrying it on to one idle worker **before any new
  backlog**. Send the message in 3 with its first two lines changed to the two below, and
  the rest filled as 3 says (`<other work>` too — 4-3 points at that line). The steps file
  sends the worker on to the section the first line names, which stands beside it in
  `references/worker-branches.md`

      You are handed the stalled work in <epic> — the previous session did not finish it. Read <steps file> and follow its steps from "Carrying on stalled work".
      Read first: moai show <epic> (history and notes) · moai show <member> (the place too — a place stands on work only)

- **Whether it is carried on or put down is not the supervisor's call.** If it looks like
  work to put down (`moai mv <id> todo`, `moai defer <id> -m '<why>'`), ask the person
- Work handed on to be carried is, like a backlog item, not sent again until its report is checked

**1. Pick.** First raise what a near deadline calls for, once a round — reading never writes, so a
deadline raises nothing until someone runs the verb, and the order `moai ready` gives is
only as fresh as that run. A member follows the earliest deadline above it as well as its
own, so the one an epic carries raises its members

    moai due apply                        raises priority by the deadline each row follows, never lowers

A row it raises to `p0` takes the hotfix slot even outside a running milestone — that is
what the person asked a deadline to do. Then, out of the backlog that have piled up, keep
only the ones that do not collide with what is open right now.

    moai backlog ls                           what has piled up
    moai show -s in_progress,review        what is picked up
    moai show <id>                         what that backlog touches

Look at `git worktree list` too. A backlog item that touches the **same files, the same area**
as a worktree already standing or an epic already picked up comes out of this round —
when two of them change the same place, one waits for the other at the merge. **Compare
the backlog you send in this same round against each other too** — a worker only raises
its worktree after it receives the work, so what you just sent is not in the lists above
yet. Do this count again for every further backlog. An epic left open with only
first-column members (what the worker's 7-1 left behind) shows as `in_progress` but is not
picked up — there is no worktree and no picked-up member, so do not drop backlog over it.

**If a milestone is running, what is inside it comes first.** The line `moai ready` prints
under its list says what is running and how many it held back outside it, and the
`moai status` notice shines on the same thing. Then what you send this round is work
attached to that milestone — a backlog item from outside waits for the next round unless it
should stand as `p0`.
**The tool does not block this** (a pick-up goes straight through), which is why the
place to decide is here. If two milestones are running, both are inside.

**Work is never pulled into a running milestone — the supervisor does not bring an
outside backlog in.** `moai backlog promote` carries over the body and the release the backlog
stands in — the one `moai show --milestone` lists it under, not its own field — so an
backlog parked outside the release unfolds into an epic that stands outside it, and there it
stays. What you send while a release runs is work that already stands in it; a backlog item from
outside waits for the next round, unless it should stand as `p0` or the person attaches
the release themselves. **So `<milestone>` in 3 is the release that backlog already stands
under, never one you picked for it**: the line the plan subagent runs (2-2) — or the worker,
in its step 1, when you send it the backlog — `{MILESTONE_ATTACH}` re-affirms what `promote`
carried and is not a door you open. With
nothing running, and for a backlog item that stands under no release, it is `none`.
The 2026-09-21 round is why both halves are written down: a worker picked up a row outside
the running release, and the person, not the tool, is what caught it. The answer is to
stop sending outside work while a release runs, not to hang the release on it — hanging it
on would make the release grow after it started, and that is the person's call alone.
**The tool refuses none of this**, so this paragraph is the only thing holding it.

**A backlog item you sent comes out of the candidates until its report is checked.** Until the
worker unfolds it, it stays in `moai backlog ls`, and the same backlog goes to a second worker.
So the moment you send it, mark the row you sent — the backlog item, or the epic when the work
is already unfolded. Without it the send lives only in this conversation, and a supervisor
that starts again (4) cannot see it. The note needs no commit of its own — it stands in the
root's file the moment it is written, and the next tracker commit carries it ("The shared root").

    moai note <id> 'Sent: <worker>'

`<worker>` is the session's name, or for a subagent `subagent <agentId>` — its address (2).

**Send only what is yours.** A backlog item or member whose assignee is someone else — or
nobody — is asked about first: ask the person, and send it only on a yes, writing in the
message who said yes so the worker takes it over (`--take`, hook rule 5). `moai ready` sets
such rows apart under `others`.

**2. Raise a worker.** A subagent, unless the person asked to watch the workers' windows or
the work goes to Codex — then a session (below).

**A subagent.** One `Agent` call per backlog:

    Agent(subagent_type: "general-purpose", model: <model>, effort: <effort>, description: "<id>", prompt: <the message of 3>)

`<model>` goes in as the person's table has it, and `Agent` takes only the model names its
`model` parameter lists. **If `Agent` refuses the value**, the table holds a name Claude Code
does not raise a subagent on — tell the person which role and value, and do not swap in a model
of your own choosing: the table is theirs.
It runs in the background, and a notification comes when it ends (4). **How many run side by
side is the person's** — ask once a round (two unless they say otherwise); the ceiling is how
many backlog items do not collide (1). Do not pass `isolation: "worktree"`: the worker raises
its own worktree at `.worktrees/<epic>` from the base branch (its step 3), where this
repository's convention and the hook look for it — an isolated agent's worktree stands
somewhere else, on a branch of its own. **`Agent` takes no name**, so the `agentId` in its
result is the only address to wake that worker again (`SendMessage(to: <agentId>)`, 4) —
keep it in the send mark (1). Your own subagents stand in `ListAgents` under "Subagents";
they are not session workers.

**A session.** Call `ListAgents` once. A worker is a row that

- belongs to this repository. `ListAgents` shows no directory; a session takes its name from
  the directory it was opened in, slugged — lowercased, every run of characters other than
  `a-z` and `0-9` turned into one `-`, cut at 4 words or 40 characters — then `-` and a short
  hex suffix: `moa-issue-bc` for `moa-issue`, `tvshop-updater-ca` for `tvshop_updater`. A row
  whose name does not start with the root's slug and a `-` — renamed, or opened somewhere
  else — is not one. **A name that does start so is still only a candidate**: `api-gateway-1c`
  starts with `api-`, and a session opened in a clone named `moai-web` starts with `moai-`.
  The worker confirms it: the message carries `Root:`, and a session standing in
  another repository refuses the work, so it comes out of the candidates (below)
- is a session a person opened — under "Peer sessions" and `interactive`. Not a subagent,
  yours or another session's (they stand under "Subagents", and a message to one resumes that
  subagent instead), and not a `bg` session
- runs on this machine — a Remote Control or cloud session cannot read the steps file at the
  path you name (3), and sends no idle notice
- reads `idle`
- is not you, and not a supervisor (one per repository, above)
- inside Saycode, is not a session Saycode started — those are counted from Saycode's own list,
  so none is counted twice (`moai-saycode`, "Which session is which worker")

Its name is what you send to. Nobody registers: any idle session a person opened here is a
worker, and the message is the whole assignment.

- **Leave out a worker whose sent work has not had its report checked.** It goes idle
  whenever its turn ends — while it asks its person something, say — and it is still
  holding your work. A resumed window comes back under a new name (0): while a worker you
  sent to is gone from `ListAgents` with its report unchecked, a name you have not sent to
  may be that worker — ask the person before sending to it
- **If no row is left, nobody is free here.** Tell the person, and stop — do not send to a
  session of another repository. Inside Saycode, ask the person first whether to open new
  worker sessions (`moai-saycode`, "No idle worker left"). Otherwise, inside
  tmux, ask the person first whether to open new worker panes
  (`moai-tmux`, "No idle worker left"); inside herdr, whether to open new worker panes
  (`moai-herdr`, "No idle worker left"); inside cmux, whether to open new worker tabs
  (`moai-cmux`, "No idle worker left"). On a no, stop
- **A worker that refused the work comes out of the candidates and is not sent to
  again.** Some sessions take work only from their own person
- **A test agent is no worker.** One raised for a test is opened outside the repository (a
  scratchpad), so its name is not this repository's

Either way, the root checkout and, for a subdirectory project in a monorepo, the path down
to it come from the lines below. The root is where `.moai` stands, so for a monorepo it is the
subdirectory that has `.moai`, and a worktree stands for the whole repository — the worker
has to aim at the same subdirectory inside it (its step 3). The first line is `root dir`;
a `subdir` line stands only when the root is not the top of the repository.

```sh
python3 - "$(git worktree list --porcelain | sed -n 's/^worktree //p' | head -1)" "$(git rev-parse --show-toplevel)" <<'PY'
import os, sys
if not sys.argv[1]:
    sys.exit("call this inside a git repository")
top, here = os.path.realpath(sys.argv[2]), os.path.realpath(os.getcwd())
while here not in (top, os.path.dirname(here)) and not os.path.isdir(os.path.join(here, ".moai")):
    here = os.path.dirname(here)
root = os.path.realpath(os.path.join(sys.argv[1], os.path.relpath(here, top)))
print("root dir", root)
if os.path.relpath(here, top) != ".":
    print("subdir", os.path.relpath(here, top))
unsafe = ['"', '$', chr(96)] + ([] if os.sep == chr(92) else [chr(92)])
if any(c in root for c in unsafe) or chr(92) * 2 in root or root.endswith(chr(92)):
    print("unquotable root", root)
PY
```

{PATH_QUOTES}

If `unquotable root` is printed, stop this round and tell the person that path. Send no
assignment with that `Root:`; the person handles its quoting.

**2-1. Pick the role, then read its model.** Each backlog goes to one role, and that role's
model and effort come from the `moai models --json` you read at the start of the round.

{roles}

{defaults}

Development is split by one word of difficulty — `develop` or `complex`. The same rubric
decides, member by member, whether the epic-end review is raised a step when `review_raise`
allows it (the worker's 7). Keep
two axes and the message carries two sets of judgement, and on the day they differ the cheap
model takes the write path.

{table}

A backlog that only touches the wiki or the CHANGELOG is `docs`; sorting, summing up, or the
same mechanical fix many times is `bulk`. **If the planner wrote `Model:` and `Effort:` lines
in the issue body, read the model there as the role whose default it is** — the person's table
still decides which model that role runs on. `<effort>` is `effort_complex` for `complex` and
`effort` for the other worker roles; `effort_plan` goes only to the `plan` subagent (2-2).
The Codex worker's role is `codex`, and its sections say how it is sent.

The epic-end review is that epic's only review, because the members are not reviewed
separately (the worker's 5 and 7).

{epic_rule}

The supervisor picks before reading any code, so this is a suggestion; the last word
belongs to the worker who read the issue. A session's model cannot be changed by a message
and cannot be changed by config — the person in that window changes it with `/model`. A
subagent's model is fixed when you raise it: a worker that finds the work heavier hands back
`{RAISE_HEAD}` before it picks anything up (4).

**2-2. Unfold with the `plan` role.** A backlog item goes to its worker already unfolded.
Splitting work into an epic and its issues is the `plan` role's (2-1) — a worker on `develop`
or `complex` would otherwise plan on its own model. So before you send a backlog item, raise one
subagent on the `plan` role's model and `effort_plan` on the brief
below, every slot filled as in 3:

    Agent(subagent_type: "general-purpose", model: <plan model>, effort: <effort_plan>, description: "plan <id>", prompt: <the plan brief>)

**Mark the backlog the moment you raise it** — `moai note <id> 'Sent: plan <agentId>'`, as 1 says
for a send: until the plan hands back, that backlog still stands in `moai backlog ls`, and a
second plan subagent raised for it unfolds it twice (`promote` unfolds a closed backlog too).
The word is `plan`, not `subagent` — no worker holds this backlog, so it is not stalled work.

{plan}

It hands back the epic it unfolded and a difficulty per member. Then

- **write its `model:` line on the epic** — `moai note <epic> 'model: anthropic/<model ran> (<heaviest difficulty> — plan: unfolded <id>)'`;
  `<model ran>` is the name after `anthropic/` on its `Model ran:` line — copy the vendor once
- **measure the role (2-1) on the members it handed back**, not on the backlog — the members
  are written now: `docs` or `bulk` when every member's reason opens with that word, else the
  heaviest of them picks `develop` or `complex`
- **tell the person each `not hung:` line** — a deadline they gave that did not land, or a dead
  release the plan cleared off the epic; nothing else carries it to them
- **send that epic `from step 2`**: the message of 3 with its first two lines swapped for the two below,
  and the `Sent:` mark (1) on the epic. The backlog is done once unfolded and leaves the candidates by itself

      {PLAN_FIRST}
      Read first: moai show <epic>

**When you start again (4)**, a backlog whose last `Sent:` is `plan <agentId>`, with no
`Plan stopped:` after it, lost its plan subagent with the round: once the person agrees that the
session it ran in is gone, raise a new one for it. An epic whose last `Sent:` is `plan <backlog id>`
— the plan marks it last, once the epic is whole — was unfolded and never sent: measure the role
from its members' bodies (2-1) and send it from step 2. Its plan's `model:` line went with the
notification; do not write one from memory.

If it hands back `already unfolded:` or `not unfolded:`, send nothing for that backlog — someone
unfolded it, or the plan subagent could not; read its reason and tell the person. On
`not unfolded:` also close the backlog's mark — `moai note <id> 'Plan stopped: <its reason>'` —
or every start again sends it to a new plan; it is a candidate again when the person says so. **A worker
you send a backlog to directly** (the message of 3 as it stands, `from step 1`) still unfolds it
itself — that is the path when the person asks for it, not the usual one.

**3. Send.** Send **one** backlog to one worker. The message is the lines below, every
slot filled. The worker knows nothing of this conversation, so what is not in the message
does not reach it — except the worker's steps: they stand in this skill's
`references/worker.md`, and the first line tells the worker to `Read` that file and follow
it. Its rare branches stand beside it in `references/worker-branches.md`, and the worker
reads the section it needs by itself — you name only the first file. The worker stands in this same repository with the same plugin loaded, so the file is
there for it. **Do not copy the file into the message** — name it.

To a subagent the message is the `prompt` of the `Agent` call in 2, with `Worker: subagent`.
To a session it goes with `Worker: session`:

    SendMessage(to: <worker>, message: <the lines below>, notify_when_idle: true)

`notify_when_idle` is for a session only — a subagent's end comes as a notification by itself.

`<steps file>` is that file's absolute path: this skill's base directory — Claude Code shows
it as "Base directory for this skill" when the skill loads — followed by
`/references/worker.md`. Write it out whole; `@path` attaches nothing.
**If that base directory lies outside `<root>`** — the plugin installed at user scope, in
Claude Code's plugin cache — the worker's read of it is a read outside its working directory,
and in the default permission mode Claude Code asks its person first; the plugin cache is no
exception. A worker whose person is away waits on that prompt and sends nothing. Tell the
person once, before the first send, and let them choose: a person in the worker's window
answers it, or `permissions.additionalDirectories` in their settings holding that plugin
directory lets it through. The settings are theirs — do not write them.
Inside tmux, label the worker's pane as you send and, if the message does not arrive, deliver
it into the pane — `moai-tmux`, "Label the pane" and "When a message does not arrive".
Inside cmux, label the worker's tab as you send, once the person said yes to labels this round,
and if the message does not arrive, deliver it into the tab —
`moai-cmux`, "Label the tab" and "When a message does not arrive".
Inside herdr, do the same with the worker's pane (the label only on the person's yes this round) —
`moai-herdr`, "Label the pane" and "When a message does not arrive".
Inside Saycode, a worker Saycode lists gets the message as a prompt instead of `SendMessage` —
`moai-saycode`, "Send work".
Fill in `<id>`, `<title>`, `<steps file>`, `<root branch>`, `<base branch>`, `<milestone>`, `<due>`, `<model>`, `<difficulty>`, `<why>`, `<effort>`, `<worker kind>`, `<subagent ladder>`, `<writing>`, `<other work>`, `<root>`, `<person>` and — only for a subdirectory project — `<subdir>`.
Copy `<writing>` from this round's `moai writing --json` `detail`, without choosing it yourself.
`<root>` is the `root dir` from 2. **Leave it unfilled** and a worker that stands in a
worktree reads its own place as the root. With no `subdir` line in 2, leave the `Subdir:` line out
of the message.
`<milestone>` is the release that backlog already stands under **and that is still alive**,
read in 1 — `none` when it stands under none, `none` when the one it stands under has
shipped or been deferred (the worker would otherwise re-open a release that is already
out, which is what `promote` itself declines to carry), and `none` when nothing is
running. It is never a release you picked for it: work is not pulled into a running
milestone (1). **Leave it unfilled** and the worker hangs the placeholder itself on the
epic, which the tool refuses because it is not an id at all. **A wrong id it does not
refuse** — the check is the shape, not whether that milestone stands, so a stale one goes
in with exit 0: one line on stderr says there is no such milestone, and `moai status`
counts the epic as `dangling_milestone`. Copy it off
{MILESTONE_FROM}; do not write it from memory.
`<due>` is when the person wants this work done, as `YYYY-MM-DD` — the backlog's own
`due_on` when it carries one (`promote` carries that onto the epic anyway), else the day
the person gave when you asked. **Ask when it is due as you pick work whose backlog
carries none** — never required, always asked; the backlog's own is an answer the person
already gave. A day given as "in three days" you write as the day it lands on.
It is `none` when neither stands — with `Person: away` there is nobody to ask, so it is
the backlog's own `due_on` or `none`: a deadline is the person's, and you never make one
up. The plan subagent (2-2) — or a worker you send the backlog itself — hangs it on the epic it
unfolds; the epic's deadline then bounds every member's, and `moai due apply`
raises the members' priority as it nears.
`<model>`, `<difficulty>` and `<why>` are the role's model you read in 2-1, the difficulty
you measured and your reason; `<effort>` is that role's effort (2-1), the same value you pass
to `Agent`. **Leave them unfilled** and those placeholders travel as they are, so the note
left at the close says `<model>` instead of what actually did the work.
`<worker kind>` is `subagent` or `session` — how you raised it in 2.
The `Worktree:` line goes as written to both: a session's `EnterWorktree` into
`.worktrees/` asks its person to approve every call, and no allow rule turns that off.
`<subagent ladder>` is the models the worker may hand pieces of the work to, copied from the
`moai models --json` of this round, each role with the effort 2-1 reads for it —
`bulk <model> (<effort>) · develop <model> (<effort>) · complex <model> (<effort>)`, the
person's table as it stands. The worker does not read the table again. It is `none` for a Codex
worker — `Agent` is Claude Code's — and otherwise only when the person said the workers do
their work themselves; a word of your own about subagents does not go in the message beyond
this line.
Do not use a single quote inside `<why>` — it closes the single quote in the worker's 9-1
and the rest of the text leaks into the shell.
`<other work>` is the sibling worktrees you measured in 1, the work you send in this same
round, and the files that work holds — `none` if there is none. What the supervisor
measured before sending cannot cover a file that turns out to be needed mid-epic, so when
the worker meets such a file it does not fix it: it leaves it as a member and reports it
(its 4-3).
`<person>` is `here`, or `away` when the person told you they are stepping away — the
worker then settles a design question by its own recommendation instead of waiting on an
answer, writes down what it decided, and stops at what cannot be undone.
Do not fill `<grade>` — that is the review grade the worker picks in 7, after developing.
Do not fill `<vendor>` either — it belongs to the `model:` line written at the close (5, and
a session worker's 9-1).

{message}

**4. Wait.** End your turn.

**A subagent's report is the notification that it ended.** Its text comes as a message from
it (`<agent-message from="<agentId>">`) with `report: <epic>` at its head, and the
notification carries only numbers. Two other heads stop it before the work is done:

- `{DECISION_HEAD}` — it met a design decision the notes do not settle and stopped there,
  with the situation, the options and its recommendation (a subagent has no
  `AskUserQuestion`). Ask the person with `AskUserQuestion`, and send the answer with
  `SendMessage(to: <agentId>)` — the same worker wakes and carries on from its own record.
  With `Person: away` it settles that by its recommendation instead and does not stop
- `{RAISE_HEAD} — <why>` — it read the work as heavier than its model and picked nothing
  up. Leave it, and raise a new worker on the `complex` model and `effort_complex` with the same
  message (2) — but with its `Model:` line naming that model and the difficulty the worker measured,
  and its `Effort:` line the `effort_complex` value. Sent unchanged, the new worker reads the work as heavier
  than `Model:` says too and hands the same line back

Every wake ends in another notification; read the last. A subagent worker also leaves its
report on the epic as a note before it hands back — a supervisor that started again has lost
the notification, and reads that note (below).

**A session's report comes back as a cross-session message** from the worker,
`report: <epic>` at its head, and it wakes you. The idle notice that
`notify_when_idle` sends is not a report: a worker goes idle whenever its turn ends — while
it waits on its person's answer, say — and one that asked its person something sends nothing
until it is answered. **Do not poll `ListAgents`** — the report comes to you. Inside tmux, an
idle notice with no report is the moment to read that worker's pane once (`moai-tmux`, "When a
worker stalls") and tell the person what it shows — inside cmux, its tab (`moai-cmux`, "When a
worker stalls"), inside herdr, its pane (`moai-herdr`, "When a worker stalls"). Inside herdr that
moment also comes without any idle notice: a worker at a permission prompt or a question has not
ended its turn, so the background wait that skill starts after each send wakes you when the pane
reads `blocked`. Inside Saycode, that moment is the wait ending with no report —
`moai-saycode`, "Take the report" and "When a worker stalls".

**A report reaches only the name it was sent to.** A supervisor that started again —
restarted, or resumed with `claude --resume` — stands under a new name, and a worker whose
report to the old one fails leaves it on the epic as a note with `report: <epic>` at its
head. So when you start or resume, before waiting, read what the tracker holds:

    moai show -s in_progress,review        the work sent and picked up, not done
    moai show -g 'Sent:'                   sent and not done — a backlog not unfolded yet, or an
                                           epic not picked up yet; neither is a candidate, and
                                           a last `Sent: plan …` goes back to 2-2
    moai show -g 'report:' --all           the epics carrying a report nobody received

**Only a note that opens with the marker counts** — `-g` matches any text, and a body or a
note that discusses this protocol carries the same words. Read each match with
`moai show <id>` and look at its history: a report stands checked once a `Report-checked:`
note follows it on the same epic. Check each one that does not as in 5. A worker holding
sent work you have no report for is still left out in 2 — ask it, or its person, how it
stands.

For a session worker, if the supervisor is in the root, then in the gap after the worker
picks the member up and before it raises its worktree, the hook may hold that member as "still picked up" when
the supervisor's turn ends. **That member is the worker's** — do not move it, do not
defer it, do not put a note on it; just finish the turn.

**5. Check the report and send the next.** Look at three things before you believe a report.

    git merge-base --is-ancestor <merge hash> <base branch> && echo yes   is the merge on the base branch
    moai show <epic>                       are the unfolded epic and its members done
    git worktree list                      is that worktree gone

`<base branch>` here is the one you sent with that work. For work inside a milestone it is
`milestone/<milestone id>` — the merge lands there, not on the root branch, which takes it
in only at the release, so checking the root branch reads a good merge as missing. In
`git worktree list` the epic's worktree is gone and `.worktrees/milestone-<milestone id>`
stays — that one is the milestone's, not leftover work.

**A member left because the work beside it holds the file** (the worker's 4-3) goes to an
idle worker after that other work's report is checked. Send the message of 3 with `<id>`
filled with the epic and its first line changed to the one below. Until then, count it in 1
as work holding that file.

    {plan_first_id}

Like the ones from 7-1, that member is right even when it is not done — it keeps the epic
open, so the epic is not done either.

**A `member refused:` line** is a member the hook kept the worker from creating (the worker's
4-3): it stands as a backlog item under the epic. Unfold it into that epic before you send the
next — write only `- issue` lines in the plan; it then stands in the first column like a
member from 4-3 and keeps the epic open.
**If the line says the worker reclaimed it itself, or that backlog is already done, do not
unfold it** — promote unfolds a closed backlog too, and the same member stands twice. If the
hook refuses you as well, pass the line and the refusal to the person; do not create it under
another epic

    {RECALL}

A member the report says was left in the first column by the worker's 7-1 is right even
when it is not done — that member keeps the epic open, so the epic is not done either. It
is not a backlog item and it does not show in 1's list, so pass it to the person along with the
reason it was left (a person's decision, a file held beside it).

`<epic>` is the epic id carried in the report. A backlog item is already done once it is
unfolded and it does not show its members, so `moai show <id>` cannot tell you whether
the work finished — when the report does not carry it, read it from that backlog's history
line about being unfolded.

**Before you mark it checked, settle the `model:` lines** — a supervisor that starts again
reads `Report-checked:` alone and does not go round these again, so a line missed before the mark
is missed for good, and a session worker told its window can be cleared is gone by then.

**For a subagent worker, write the `model:` line yourself**, one per member it did — not the
members it left in the first column — the same way, with no commit of their own. `<model ran>` is
the name after `anthropic/` on the report's `Model ran:` line — the real name the worker read in
its own system prompt, not the alias you passed. Copy the vendor once: `anthropic/anthropic/…`
is a line `work` never reads. Each `Subagent ran: anthropic/<model> on <member>` line below it
is a subagent the worker raised itself (its `Subagents:`) — write that on the member too, the
same form with `subagent` in the reason. Leave `tokens=` out: the count a
subagent's notification carries is not what the work cost (the person's decision), and a
false number is worse than none. A session worker writes its own line (its 9-1), and the
review issue's line is the worker's either way (its 10).

    moai note <member> 'model: anthropic/<model ran> (<difficulty> — <why>)'

**For a session worker, check that its lines stand** — the worker writes them, and a member
closed without one counts as nobody's work. Each id the line below prints, other than a member
left in the first column or one an earlier worker finished before this one was sent, is a line
it missed: ask the worker with a message to write it. Do not write it in its place — the model
that ran in that window is the worker's to name.

    {UNWRITTEN}

If the three hold and no line is missing — none is owed by a member left in the first column or
one finished before this worker was sent, as above — mark the report checked on the epic — a
supervisor that starts again reads that line, not this conversation (4). It needs no commit of its own ("The shared root").

    moai note <epic> 'Report-checked: <merge hash>'

Then send the next backlog to a worker. **A subagent needs no clearing** — it ended with its
hand-back. Raise a new one for the next backlog rather than waking a finished one with new
work: its record is the old epic's.

A session worker's window is different. **Outside tmux, cmux and herdr, clearing a window is
the person's** — the supervisor never types into a window. The report ends with the worker
telling its person when its window can be cleared, so a message you send to that same window
right away can be erased by a clear that comes after it, and that backlog then waits for a
report that never comes. Send to that window once the person has cleared it or said they will
not — a clear does not show from here, so ask the person — or send to another idle worker.
**Inside tmux, cmux or herdr you may clear it yourself** — only after the report is checked and the note
above is written, only while `ListAgents` and its session record read `idle`, and only when its
input box is empty (`moai-tmux`, "Clear a worker's window"; `moai-cmux`, "Clear a worker's
window"; `moai-herdr`, "Clear a worker's window"). If any of these fails, do as the paragraph
above says. Take off a label once the report is checked (the label section of that skill).
Inside Saycode, a worker Saycode lists is cleared through it, on the same report check
(`moai-saycode`, "Clear a worker").

If they do not hold, ask that worker with a message what is left — a subagent by
`SendMessage(to: <agentId>)` — and do not finish it in its place.

## The shared root

The root checkout is **shared by every session.** While one session has a merge open
(`MERGE_HEAD`), another session committing a tracker note seals that merge with its own
subject — that has actually happened. So in the root, supervisor and worker alike:

- **Commit the tracker rarely.** Every session reads the root's file, not git, so a move or a
  note shows beside you the moment it is written; a tracker commit keeps the file in history,
  it tells nobody anything. The worker commits once, at the close (its 11), and you commit
  once before you stop ("When to stop") — not after each send, check or note. That one commit
  carries every row written since, someone else's included, and that is fine: what it carries
  is already shared
- Give the tracker commit a path — `git commit -m "…" -- .moai/`. With a merge open git
  refuses a commit with a path, so wait until the session that opened it finishes and run it
  again. A `git commit` without a path seals that merge even when you ran `git status` first
- Finish your own merge in one call, `git merge --no-ff <branch> -m "…"`. Do not use
  `--no-commit`. If it stops on a conflict, do not resolve it in the root: `git merge --abort`
- Work inside a milestone does not merge in the root at all — it merges in the milestone's
  worktree (the worker's 8), and the root branch takes the milestone branch in at the
  release. Branches go in with `--no-ff` as they stand, never rebased or squashed
- **A repository can keep the tracker out of git** — `.moai` in `.gitignore` or
  `.git/info/exclude`. Ask once a round, in the root:
  `{TRACKER_IN_GIT}`. On a non-zero code every tracker commit here, yours
  and the worker's, does not exist — the notes stand in the root's file alone. The worker asks the same line itself ("Before the steps"), so the
  message needs no word about it

## When to stop

- Before you stop, take what you wrote into the root with **one** tracker commit, as "The
  shared root" says — `git status -- .moai/` first, and nothing to commit is fine. A round that
  never reached this line (its window died or was cleared) left its notes out of git, so when
  you start or resume (4), make the same one commit if `git status -- .moai/` is not clean
- If there is no backlog that does not collide, or no idle worker, say so to the person and
  stop — do not force a colliding backlog out
- If a worker is waiting on a person's decision, the supervisor does not answer in their
  place. The decision is the person's
"#
    )
}

/// 살아 있는 Claude Code 세션마다 `ListAgents` 의 이름과 tmux 칸(cmux 안에서는 surface)을 잇는 짝 — **한 자리에만
/// 선다**(moai-u99i.xo8). `moai-tmux`([`tmux`])와 `moai-cmux`([`cmux`])가 `format!` 으로 싣고, 되살리기 스킬([`recover`], moai-uqf7)이 죽은 세션까지 읽으려고 같은
/// 상수를 싣는다. 그래서 거르지 않고 첫 칸에 `alive`·`dead` 를 적는다 — 읽는 쪽이 고른다. 두 벌로 적으면 기록의 꼴이
/// 바뀌는 날 한쪽만 고쳐진다.
///
/// **읽는 것은 Claude Code 가 프로세스마다 남기는 `~/.claude/sessions/<pid>.json` 이다.** 죽은 프로세스의 파일도,
/// 다른 pid 이름공간(`pidDomain`)의 파일도 거기 남는다. 그래서 pid 가 살아 있는 것만으로는 모자라고 — pid 는 다시
/// 쓰인다 — 기록의 `procStart` 가 그 프로세스의 시작 시각과 같아야 `alive` 다. 시작 시각을 적는 꼴이 OS 마다 다르다
/// (moai-p5sz.7q3, 2026-10-11 macOS 에서 잼) — 리눅스는 `/proc/<pid>/stat` 의 22번째 칸(부팅 뒤 틱), macOS(`pidDomain`
/// `darwin`)는 `/proc` 가 없고 `LC_ALL=C TZ=UTC ps -o lstart=` 가 내는 글(`Fri Oct  9 17:24:58 2026`)이다. 그 글은 날이 한
/// 자리면 빈칸이 둘이라 빈칸을 하나로 접어 견준다. `/proc` 만 읽던 판은 macOS 에서 모든 세션을 `dead` 로 읽어
/// `moai-tmux`·`moai-recover` 가 Mac 에서 아무 칸도 못 찾았다. `tmux` 는 `"<세션>:@<창>.%<칸>"` 이고, `-t` 가 받는 것은
/// 끝의 `%<칸>` 이다. tmux 밖의 세션은 칸이 `-` 다.
///
/// **`%<칸>` 은 tmux 서버마다 따로 센다** — 기록에는 서버가 없어서, 다른 서버(`tmux -L …`)에서 도는 세션의 `%4` 를
/// 그대로 내면 부르는 쪽 서버의 엉뚱한 칸 `%4` 에 친다. 그래서 부르는 셸에 `$TMUX` 가 서 있으면, 부르는 쪽 서버의
/// `%<칸>` 의 `#{pane_tty}` 가 산 세션 프로세스의 tty 와 같은 장치(`st_rdev`)일 때만 칸을 내고 아니면 `-` 다. 같은 tty
/// 면 그 칸에서 도는 프로세스라는 뜻이라, 서버가 같은지보다 한 걸음 더 잰다. 프로세스의 tty 는 리눅스에서
/// `/proc/<pid>/stat` 의 7번째 칸(`tty_nr` — 커널이 `st_rdev` 와 같은 꼴로 적는다), macOS 에서 `ps -o tty=` 로 읽는다.
/// 리눅스까지 `ps` 에 기대던 판은 procps 가 없는 이미지(debian slim, `-p` 가 없는 BusyBox 의 `ps`)에서 모든 칸을 `-`
/// 로 냈다(리뷰 moai-p5sz.tkn). 옛 판은 `/proc/<pid>/environ` 의 `TMUX` 소켓을 견줬는데 macOS 에는 그 파일이 없고, 남의
/// 프로세스 환경을 읽는 일은 자동 모드의 분류기가 비밀 뒤지기로 막았다(2026-10-11) — tty 와 시작 시각은 환경을 안
/// 읽는다. 죽은 줄과 `$TMUX` 없이 부른 판은 기록의 칸을 그대로 낸다. 죽은 줄의 칸은 아무도 겨누지 않는다 —
/// 되살리기(moai-uqf7)는 제가 연 칸에만 친다. 파이썬은 3.6 에서도 돈다 — `subprocess.run` 의 `capture_output`·`text` 는
/// 3.7 의 것이라 RHEL 8 의 `python3` 에서 잡히지 않는 `TypeError` 로 줄 중간에 죽는다.
///
/// **산 줄이 하나도 없으면 아무 줄도 내지 않고 1 로 끝난다**(리뷰 moai-p5sz.tkn). 짝을 부르는 것은 살아 있는 Claude
/// Code 세션이라 제 기록 하나는 늘 `alive` 여야 한다 — 그것까지 `dead` 면 이 셸이 시작 시각을 못 읽는 것이다(macOS 의
/// Bash 샌드박스가 `ps` 에게 남의 프로세스를 안 보이고, 리눅스의 샌드박스는 제 pid 이름공간만 본다). 그 판의 `dead` 를
/// 믿으면 되살리기가 산 세션을 `claude --resume` 으로 한 번 더 띄워 한 대화를 두 창이 잇는다.
///
/// **cmux 안에서 부르면 같은 칸에 surface 의 UUID 가 선다**(moai-p5sz.7q3) — 부르는 셸에 `$TMUX` 는 없고
/// `CMUX_SURFACE_ID` 가 서 있을 때다. `moai-cmux` 의 명령은 모두 `--surface <UUID>` 로 겨누니 칸 하나가 둘 다 받는다.
/// 다리는 `cmux --json --id-format both top --all` 의 surface 별 `cmux_process_pids` 다(사람 결정 2026-10-10) — 그
/// surface 의 `CMUX_SURFACE_ID` 를 환경에 든 프로세스를 cmux 가 스스로 센 것이라, 짝은 남의 환경을 안 읽는다.
/// `--id-format both` 가 없으면 cmux 가 JSON 에서 UUID(`id`)를 지운다. 이렇게 정한 까닭이 셋이다.
///
/// - **tty 는 못 쓴다** — `tree` 가 surface 마다 대는 `tty` 에 낡은 값이 섞여(2026-10-11 Mac 에서 `ttys023` 을 두
///   surface 가 함께 댔고 실제 주인은 하나였다) 엉뚱한 surface 에 칠 수 있다
/// - **tmux 가 이긴다** — tmux 를 cmux 안에서 돌리면 둘 다 서는데, 그 셸에서 친 것은 tmux 칸으로 가니 tmux 의 짝을
///   낸다. 거꾸로 cmux 쪽에서는 기록에 `tmux` 가 선 산 세션을 `-` 로 낸다 — tmux 서버가 cmux 안에서 섰다면 그
///   환경의 `CMUX_SURFACE_ID` 는 tmux 를 띄운 surface 의 것이라, 거기 치면 그 세션이 아니라 tmux 의 지금 칸에 간다
/// - **`/tmp/cmux-` 로 여는 `$TMUX` 는 tmux 가 아니다**(사람 결정 2026-10-11, moai-xpa8.1vt) — `cmux claude-teams`
///   (그리고 `omo`·`omx`·`omc`)가 Claude 의 agent teams 에 주는 가짜다(`/tmp/cmux-claude-teams/<워크스페이스>,<창>,<칸>`,
///   v0.65.0 의 `configureTmuxCompatEnvironment`). 그 `PATH` 의 `tmux` 는 cmux 의 shim 이라 `set-option` 을 말없이
///   받아넘기고 `load-buffer` 를 거절해, tmux 로 읽던 판은 감독이 일꾼 칸에 아무것도 못 했다. 그 값은 없는 것으로 보고
///   cmux 갈래를 탄다. 진짜 tmux 의 소켓은 그 자리에 서지 않으니 잘못 읽을 길이 없고, cmux 가 그 꼴을 바꾸면 옛
///   쓸모없는 쪽으로 돌아갈 뿐이다
/// - **기록의 `tmux` 는 진짜 tmux 꼴일 때만 tmux 다**(moai-jn8d.mxb) — Claude Code 는 그것을 `tmux display-message` 로
///   적는데, `claude-teams` 의 shim 은 `cmux:@<19자리>.%<19자리>` 로 답한다. 그것을 tmux 로 친 판은 claude-teams 로 띄운
///   일꾼(그리고 감독 제 줄)을 cmux 갈래에서 늘 `-` 로 냈다. 진짜 tmux 의 창·칸 id 는 서버가 0 부터 세는 작은 수라,
///   끝이 `:@<1~6자리>.%<1~6자리>` 일 때만 tmux 칸으로 읽는다. cmux 갈래가 기록의 `tmux` 를 없는 것으로 보는 것은
///   `cmux:` 로 여는 shim 의 답뿐이다 — 꼴이 깨진 다른 값(2026-10-26 에 기록 39개 중 둘이 `:.` 였다)은 tmux 에 섰을 수
///   있으니 surface 를 대지 않는다(리뷰 moai-jn8d.d79 6번). 진짜 tmux 를 cmux 탭에서 돌리며 그
///   안에서 claude-teams 를 띄운 판도 이것으로 선다 — 그 일꾼의 기록은 가짜를 들어 tmux 갈래에서는 `-`, cmux 갈래에서는
///   제 surface 다
/// - **cmux 가 `top` 을 모르면 칸이 모두 `-` 다** — `top` 은 v0.64.0, `moai-cmux` 가 기대는 나머지는 v0.65.0 부터다.
///   판을 재는 것은 스킬의 몫이고(`moai-cmux` 의 첫 절), 짝은 모르는 판에서 아무 surface 도 대지 않는다. 답이 없으면
///   (옛 판, 닿지 않는 소켓, 샌드박스) stderr 에 한 줄을 남긴다 — 모든 칸의 `-` 가 "cmux 탭 밖" 이 아니라 "cmux 가 답하지
///   않았다" 임을 읽는 쪽이 가르게(리뷰 moai-p5sz.tkn). 짝이 부르는 프로세스(`ps`·`tmux`·`cmux`)는 모두 10초에 끊는다 —
///   응답 없는 소켓 하나가 짝 전체를, 그것을 부른 감독의 차례까지 세운다
/// - **조상에 멀티플렉서가 선 세션은 surface 가 없다 — `-` 다**(moai-xvvr.gkr) — cmux 의 다리는 물려받은 환경뿐이라,
///   cmux 탭 안에서 돈 screen·tmux·zellij 의 세션은 기록에 `tmux` 가 안 서도 그 탭으로 읽히는데, 그 탭에 친 것은 그
///   멀티플렉서의 앞 창으로 간다. 그래서 surface 를 받은 줄만 `ps` 로 조상의 이름(`comm`)을 거슬러 읽고, 그 이름이
///   멀티플렉서면 `-` 로 낸다. cmux 앱에 닿으면 멈춰 앱 바깥 조상은 세지 않는다(moai-5a28). 조상 하나라도 `ps` 가
///   못 읽으면 멀티플렉서가 없다고 가를 수 없으니 그 줄도 `-` 다. 이름만 읽고 환경은 안 읽는다(moai-p5sz.7q3).
///   surface 가 없는 줄은 거스르지 않는다 — 조상마다 `ps` 를 하나씩 띄우니, 칸을 안 낼 줄에 쓰면 감독의 차례만 늦는다
/// - **한 칸을 둘이 대면 둘 다 `-` 다**(리뷰 moai-p5sz.tkn) — 위의 이름 표에 없는 감싸개가 같은 탭을 둘에게 대게 해도, 그
///   탭에 친 것은 앞에 선 세션 하나에만 간다. 일꾼이 하나뿐이면 이 규칙은 못 막는다 — 위의 조상 규칙이 그 몫이다. 확인한
///   tmux 칸도 같은 잣대다. `interactive` 가 아닌 기록(`ListAgents` 의 `bg`)은 띄운 세션의 탭과
///   tty 를 물려받을 뿐 그 입력을 받지 않아, 확인하는 판(tmux·cmux 안)에서는 칸 없이 `-` 다
///
/// **두 산 줄이 대는 칸은 어느 쪽 것도 아니다 — 둘 다 `-` 다**(moai-l244). Saycode 가 띄운 세션의 기록은 `tmux` 에
/// 띄운 쪽의 칸을 든다 — 데몬이 제 `TMUX_PANE` 을 물려줘서, 2026-10-10 에 띄운 일꾼의 기록이 감독 제 칸 `%8` 을 댔다.
/// 그 칸을 믿으면 일꾼에게 보낼 `/clear` 를 감독 제 칸에 친다. 어느 줄이 참 임자인지 기록으로는 못 가르니 둘 다 버린다.
/// 죽은 줄은 세지 않는다 — 아무도 겨누지 않는다.
///
/// **데몬이 띄운 세션은 칸이 없다 — 기록의 `entrypoint` 가 `remote_mobile` 이면 늘 `-` 다**(리뷰 moai-l244). 위의 둘째 짝
/// 규칙은 그 칸을 대는 산 줄이 둘일 때만 잡는다. 데몬을 띄운 칸에 Claude Code 가 없으면(2026-10-10 리뷰 때 `%8` 에는
/// bash 가 돌았다) 데몬이 띄운 세션 하나만 그 칸을 대어 그대로 나갔다 — 그 세션의 표준 입력은 소켓이고 칸에 없다.
/// happy 는 데몬으로 띄운 claude 의 `CLAUDE_CODE_ENTRYPOINT` 를 `remote_mobile` 로 세우고, 터미널에서 띄운 세션은 `cli`
/// 다. 둘째 짝 규칙은 남긴다 — 제 `TMUX_PANE` 을 물려주는 다른 감싸개는 그 표가 없다.
///
/// **일곱째 칸 `saycode` 는 기록의 표다**(moai-l244) — 기록의 `entrypoint` 가 `remote_mobile`(Saycode 가 앱이나 데몬으로
/// 띄운 세션)이면 `saycode`, 아니면 `-`. 처음에는 그 프로세스 환경의 `APLUS_SESSION_ID` 를 `/proc/<pid>/environ` 으로
/// 읽어 Saycode id 를 냈는데, develop 이 짝에서 남의 환경 읽기를 걷어(moai-p5sz.7q3) 그 길을 버렸다 — 이름과 id 를
/// 잇지 않고, 감독은 `saycode` 로 표한 줄을 `ListAgents` 후보에서 빼어 두 목록을 가른다([`saycode`]). 기록에서 읽으니
/// 죽은 줄에도 선다.
///
/// 칸은 탭으로 가른다 — tmux 세션 이름에 빈칸이 들 수 있다(`Shopping Crawler:@16.%39`). 줄의 꼴이 계약이다:
/// `state  name  pane  status  cwd  sessionId  saycode`. `the_session_map_reads_the_records` 가 실제 기록 꼴로 돌려 잰다.
pub const SESSIONS: &str = r##"python3 - <<'PY'
import glob, json, os, re, subprocess, sys
def out(*cmd, **env):
    try:
        return subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, universal_newlines=True, env=dict(os.environ, **env), timeout=10).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return ""
linux = os.path.isdir("/proc/self")
def stat(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            text = f.read()
        return text[text.rindex(")") + 2:].split()
    except (OSError, ValueError):
        return []
def started(pid):
    if linux:
        fields = stat(pid)
        return fields[19] if len(fields) > 19 else ""
    return " ".join(out("ps", "-p", str(pid), "-o", "lstart=", LC_ALL="C", TZ="UTC").split())
def device(path):
    try:
        return os.stat(path).st_rdev if path else 0
    except OSError:
        return 0
def tty(pid):
    if linux:
        try:
            return int(stat(pid)[4]) & 0xFFFFFFFF
        except (IndexError, ValueError):
            return 0
    t = out("ps", "-p", str(pid), "-o", "tty=")
    return device("/dev/" + t) if t.strip("?") else 0
def nested_multiplexer(pid):
    # Inspect process names and parents only, never another process's environment.
    seen = set()
    while pid > 1 and pid not in seen:
        seen.add(pid)
        line = out("ps", "-p", str(pid), "-o", "ppid=", "-o", "comm=")
        fields = line.split(None, 1)
        if len(fields) != 2:
            return True
        try:
            pid = int(fields[0])
        except ValueError:
            return True
        name = os.path.basename(fields[1].strip()).lower()
        if name in ("cmux", "cmux dev"):
            break
        if name in ("screen", "tmux", "zellij") or name.startswith("screen-") or name.startswith("tmux:"):
            return True
    return False
mine = os.environ.get("TMUX")
if mine and mine.startswith("/tmp/cmux-"):
    mine = None
cmux = not mine and bool(os.environ.get("CMUX_SURFACE_ID"))
surfaces = {}
def walk(o):
    if isinstance(o, dict):
        for p in o.get("cmux_process_pids") or []:
            surfaces[p] = o.get("id")
        o = list(o.values())
    for v in o if isinstance(o, list) else []:
        walk(v)
if cmux:
    try:
        walk(json.loads(out("cmux", "--json", "--id-format", "both", "top", "--all")))
    except ValueError:
        print("cmux top gave no answer, so no session is matched to a surface", file=sys.stderr)
rows = []
for path in sorted(glob.glob(os.path.expanduser("~/.claude/sessions/*.json"))):
    try:
        with open(path) as f:
            r = json.load(f)
        pid = int(r["pid"])
    except (OSError, ValueError, KeyError, TypeError):
        continue
    start = started(pid)
    alive = bool(start) and start == " ".join(str(r.get("procStart")).split())
    told = r.get("tmux") or ""
    tmux = told if re.search(r":@\d{1,6}\.%\d{1,6}$", told) else ""
    pane = tmux.rpartition(".")[2] if tmux else ""
    if r.get("entrypoint") == "remote_mobile":
        pane = ""
    elif alive and (mine or cmux) and r.get("kind") not in (None, "interactive"):
        pane = ""
    elif alive and pane and mine:
        here = tty(pid)
        if not here or here != device(out("tmux", "display", "-p", "-t", pane, "#{pane_tty}")):
            pane = ""
    elif alive and cmux:
        pane = surfaces.get(pid)
        if (told and not told.startswith("cmux:")) or (pane and nested_multiplexer(pid)):
            pane = ""
    rows.append((alive, pane, r))
if rows and not any(alive for alive, _, _ in rows):
    sys.exit("no record reads alive, not even this session's own: this shell cannot read process start times (a sandbox, or no ps), so act on no row")
claimed = [pane for alive, pane, _ in rows if alive and pane and (mine or cmux)]
for alive, pane, r in rows:
    if alive and claimed.count(pane) > 1:
        pane = ""
    saycode = "saycode" if r.get("entrypoint") == "remote_mobile" else ""
    cols = [r.get("name"), pane, r.get("status"), r.get("cwd"), r.get("sessionId"), saycode]
    print("\t".join(["alive" if alive else "dead"] + [str(c or "-") for c in cols]))
PY"##;

/// **죽은 뒤 `/clear` 된 대화는 후보가 아니다**(moai-jn8d.vyh). 죽은 기록(id A)을 새 프로세스가 되살린 뒤 그 창에서
/// `/clear` 를 치면 그 프로세스의 기록은 새 id B 를 들어, A 를 든 산 줄이 없어진다 — A 를 되살리면 이미 떠난 대화가
/// 돌아온다. 2026-10-26 에 잰 것이 셋이다.
/// - **대화 기록에는 고리가 없다.** `/clear` 의 두 줄은 A 의 끝이 아니라 B 의 머리(6~8줄)에 서고, B 의 첫 줄
///   `parentUuid` 는 B 안을 가리킨다. A 의 끝에는 `cost-state` 한 줄이 붙지만 `timestamp` 가 없고, 감독은 일꾼 여럿을
///   1초 안에 잇달아 비워(그날 06:46:40~49 에 넷) 파일의 mtime 과 B 의 첫 줄을 때로 짝지으면 엇갈린다. 첫 규칙은 대화
///   기록의 끝을 읽어 틀렸다(리뷰 moai-jn8d.d79 1번, 커밋 32c0e0ae 로 걷었다)
/// - **`~/.claude/history.jsonl` 이 고리다.** 입력 하나가 한 줄이고, `/clear` 는 **비운 쪽의 id**(A)를 `sessionId` 로
///   든다 — 2.1.310 의 `history.jsonl` 2,773줄 중 `/clear` 530줄이 모두 그 칸을 들었다. 이 세션 제 것도 그렇다: 기록은
///   새 id 를 들고 `history.jsonl` 의 `/clear` 는 옛 id 를 들었다
/// - **산 기록은 제가 비운 id 를 들지 않는다.** 그날 기록 39개 중 제 `sessionId` 에 `/clear` 가 선 것은 일곱이었고 모두
///   죽은 기록이었다. 일곱 다 기록이 마지막으로 쓰인 때(`updatedAt`)보다 하루까지 뒤에 비워졌고, 대화 기록이 남은 셋은
///   비운 때가 대화의 마지막 줄 뒤였다(`d2e57059` 는 10-09 23:09 에 죽어 10-10 05:18 까지 이어지다 05:20 에 비워졌다)
///
/// 잣대를 기록의 `updatedAt` 이 아니라 대화 기록의 마지막 `timestamp` 에 둔 것은 둘째 짝을 안 세우기 위해서다 — 기록을
/// 읽는 것은 [`SESSIONS`] 하나여야 한다. 그 잣대가 비운 뒤 `/resume A` 로 같은 프로세스가 A 로 돌아온 판도 가른다: 그
/// 대화는 비운 뒤에도 움직여 후보로 남는다. 대화 기록이 지워진 id 는 비운 것으로 낸다 — 되살릴 대화가 없다.
///
/// 에픽 끝 리뷰가 더한 둘이다.
/// - **`/new`·`/reset` 도 `/clear` 다.** 2.1.310 의 명령 정의가 `aliases:["reset","new"]` 를 들고, `history.jsonl` 은
///   친 글 그대로(`/claer` 같은 오타까지) 적는다. `/clear` 만 찾으면 `/new` 로 비운 대화가 후보로 남는다
/// - **비운 뒤 10초 안의 움직임은 비운 것의 일부다.** 도는 턴이나 허락 창 위에서 `/clear` 를 치면 Claude Code 가 A 에
///   `[Request interrupted by user for tool use]` 와 거절된 `tool_result` 를 적는데, 그 `timestamp` 가 `history.jsonl` 의
///   `/clear` 보다 늦다(2026-10-26 에 잰 `/clear` id 299개 중 하나, `f59364af` 가 0.58초 뒤). 그대로 견주면 그 대화가
///   비운 뒤 움직인 것으로 읽혀 후보로 남는다. 10초 창은 그대로 두고, 빠른 재개의 오판은 아래 사유 줄로 사람이 되돌린다.
///
/// **`/resume`·`/continue` 로 떠난 대화도 같다**(moai-1m21.hxm, moai-jn8d.msb 5·6번). 2026-10-27 에
/// `history.jsonl` 2,786줄 중 `/resume` 은 다섯, `/continue` 는 없었다. 다섯 다 떠난 쪽 id 를 들고, 다음 입력은 같은
/// 프로젝트의 이미 있던 다른 대화 id 로 섰다. 남은 대화 기록 2,953개에는 `/resume` 명령 줄이 없었다. 2.1.310 의
/// 정의는 `name:"resume"`, `aliases:["continue"]`, 인자는 id 나 검색어다 — 첫 낱말로 맞춘다.
///
/// 고르기 창을 취소한 판은 재지 못했다. 입력할 때 남는 `/resume` 뒤 한 줄도 못 쓰고 죽으면 떠난 것으로 읽힐 수 있다.
/// 또 `/clear` 뒤 일부러 되살린 대화도 한 줄 쓰기 전에 죽으면 같은 꼴이다. 그래서 뺀 id 를 명령·UTC 때와 함께 내고,
/// 스킬은 표 밑에서 이름을 부른다 — 사람이 짚으면 되살린다. `updatedAt` 을 [`SESSIONS`] 의 여덟째 칸으로 내면 뒤의
/// 판을 가르지만 네 스킬의 일곱 칸 계약을 바꾸므로 쓰지 않는다. 기록 읽기는 그 짝 하나, 10초 창도 그대로다.
pub const CLEARED: &str = r##"python3 - <sessionId> … <<'PY'
import glob, json, os, sys
from datetime import datetime, timezone
wanted = set(sys.argv[1:])
cleared = {}
try:
    with open(os.path.expanduser("~/.claude/history.jsonl"), encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                h = json.loads(line)
                words = str(h.get("display", "")).split()
                if words and words[0] in ("/clear", "/new", "/reset", "/resume", "/continue") and h.get("sessionId") in wanted:
                    sid, stamp = h["sessionId"], int(h["timestamp"])
                    if sid not in cleared or stamp > cleared[sid][0]:
                        cleared[sid] = (stamp, words[0])
            except (ValueError, KeyError, TypeError, AttributeError):
                continue
except OSError:
    pass
def moved(sid):
    last = ""
    for path in glob.glob(os.path.expanduser(f"~/.claude/projects/*/{sid}.jsonl")):
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                for line in f:
                    if '"timestamp"' not in line:
                        continue
                    try:
                        t = json.loads(line).get("timestamp")
                    except (ValueError, AttributeError):
                        continue
                    if isinstance(t, str) and t > last:
                        last = t
        except OSError:
            continue
    if not last:
        return 0
    return datetime.fromisoformat(last.replace("Z", "+00:00")).timestamp() * 1000
for sid in sorted(cleared):
    stamp, command = cleared[sid]
    if stamp + 10000 > moved(sid):
        try:
            when = datetime.fromtimestamp(stamp / 1000, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        except (OverflowError, OSError, ValueError):
            when = str(stamp)
        print(f"{sid}\t{command}\t{when}")
PY"##;

/// **빈 입력 칸의 잣대는 이 글 하나다.** `moai-tmux` 와 `moai-recover` 가 `format!` 으로 같은 글을 싣는다 —
/// 되살리기는 모두에게 심기고 `moai-tmux` 는 고른 사람에게만 서니(moai-3r7l), 되살리기가 `moai-tmux` 의 절을 가리키면
/// 그것이 없는 자리에서 없는 글을 댄다(moai-o9je). 둘째 잣대를 적으면 Claude Code 의 입력 칸 꼴이 바뀌는 날 한쪽만
/// 고쳐진다. 비었을 때 무엇을 하는가(안 친다·사람에게 말한다)는 스킬마다 제 글이 잇는다.
///
/// **화면만으로는 빈 칸이 아니다**(moai-xpa8.p56) — 짝([`SESSIONS`])을 새로 봐 그 세션이 그 칸에 `alive` 일 때만이다.
/// 죽임을 당한 Claude 는 마지막 화면(칸까지)을 셸 위에 남겨, 닿지 않은 메시지(세션이 죽어 `SendMessage` 가
/// 실패하는 흔한 자리다)가 셸에 스크립트로 쳐진다. cmux 쪽이 리뷰(moai-p5sz.tkn 2번)에서 받은 고침을 tmux 로 옮긴
/// 것이고, 2026-10-11 cmux 실기에서 `kill -9` 한 탭이 마지막 화면을 남기는 것을 봤다.
///
/// **스킬이 여는 칸은 셸 대신 `remain-on-exit` 를 둔다**(moai-jn8d.ni8). `'claude …; exec bash'` 로 열던 판은 죽은
/// Claude 밑에 늘 산 셸이 서서, 짝을 다시 보는 글의 걸음을 건너뛰면 막는 것이 없었다. 이제 그 칸은 죽으면
/// `#{pane_dead}` 가 1 이 되고, tmux 가 `paste-buffer` 는 거절하고(`target pane has exited`) 키는 말없이 버린다 —
/// `send-keys` 는 0 으로 끝나니 조용한 보내기가 닿았다는 표가 아니다(2026-10-26 tmux 3.4 에서 쟀다). 사람이 연 칸에는
/// 셸이 남으니 짝 재확인은 그대로 선다. 사라진 칸에는 `display` 가 거절 없이 빈 값을 낸다(`-t` 가 못 찾아도 되는 명령이다).
pub const EMPTY_BOX: &str = "    tmux display -p -t <pane> '#{pane_in_mode} #{pane_dead}'
    tmux capture-pane -p -e -t <pane>

The first line prints two values. The first is `1` while the person is scrolling the pane (copy
mode) — keys you send then go to tmux's copy mode, not to Claude Code, so a pane in a mode is
theirs: do not type. The second is `1` once the pane's program has exited — a pane a moai skill
opened keeps its last screen under `remain-on-exit` and takes no keys: the session there is
dead, so do not type. When it prints neither value, the pane is gone: do not type either.
Claude Code's input box is the line that starts with `❯`, under the conversation, between two
`─` rules. **Empty** is `❯` followed by nothing, or by Claude Code's dim placeholder — `-e`
keeps the colours, and the placeholder is drawn dim (SGR `2`, or a grey foreground) where the
person's text is not. Anything else — a word, a pasted block, a half-typed command — is the
person's, and if you cannot tell the placeholder from their draft, it is theirs. A pane with
no `❯` box at all (a shell prompt, a dialog) is not a box to type into either. **Even an empty
box counts only while the session map, run again just before, still reads that session
`alive` in that pane** — the screen alone cannot tell: in a pane the person opened, a Claude
Code that was killed keeps its last frame, box and all, above the shell it ran in, the second
value stays `0`, and the keys go to that shell.";

/// 칸 여는 조리법은 하나다(moai-jn8d.d79 13번). 경합 고침(2번)이 세 자리에 들었으므로
/// 다음 고침도 함께 가게 한다. the_tmux_skill_touches_only_named_panes 등이 내는 줄을 글자째 잰다.
fn open_pane(dir: &str, program: &str) -> String {
    format!(
        r#"    tmux split-window -P -F '#{{pane_id}}' -t "$TMUX_PANE" -c "{dir}" '{program}' \; set-option -p remain-on-exit on
    tmux select-layout -t "$TMUX_PANE" tiled"#
    )
}

const KEPT_PANE: &str = r#"The first line prints the new pane's id (`%N`), the `<pane>` below. The `set-option` after
`\;` runs in the same tmux call, on the new pane, before the program can exit — set in a call
of its own, a program that ended at once would have taken its pane, and what it said, with it.
`remain-on-exit` keeps the pane when the program exits: its last screen stays readable,
`#{pane_dead}` reads `1`, and tmux refuses pastes aimed at it and drops keys — nothing you send
lands in a shell under a dead session, though `send-keys` still exits `0`. A dead pane stays
until the person closes it; never kill it."#;

/// Codex 일꾼의 모델·리뷰·멈춤 규약은 한 글이다(moai-uzhx.2mq). cmux 와 tmux 가
/// `format!` 으로 그대로 싣는다 — 자리마다 다른 명령은 각 절에 남긴다.
const CODEX_WORKER_RULES: &str = r#"### Model

Read `moai models --json` once per round; `<codex>` is its `codex` value, configured by
the person under `[models] codex`. Default example: `gpt-6.1-sol`.
Once per round use `WebSearch` for `OpenAI Codex recommended models <codex>
site:developers.openai.com/codex site:learn.chatgpt.com`, then open the official models
page. Compare the configured name, Codex support and retirement notices. If it is outdated,
tell the person in one line; they change the config. A stronger model existing alone does
not make the configured model outdated. If the config or official page cannot be read,
tell the person; do not guess or change the value.

### Review and the second assignment

Codex tests and commits its work, writes `Review-ready:` as an epic note, and stops.
It waits for the supervisor's review and the second assignment; it does not review itself.

When `Review-ready:` arrives, read its whole note. Recompute the grade from `review_grade` and `review_raise` as the shared epic review rule says; if its proposed grade differs, use the configured result and record the correction and reason in the review issue angle. Pick the review issue up
(`moai -C "<root>" mv <review id> in_progress`) and run a review subagent in the reported
worktree with its configured `review` model and "The review brief" in
`references/worker.md`; refer to that brief, do not copy it here. Once the review has ended and its words are on the review issue, send
"merge and close — review <id> done" with the same file-paste path and fresh input checks.
Leave the review issue open: Codex takes the fixes in and closes it (`worker.md` step 7 and worker.md 10).
Do not clear the conversation between these two assignments. Watch for the final report,
then apply the supervisor's 5 and write `Report-checked:` after the checks pass.

When Codex stalls, follow "When a worker stalls": read that named tab or pane once, tell
the person what stands there, and leave permission prompts and questions to them. The note
monitor is the only repeated read; never poll the screen or discover sessions in a loop.
All of "What never happens" applies to Codex too: no closing, focus changes or typing over
the person's words. Labels do not grant permission to type."#;

/// 선택 스킬 `moai-tmux` 의 SKILL.md — tmux 안에서 도는 감독의 손이다(2026-10-10 사용자 결정, moai-u99i). 고른 사람에게만
/// 심는다(`skill::OPTIONAL`, moai-3r7l).
///
/// **moai-obxm 의 두 결정을 tmux 쓰는 사람에게만 뒤집는다.** "창을 비우는 것은 사람의 몫 — 감독은 칸에 아무것도 치지
/// 않는다" 와 "감독도 에이전트를 띄우지 않는다" 였다. 이제 `$TMUX` 가 서 있으면 감독이 칸을 비우고, 닿지 않은
/// 메시지를 붙이고, 사람이 그러라고 한 뒤에 새 일꾼 칸을 연다. 참인 쪽은 그대로다 — **바이너리는 아무것도 띄우거나
/// 몰지 않고**(이 글은 스킬의 말일 뿐 새 명령이 없다), 헤드리스·`-p`·`--dangerously-*`·권한 모드 바꾸기는 없다.
///
/// **치기 전의 잣대는 하나다 — 입력 칸에 무엇이든 있으면 안 친다.** 옛 5-1 은 사람이 쓰던 초안을 건지느라 480줄이
/// 되었다. 초안인지 자리글(placeholder)인지 못 가르면 있는 것으로 읽고 사람에게 말한다.
///
/// **칸은 언제나 `%id` 로 겨눈다.** Claude 는 짝([`SESSIONS`]), Codex 는 도는 서버의 칸·프로세스에서 찾는다.
/// 사람의 tmux 서버라, 맨 `kill-*` 하나가 그 서버의 모든
/// 세션을 죽인다(2026-09-18). 감독 제 칸·다른 저장소의 칸·시험 서버의 칸에는 치지 않는다.
///
/// **칸 이름표는 칸 사용자 옵션 `@moai` 다.** Claude Code 가 `pane_title` 을 제 화제로 덮어 써서 제목은 못 쓴다.
/// 보일지는 바퀴마다 사람에게 묻고, 그렇다고 하면 **도는 서버의** `pane-border-format` 앞에 붙인다 — 사람의 설정
/// 파일은 안 고친다.
///
/// Claude Code 에만 심는다([`crate::skill::Skill::claude_only`]) — 감독 스킬과 같은 까닭이다.
fn tmux_full() -> String {
    let open_claude = open_pane("<root>", "claude --model <model>");
    let open_codex = open_pane("<root>", "codex --model <codex>");
    format!(
        r#"---
name: moai-tmux
description: Use in Claude Code together with moai-supervise when the supervisor runs inside tmux ($TMUX is set and is not the /tmp/cmux- stand-in that cmux claude-teams sets) — to find a worker's pane from its ListAgents name, label it, clear a reported worker's window, deliver a message SendMessage could not, read why a worker stalled, and open new worker panes once the person says yes. Triggers on "worker pane", "open a worker", "clear the worker", "일꾼 칸", "일꾼 창 열어", "칸 비워".
---

# moai-tmux — the supervisor's hands on the workers' panes

This is the supervisor's (`moai-supervise`) companion **when it runs inside tmux** — `$TMUX`
is set in its shell. Without `$TMUX` none of this applies: the supervisor works through
messages and the person — or, inside cmux or herdr, through `moai-cmux` or `moai-herdr`. Nor does it apply when `$TMUX`
starts with `/tmp/cmux-`: that is cmux's own stand-in (`cmux claude-teams` sets it), and its
`tmux` is cmux in disguise — that is `moai-cmux`'s, or `moai-herdr`'s when `HERDR_ENV` is `1`. The tmux server here is **the
person's own**: every session they have lives on it, and every pane you touch is one they are
looking at.

## What never happens

- **No headless run.** A worker you open is an ordinary interactive `claude` the person can
  see and type into. Never `claude -p`, never a `--dangerously-*` flag, never
  `--permission-mode`. The moai binary launches and drives nothing; this skill is you
  typing tmux commands where the person can watch
- **Nothing is killed.** Never `kill-server`, `kill-session` or `kill-pane`, never `pkill`
  or `killall` aimed at tmux — one bare `kill-server` once took down every session the
  person had (hook rule 4, and the person's own guard hook refuses it too). A worker that
  is done stays open; closing a pane is the person's
- **Only a worker's pane.** Type only into a pane found through the session map below (or
  the Codex process checks in "Codex workers") for a
  worker of this repository — never your own pane (`$TMUX_PANE`), never a session of another
  repository, never a test server's pane. Every call names its pane, `-t <pane>`, as `%N`
- **Never over the person's words.** If a worker's input box holds anything, do not type into
  it — tell the person
- **Never in their place.** A permission prompt or a question in a worker's pane is the
  person's to answer — you read it and tell them; you press no key
- **No pane polling.** Every look at a pane below is one look. A second one comes after your
  next step, as its own call — never a loop and never a `sleep` for screen reads. The Codex
  report monitor reads only this repository's tracker, as "Codex workers" says
- **The person's tmux config file stays theirs.** What you set is on the running server

## Which pane is which worker

`ListAgents` names a session; tmux needs a pane. Claude Code keeps one record per process
under `~/.claude/sessions/`, and the lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
{SESSIONS}
```

- **Read only `alive` rows.** A `dead` row is a record a process left behind — its pid is gone,
  or now belongs to another process (the start time differs)
- `name` is the `ListAgents` name, `pane` the `%N` that `-t` takes — `-` when that session
  is not in tmux or runs on another tmux server than yours (pane ids are counted per server,
  so another server's `%4` is a different pane here), and then this skill has nothing for
  that worker
- **No row at all, and a line saying no record reads alive:** this shell cannot tell live from
  dead — act on no row, and tell the person what it said
- **A session Saycode's daemon started has no pane** — it prints `-`. Its record carries the
  pane the daemon was started from, and typing there would type into that pane, not the
  worker's. **A pane two alive rows name belongs to neither** either — both print `-`, so
  leave both alone
- **A row whose `saycode` is not `-` is a Saycode session.** Inside Saycode (`moai-saycode`) it
  is driven through Saycode, not its pane — you type nothing into it, and only label it
- `cwd` is where the session stands: the root, or one of the worktrees `git worktree list`
  names — wherever they stand. A row standing elsewhere is not a worker of this repository, whatever its name
- `status` is `idle`, `busy` or another word. It has to agree with `ListAgents` where a step
  below asks for `idle`
- Your own row is the one whose pane is `$TMUX_PANE`; a row of yours that prints `-` has no
  pane this skill can use. Inside a session Saycode's daemon started, `$TMUX_PANE` is the
  daemon's pane, handed down — not yours

Run it when a step below needs a pane, and once more just before you type into one — a reading
from earlier in the round may be a worker that has died since (the next section).

## Is the input box empty

{EMPTY_BOX}

**Then do not type. Tell the person which pane holds what, and go on as if this skill were not
here.**

## Label the pane

When you send work (the supervisor's 3), write the worker and the work onto its pane:

    tmux set-option -p -t <pane> @moai '<worker> <id>'

`<id>` is the backlog or epic you sent. Claude Code writes its own topic into the pane title,
so the label lives in the pane option `@moai`. Remove it when that work's report is checked
(the supervisor's 5):

    tmux set-option -p -u -t <pane> @moai

**Showing it is the person's choice, asked once per round.** Ask whether the labels should
show on the pane borders. On a yes, read the running server's two settings:

    tmux show -gv pane-border-format
    tmux show -gv pane-border-status

and put the label in front of the format you read:

    tmux set -g pane-border-format '#{{?@moai,#{{@moai}} ,}}<the value you read>'
    tmux set -g pane-border-status top

Set `pane-border-status` only when it read `off`. If the format you read already starts with
`#{{?@moai,`, it is shown already — leave it. If that value holds a single quote, do not build
the line; tell the person what to add. Never write the person's tmux config file.

## Clear a worker's window

Before you send a worker its next work, you may clear its window (`/clear`) yourself — all of
these first:

1. **Its report is checked** — the supervisor's 5 held all three checks and the
   `Report-checked:` note is written
2. **It reads `idle`** — in `ListAgents` and in its row of the session map
3. **Its input box is empty** (above)

Then:

    tmux send-keys -t <pane> /clear Enter

and, as a separate call, look once: the session map reads `idle` for it and `capture-pane`
shows the cleared screen — the conversation gone, an empty box. Then send with `SendMessage`
as the supervisor's 3 says. **If any condition fails, or the look does not show it cleared,
do not type again** — do what the supervisor's 5 says without tmux: ask the person, or send
to another idle worker. When it was the look that failed, tell the person that `/clear` may
stand typed in that pane's box: pressed later, it would erase the next message sent there.

## When a message does not arrive

When `SendMessage` to a worker fails — an error, no such session — and that worker has a pane
whose input box is empty (above), you may put the message into the box yourself. **A message
held for the person's approval is not one that failed:** that hold is the person's gate, like
a permission prompt, and the held message still arrives once they approve it — pasting it too
skips their gate and hands the worker the same work twice. Tell the person it waits for them
instead. Typed keys submit at every newline, so paste it as one block:

1. Write the message to a file in your scratchpad, with one line at the end naming you — a
   pasted message carries no sender, and the worker reports to the message's `from`. The
   first line stays the message's own, which names the work and the step to start from:
   `from: <your ListAgents name>`
2. Paste and submit it:

       tmux load-buffer -b moai-send <file>
       tmux paste-buffer -p -d -b moai-send -t <pane>
       tmux send-keys -t <pane> Enter

3. **Tell the person** you did, and into which pane

The worker still answers with `SendMessage`. A worker that answered your message by refusing
the work is not a delivery that failed — it comes out of the candidates (the supervisor's 2).

## When a worker stalls

When a `notify_when_idle` notice comes with no report, or the person asks about a worker that
has read `busy` far longer than its work should take, look at its pane once:

    tmux capture-pane -p -t <pane> -S -40

and read why it stopped — a permission prompt, a question (`AskUserQuestion`), an API or
rate-limit error, or a process that ended (a shell prompt where the box was, or under its last
box — a killed Claude Code leaves its last screen behind — or, in a pane you opened, a last line
`Pane is dead (…)` that `remain-on-exit` left under it); whether the session is still alive,
the session map says. **Tell the person** what the pane shows and which pane it is. Do not answer the prompt, do not press a
key, and do not look again in a loop. A process that ended is a dead session: bringing it
back is `moai-recover`, once the person asks for it.

## No idle worker left

When the supervisor's 2 finds no worker, ask the person **once** whether to open new worker
panes, and how many — one question covers several panes. Open a pane only on their yes, or
when they asked you for it. On a yes, for each pane:

{open_claude}

`<root>` is the `root dir` of the supervisor's 2 and `<model>` the model picked in 2-1 — keep
the double quotes, so a path with a space stays one argument. **No other flag.**

{KEPT_PANE}

The pane belongs to the same person — it is their interactive session like any other.

Once it has started (a separate call: `capture-pane` of the new pane shows the `❯` box), look
at `ListAgents` once more. The new row is a worker like any other (the supervisor's 2) — send
to it as in 3. If it does not show yet, look once more after your next step; if a prompt
stands in the new pane (trusting the folder, say), tell the person — it is theirs to answer.

## Codex workers

These are interactive Codex sessions, each in a pane, selected as `Worker: codex` — not
Claude Code subagents. The supervisor remains Claude Code only. The Claude session map
above is not a Codex registry: do not add Codex to `SESSIONS` or expect `ListAgents`,
`SendMessage` or `notify_when_idle` to reach one. Use the epic notes for its reports.

{CODEX_WORKER_RULES}

### Find the Codex pane

On the running server (`$TMUX`), read the panes once:

    tmux list-panes -a -F '#{{pane_id}}<TAB>#{{pane_current_command}}<TAB>#{{pane_current_path}}<TAB>#{{pane_pid}}'

Replace each `<TAB>` with a literal tab. A candidate's `pane_current_command` is `codex`,
and its `pane_current_path` is `<root>` or a worktree named by `git worktree list`.
Resolve path aliases before comparing (on macOS `/tmp` can be `/private/tmp`). A launcher
can leave `pane_current_command` as `node` or a shell such as `zsh`; inspect the pane PID
and two levels of its descendants with
`ps -axo pid=,ppid=,args=` — under the pane's shell an npm install runs `node …/bin/codex`,
which starts the native `codex` — and confirm one by the live PID rule below, not a process
whose arguments merely mention Codex. If you cannot identify a live Codex
process in that pane, do not type. Repeat this check just before each input — an exited
Codex can leave its last frame over a shell. Never use another server's pane ids, your own
`$TMUX_PANE`, or a pane outside this repository.

### Read the Codex input box

Run `python3 "<moai-tmux skill dir>/scripts/codex-pane.py" ready <pane>` immediately
before input, from `<root>`. It checks mode, liveness and the composer and refuses uncertainty,
and it refuses a pane whose current path lies outside the checkouts `git worktree list` names
there. Identify the pane as this repository's first all the same. {CODEX_EMPTY_BOX}

### Open a Codex worker

When no idle Codex worker is left, ask the person **once** whether to open new panes and
how many. Open one only on their yes, or when they asked for it. On a yes:

{open_codex}

{KEPT_PANE}

This is an ordinary interactive session. Read the new pane separately and confirm
the live process and empty composer above. Folder trust and hook trust prompts belong to
the person; tell them what the pane shows. Do not assume cmux's wrapper enabled or trusted
hooks here. The person checks moai in `/hooks`; the worker keeps the five rules even when
no hook stands.

### Clear a reported Codex worker

Only after `Report-checked:` and its work has stopped, run
`python3 "<moai-tmux skill dir>/scripts/codex-pane.py" clear <pane>`. The helper checks
before typing, verifies `/clear` before Enter and checks the fresh composer. If it refuses,
stop and tell the person; a menu, question or permission prompt is theirs.

### Paste the assignment

The helper is `scripts/codex-pane.py` in the moai-tmux skill. Assemble the assignment with
`moai -C "<root>" supervise message <id>`, giving `--model` (`<codex>` and the difficulty), `--effort`,
`--base`, `--root-branch` and `--from` (your ListAgents name) plus the other slots its `--help` lists —
an epic goes from step 2, a backlog item from step 1. Its first line names the absolute path to `references/worker-codex.md`
beside `worker.md` in `moai-supervise`; pass `--steps <that path>` when the skill is not planted under `<root>`. Lines the
repository wrote under `[supervise] extra_lines` in `.moai/config.toml` stand just before `from:`. Save it
under the epic scratch directory. Confirm the fields, those lines included, and the person's approval, then run
`python3 "<moai-tmux skill dir>/scripts/codex-pane.py" send <pane> <file>`; it rechecks
before pasting and before submission. Tell the person which pane received it. "Label the
pane" applies unchanged: set `@moai` on this pane and ask before showing labels.

{REPORT_WATCH}
"#
    )
}

/// 선택 스킬 `moai-saycode` 의 SKILL.md — Saycode 세션 안에서 도는 감독의 손이다(2026-10-10 사용자 결정, moai-l244).
/// 고른 사람에게만 심는다(`skill::OPTIONAL`, moai-3r7l). [`tmux`] 의 짝이고, 꼴도 그것을 따랐다.
///
/// **사람의 결정 넷이 글의 뼈다.** Saycode 와 tmux 가 함께 서면(Saycode 세션도 tmux 안에서 돌아 `$TMUX` 가 선다)
/// Saycode 가 먼저고, tmux 는 Saycode 가 안 대는 일꾼과 Saycode 가 못 하는 것(칸 이름표)에만 쓴다. `happy agent spawn`
/// 으로 일꾼을 여는 것은 사람에게 물은 뒤다 — tmux 의 `split-window` 와 같다. 에이전트·모델·노력은 사람의 것이라
/// `whoami` 의 `spawnModelOptions` 와 견줄 뿐 빠진 값을 지어내지 않는다. 연 일꾼은 권한 묻기를 건너뛰고 돈다
/// (`--dangerously-skip-permissions`, spawn 이 권한 모드를 안 보낸다) — 사람이 허락했고, 물을 때마다 그렇다고 말한다.
///
/// **글의 사실은 2026-10-10 에 이 컨테이너에서 잰 것이다**(moai-l244.xw9 노트). `prompt --wait` 는 메시지가 닿고도
/// `prompt_stalled` 로 실패해서 쓰지 않는다. `wait --until turn-end` 는 저보다 뒤에 끝난 턴만 세어, 보내기 **전에**
/// 백그라운드로 띄운다. 도는 턴 뒤에 보낸 prompt 는 둘째 턴으로 줄을 선다. `prompt <id> /clear` 는 맥락을 비우고 claude
/// 프로세스를 다시 띄워 `ListAgents` 의 이름이 바뀐다 — Saycode id 는 그대로라 그것이 열쇠다. `spawn` 의 worktree 는
/// `.aplus/worktrees/<무작위>` 에 서서 `.worktrees/moai-<id>` 와 안 맞아 안 쓴다.
///
/// **spawn 의 `--model` 은 별칭을 안 받는다**(리뷰 moai-l244) — `validateExplicitSelection` 이 `spawnModelOptions` 의
/// id(`claude-opus-5-5`)만 알아, 2-1 의 `opus` 를 그대로 주면 `invalid_spawn_options` 다. tmux 의 `claude --model opus`
/// 와 달리 그 낱말이 든 첫 id 로 옮긴다. 기다림의 `--timeout 3600000` 은 Bash 의 백그라운드 기본 상한(30분)보다 길어
/// 그 호출에 `timeout` 을 함께 준다.
///
/// **이름과 Saycode id 를 잇지 않는다**(develop 머지, 2026-10-11). 다리였던 `APLUS_SESSION_ID` 는 남의 프로세스 환경을
/// 읽어야 나오는데, 짝([`SESSIONS`])은 그것을 읽지 않는다(moai-p5sz.7q3) — 자동 모드가 막는다. 그래서 두 목록을 가른다:
/// Saycode 로 모는 일꾼은 `happy agent ls --status` 의 줄이고, 감독이 `ListAgents` 에서 세는 것은 짝이 `saycode` 로 표하지
/// 않은 줄뿐이다. 표는 기록의 `entrypoint` 가 `remote_mobile` 인 것이라 두 벌은 겹치지 않는다. 보고는 여전히
/// `SendMessage` 로 오고, 감독은 그것을 보고의 이슈 id 와 `Sent:` 노트(`saycode <id>`)로 일에 잇는다.
///
/// Claude Code 에만 심는다([`crate::skill::Skill::claude_only`]) — 감독 스킬과 같은 까닭이다.
fn saycode_full() -> String {
    format!(
        r#"---
name: moai-saycode
description: Use in Claude Code together with moai-supervise when the supervisor runs inside a Saycode session (SAYCODE_AGENT_ENV is set) — to list the workers' Saycode sessions and their state, send a worker its work and be told when its turn ends, read what it said, clear a reported worker, find a worker stalled on a question or a permission, and open new worker sessions once the person says yes. Triggers on "saycode", "worker session", "open a worker", "일꾼 세션", "일꾼 열어", "세이코드".
---

# moai-saycode — the supervisor's hands on the workers' Saycode sessions

This is the supervisor's (`moai-supervise`) companion **when it runs inside a Saycode
session** — `SAYCODE_AGENT_ENV` is `1` in its shell. Saycode runs each session under its
daemon and lets a session see and drive the others in the same scope directory. The binary
on `PATH` is `happy` (its help calls itself `saycode`). Every `happy agent` verb prints one
JSON line on stdout; on failure it exits 3 with `{{"ok":false,"error":…}}`.

Once, before the round:

    happy agent whoami

If it does not answer `"ok":true`, this skill has nothing here — go on as if it were not
loaded. Its `sessionId` is your own Saycode id, and `spawnsRemaining` and
`spawnModelOptions` are for "No idle worker left".

**Saycode first, tmux second** (the person's decision). A Saycode session often runs inside
tmux too, so `$TMUX` stands as well. A worker that `happy agent ls --status` lists is driven
through this skill. `moai-tmux` (or `moai-cmux` in a cmux tab), where it is planted, is for a
worker Saycode does not list, and for what Saycode cannot do — the pane labels.

## What never happens

- **No headless run.** A worker is an interactive session the person can open in Saycode.
  Never `claude -p`, never `--permission-mode`. The moai binary launches and drives nothing;
  this skill is you typing `happy agent` verbs the person can see in your conversation
- **Never `steer` or `stop` a worker** unless the person asks for it. A response that runs is
  theirs to stop
- **Only a worker of this repository.** Never a session whose `directory` lies outside it, and
  never your own
- **Never a second turn behind a running one.** Do not `prompt` a session whose `state` is
  `responding` or `waiting-input` — the prompt queues as its next turn and runs after what
  runs now, after the person's answer if it waits on one
- **Never in their place.** A pending question, plan approval or permission request is the
  person's to answer — you read it and tell them
- **Never `prompt --wait`.** It fails with `prompt_stalled` after five seconds though the
  message arrived, and a second send runs it twice
- **No polling.** Every look below is one look. What you wait for, a background
  `happy agent wait` tells you — never a loop and never a `sleep`
- **A new session only after the person's yes** ("No idle worker left")

## Which session is which worker

    happy agent ls --status

It answers `{{"sessions":[…],"ok":true}}`, one object per session in Saycode's scope: `id`,
`directory`, `summary`, `state` (`idle`, `responding`, `waiting-input` or `ended`),
`pending` (`askUserQuestion`, `exitPlanMode`, and `permissionRequests` — a count),
`lastAgentText`, `turnEndedAt` and `lastSeq`.

- A worker's row is one whose `directory` is the root or one of the worktrees
  `git worktree list` names. Any other directory is not this repository's
- Skip your own (`whoami`'s `sessionId`) and every `ended` row. An ended session is dead —
  bringing it back is `moai-recover`, once the person asks
- **The Saycode id is the key.** `/clear` restarts a worker's process under the same Saycode
  session: its `ListAgents` name changes, its Saycode id does not. Keep your book of what
  you sent by Saycode id
- `lastSeq` is the cursor of its messages ("Take the report")

The supervisor's 2 picks workers from `ListAgents`, and a Claude Code worker Saycode runs shows
there too. **Nothing pairs a `ListAgents` name with a Saycode id**, so the two lists are kept
apart: a worker driven through Saycode is a row of `happy agent ls --status`, and the
`ListAgents` candidates the supervisor's 2 counts are only those the map below does not mark
`saycode`. The two sets do not overlap, so no worker is counted twice. Claude Code keeps one
record per process under `~/.claude/sessions/`, and the map reads them — `saycode` is the
record's own marker: a session Saycode started (in its app, or by its daemon) carries the
entrypoint `remote_mobile`, a terminal session `cli`. Tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
{SESSIONS}
```

- Read only `alive` rows. `name` is the `ListAgents` name; `saycode` reads `saycode` for a
  session Saycode started and `-` for any other
- A `ListAgents` row the map marks `saycode` is **left out of the supervisor's 2** — that
  worker is counted, sent to and cleared here, by its Saycode id
- A `ListAgents` row whose `saycode` is `-` is not a Saycode session: it goes through
  `moai-tmux` (or `moai-cmux`) where that stands, otherwise through messages and the person,
  as the supervisor's steps say
- **Every Saycode row of this repository is a worker** — a candidate while it reads `idle`
  and the report of the work you last sent it is checked. It may be a `codex` or `gemini`
  worker the person asked for, which `ListAgents` never shows. Its `Sent:` note names it
  `saycode <id>`
- **A report is tied to the work, not to a name.** A Claude Code worker reports with
  `SendMessage`, and its `from:` is a `ListAgents` name nothing pairs with an id — the
  report's `report: <epic>` and the epic's `Sent:` note (`saycode <id>`) say which worker it
  was. A worker that is not Claude Code cannot `SendMessage`; its report is its last turn
  ("Take the report")
- **Never trust `pane` for a Saycode row.** Saycode's daemon hands its own pane down to the
  sessions it starts, so the record names a pane that is not theirs — the map prints `-` for
  a session the daemon started, and, inside tmux or cmux, for a pane two alive rows name

Run each of these when a step below needs it, once.

## Send work

The supervisor's 3, for a worker Saycode lists. Send only to a row that reads `state: idle`
with `askUserQuestion` and `exitPlanMode` false and `permissionRequests` 0.

1. Write the message of the supervisor's 3 to a file in your scratchpad, with one line at
   the end naming you — a prompt carries no sender, and the worker reports to the message's
   `from`. The first line stays the message's own, which names the work and the step to
   start from: `from: <your ListAgents name>`
2. Note the worker's `lastSeq` from `ls --status`
3. Start the wait **in the background** (Bash `run_in_background`), before you send:

       happy agent wait <id> --until turn-end --timeout 3600000

   `wait` counts only a turn that ends after it started. Started after the prompt, it can miss
   a short turn and block until its timeout. Give that Bash call a `timeout` above the wait's
   own, `3660000` — Bash stops a background command after 30 minutes unless told otherwise,
   and a stopped wait is neither of the two endings below
4. Send it, without `--wait`:

       happy agent prompt <id> "$(cat <file>)"

   It answers `"ok":true` with `delivered: true` once Saycode took it. On `"ok":false` it did
   not go — do not send it again blind; tell the person

The `Sent:` note of the supervisor's 3 names the worker as `saycode <id>` — a `/clear` renames
it in `ListAgents` but not here, so a supervisor that starts again finds it. Leave `notify_when_idle`
out: the background wait ending is the notice that the turn ended. It ends `satisfied` when
the turn ended, or `wait_timeout` after an hour — then look once with `ls --status`, and start
another wait only while the row still reads `responding`.

## Take the report

The report still comes by `SendMessage`, `report: <epic>` at its head, as the supervisor's 4
says. When the wait ended and no report came, read what the worker said, once:

    happy agent read <id> --since <the lastSeq you noted>

It holds the worker's messages only — not your prompt, and a step that only ran tools has
empty text. A worker that asked its person something is in "When a worker stalls". A worker
that is not Claude Code cannot `SendMessage`: its report is this last turn — check it as the
supervisor's 5 says.

## Clear a worker

Before you send a worker its next work, you may clear it yourself — all of these first:

1. **Its report is checked** — the supervisor's 5 held all three checks and the
   `Report-checked:` note is written
2. **Its row reads `idle`** in `ls --status`, with `askUserQuestion` and `exitPlanMode` false
   and `permissionRequests` 0
3. **The person is not talking to it.** You cannot see the box where they type in Saycode —
   if they said they are working with that worker, do not clear it

Then:

    happy agent prompt <id> /clear

and, as a separate call, look once with `ls --status`: it should read `idle`. Until it does,
send it nothing — look again after your next step. The context is gone
and its process started again, so its `ListAgents` name has changed; its Saycode id is the
same, and "Send work" needs no name. **If any condition fails, do not clear it** — do what the supervisor's 5 says:
ask the person, or send to another idle worker.

## When a worker stalls

When the wait ends with no report, or the person asks about a worker, look at its row in
`ls --status` once:

- **`waiting-input`** — `askUserQuestion` or `exitPlanMode` is true, or `permissionRequests`
  is above 0: the worker waits on its person. Read the question once — `lastAgentText`, or

      happy agent read <id> --last 3

  and **tell the person** which session (its id and `summary`) waits for what. Do not answer it
  and do not prompt that session
- **`ended`** while your work was out — the session died. Bringing it back is
  `moai-recover`, once the person asks
- **`responding`** far longer than the work should take — read its last messages once,
  `happy agent read <id> --last 5`, and tell the person what they show

To be told when a worker starts waiting, without polling, start in the background, with the
same Bash `timeout` as in "Send work":

    happy agent wait <id> --until waiting-input --timeout 3600000

## No idle worker left

When the supervisor's 2 finds no worker, ask the person **once** whether to open new worker
sessions, and how many — one question covers several. Open one only on their yes, or when
they asked you for it. The question says, for each session:

- it opens as a Saycode session in the root and shows in Saycode's session list — not under
  this conversation
- **it runs with permission prompts bypassed.** Saycode starts it with
  `--dangerously-skip-permissions`, and spawn sends no permission mode. The person allowed
  that on 2026-10-10; say it every time anyway
- it uses one of your spawn budget — `whoami`'s `spawnsRemaining`, failed attempts included

**Agent, model and effort are the person's.** They may name a worker that is not Claude Code
(`codex`, `gemini`). Take exactly what they name, check it against `whoami`'s
`spawnModelOptions` (each `agent` with its `models`, each model with the `efforts` it takes),
and never fill in a value they left out — leave that flag off. When they name nothing, it is
`claude` with the model picked in the supervisor's 2-1. Spawn takes no alias — `--model opus`
fails as an unknown model — so `<model>` is the first id under `claude` in `spawnModelOptions`
that carries that word (`claude-opus-…` for `opus`); when none does, leave `--model` off.

On a yes, for each session:

    happy agent spawn --prompt "$(cat <file>)" --agent <agent> --model <model> --effort <effort>

`<file>` is the message of "Send work" with its `from:` line — the first prompt **is** the
assignment. Drop `--effort` when no effort was named. **No other flag.** Saycode's own
worktree lands in `.aplus/worktrees/<random name>`, not where the worker's steps put it; without
one the session starts in the root and makes its worktree itself. Right after it answers with
the new session's `sessionId`, start the background wait of "Send work" on it — its first turn ends on
its own.

- `invalid_spawn_options` — ask the person again. Never fall back to another agent or model
- `spawn_limit_exceeded` — the budget is spent; tell the person, with `whoami`'s
  `budgetResetsAt`
- `spawn_depth_exceeded` — this session cannot open sessions; tell the person

A new Claude Code worker shows in `ListAgents` too, and the map marks it `saycode`, so the
supervisor's 2 leaves it out there. A worker that is not Claude Code reports through its last
turn ("Take the report").
"#
    )
}

/// cmux 의 빈 입력 칸 잣대 — `moai-cmux` 와 `moai-recover` 가 `format!` 으로 같은 글을 싣는다([`EMPTY_BOX`] 와 같은
/// 까닭이다, moai-o9je). 사람 결정(2026-10-10)대로 cmux 의 `surface.input_state` 가 읽은 것을 그대로 쓴다 — cmux 가
/// 화면에서 Claude Code 의 입력 줄(`❯` 와 `─` 두 줄 사이)을 읽고, 흐린 자리글을 초안과 가른다. tmux 처럼 `-e` 로 색을
/// 받아 손으로 가르는 글은 cmux 에 없다(`read-screen` 은 색을 안 낸다).
///
/// **초안 가드에 기대지 않는다.** `paste`·`send` 는 초안 앞에서 스스로 멈추지만, 그 거절은 `blocks_typing` 에 서고 그것은
/// cmux 의 Claude 훅이 `agent` 를 채운 surface 에서만 참이다(v0.65.0 소스) — 훅 없이 띄운 `claude` 는 `state` 가 `draft`
/// 여도 막히지 않는다. 그래서 `state` 를 스스로 읽는다. 가드는 둘째 울타리다.
///
/// **잣대는 값으로 적고 JSON 글자로 적지 않는다**(리뷰 moai-p5sz.tkn) — `cmux rpc` 는 Foundation 의 pretty JSON 이라
/// 콜론 앞에 빈칸이 선다(`"state" : "empty"`). `"state": "empty"` 를 글자째 찾으면 어떤 칸도 비지 않는다.
/// `waiting_on_human` 은 화면이 아니라 cmux 훅이 적은 때(`lifecycle == needsInput`)라 API 오류·끊긴 차례 뒤에도 참으로
/// 남는다(v0.65.0 `TerminalController+SurfaceInputState.swift`) — 막는 쪽으로만 틀리니 잣대로 두되, 뜻은 그대로 적는다.
///
/// **`state` 는 화면만 읽는다 — 그 탭의 세션이 살아 있는지는 짝이 댄다**(리뷰 moai-p5sz.tkn). cmux 는 화면의 마지막
/// `❯`+NBSP 줄을 입력 칸으로 읽어서(`AgentPromptInputState.swift`, "callers should only act on the result for a surface
/// known to run an agent"), 죽은(OOM·SIGKILL) Claude Code 가 남긴 마지막 칸 아래에 셸 프롬프트가 선 탭도 `empty` 다.
/// 거기에 `paste --submit` 하면 메시지나 되살리기 글이 셸의 명령으로 돈다. `SendMessage` 가 "no such session" 으로
/// 실패한 때가 바로 그 일꾼이 죽은 때다. 그래서 치기 바로 전에 짝을 다시 돌려 그 세션이 그 탭에서 `alive` 인지 본다.
pub const CMUX_EMPTY_BOX: &str = r#"    cmux rpc surface.input_state '{"surface_id":"<surface>"}'

cmux reads Claude Code's input box off that surface's screen. The box is **empty** only when
the answer's `state` is `empty` and its `waiting_on_human` is `false`, and the session map, run
again just before, still reads that session `alive` in that tab — cmux reads the screen alone,
and a tab whose Claude Code has ended can still show its last box, and read `empty`, while a
shell has the keyboard. `draft` is text someone typed or pasted — the person's, even a half-typed
word. `dialog` is a prompt or a menu standing where the box was. `unknown` is a screen cmux
cannot read as Claude Code's — a shell prompt, a process that ended. `waiting_on_human` is cmux's
note that the session last asked the person something — a permission prompt, a question — and
it can stay `true` after an API error or an interrupt. None of these is a box to type into, and
neither is an error or an answer without `state`."#;

/// Codex 보고만 트래커에서 기다린다. 두 손(cmux·tmux)이 같은 스크립트를 싣는다(moai-uzhx.yv8).
pub const REPORT_WATCH: &str = r#"### Watch the epic for the Codex report

Before sending, record the latest `journal[].ts` of `moai -C "<root>" show <epic> --json`
(an empty journal uses `1970-01-01T00:00:00Z`). Arm a `Monitor` with
`moai -C "<root>" watch <epic> --since <timestamp>`; it prints one JSON event containing
`head`, `ts`, and a resumable `cursor`. It returns immediately for a matching existing
note — `--since` is inclusive, so an event at the recorded timestamp may be a note you
already handled: check it, and if so re-arm with its `cursor`. To continue, start the next monitor with `--cursor <cursor>`. Keep the cursor on
expiry; identical notes in the same second are one event. A failed read is an alert.
Watch the backlog until `Unfolded:`, then watch its new epic from the beginning. On
`Decision needed:` ask the person, on `Review-ready:` start review, and on `report:`
check the final report and write `Report-checked:`. Never poll the worker screen."#;

/// 화면을 읽은 뒤의 Codex 입력창 잣대 — 읽는 명령은 각 손이 앞에 둔다(moai-uzhx.yv8).
pub const CODEX_EMPTY_BOX: &str = r#"The lowest current composer starts with `›` (U+203A) and an ordinary space (U+0020).
Its empty placeholder is `Ask Codex to do anything`. A past user message also starts with
`›`: read the bottom input area, not any matching line in the conversation.

The placeholder alone is not an idle box. During a response it can remain visible beside
`Working` and a spinner; a past `Worked for …` is different. Do not type while a current
response, draft (including continued lines), approval prompt, unanswered question, slash
menu or work directory menu is visible. A cropped or contradictory screen is the person's:
do not type; tell them which tab or pane and what could not be read.

Codex is absent from the Claude session map. Just before typing, re-read the process list
and check a live Codex PID: use cmux top's `cmux_process_pids`, tmux's `pane_pid` and
its process tree, or herdr's `pane process-info` (its `argv`), with `ps -p <pid> -o args=`. Check the first executable's basename is
`codex`; a truncated `comm` or a child such as `codex-code-mode-host` is not that proof, nor
is an npm install's `node …/bin/codex` launcher — the native `codex` it starts is.
Require that PID, a clear empty composer and the completed report checked by the supervisor
(or a fresh startup screen before its first assignment) together. A shell under a dead
Codex's old composer is not a box to send work into.

cmux's `surface.input_state` can partly recognize Codex drafts and dialogs, and guards can
refuse a paste. They can also leave stale lifecycle values, miss questions or menus, or read
`empty` while Codex is working. Do not use that state as the Codex idle test and do not rely
on a paste refusal to protect a draft: a fresh unregistered agent can accept text over it.
If any check is unclear or any input is refused, do not type again; ask the person."#;

/// 선택 스킬 `moai-cmux` 의 SKILL.md — cmux 안에서 도는 감독의 손이다(2026-10-10 사용자 결정, moai-p5sz). `moai-tmux`
/// ([`tmux`])의 cmux 짝이라 그 글과 결정을 그대로 옮긴다 — 칸을 비우고, 닿지 않은 메시지를 붙이고, 사람이 그러라고 한
/// 뒤에 새 일꾼 칸을 연다. 바이너리는 아무것도 띄우거나 몰지 않고(새 명령이 없다), 헤드리스·`-p`·`--dangerously-*`·
/// 권한 모드 바꾸기는 없다. 고른 사람에게만 심는다(`skill::OPTIONAL`, 표식 `CMUX_SURFACE_ID`).
///
/// **cmux 0.65.0 이 바닥이다**(2026-10-11 사용자 결정). 사람이 고른 길 — 짝의 `top`, 붙이기의 `paste --submit`, 빈 칸
/// 판정의 `surface.input_state` — 이 모두 그 판에서 처음 섰다(v0.63.2·v0.65.0·main 소스를 견줌, moai-p5sz.6uv 노트).
/// 그래서 첫 절이 `cmux capabilities` 로 판을 한 번 잰다. 옛 판에서는 아무것도 안 하고 사람에게 말한다 — 옛 판에는
/// surface 를 믿고 이을 길이 없다(`tree` 의 tty 는 낡은 값이 섞이고, 프로세스 환경을 손수 읽는 것은 자동 모드가 막는다).
///
/// **tmux 가 이긴다.** cmux 탭 안에서 tmux 를 돌리면 `$TMUX` 와 `CMUX_SURFACE_ID` 가 함께 서는데, 그 셸에서 친 것은 tmux
/// 칸으로 간다 — 그때는 `moai-tmux` 이고 이 글은 서지 않는다. 짝([`SESSIONS`])도 같은 차례로 칸을 고른다. 다만
/// `/tmp/cmux-` 로 여는 `$TMUX` 는 cmux 가 세운 가짜라 cmux 다(moai-xpa8.1vt, 까닭은 [`SESSIONS`]). 단 `HERDR_ENV` 가 `1` 이면 herdr 다(moai-0gl4).
///
/// **surface 는 언제나 짝에서 찾은 UUID 로, `--surface` 를 붙여 겨눈다.** 빼면 cmux 가 `CMUX_SURFACE_ID`(감독 제 탭)에
/// 친다. `surface:N` 은 cmux 가 물을 때마다 짓는 이름이라 다시 서면 안 남는다. 닫기(`close-*`)·`--force`·포커스 옮기기는
/// 하지 말라는 줄에만 선다 — `the_cmux_skill_touches_only_named_surfaces` 가 cmux 를 부르는 줄을 하나하나 잰다.
///
/// **v0.65.0 소스로 잰 덫 둘**(리뷰 moai-p5sz.tkn). `paste` 는 `--` 뒤의 `-` 를 글자로 읽는다 — stdin 은 `--` 앞의 홀로 선
/// `-` 일 때만 읽으니(`CMUXCLI+Paste.swift` 의 `parsePasteCommandArguments`), `--submit -- -` 는 메시지 대신 `-` 한 자를
/// 쳐 넣고 누른다. 이름표의 CLI 낱말 `rename-tab`·`tab-action` 은 부르는 쪽의 `$CMUX_WORKSPACE_ID` 를 함께 실어(`runTabAction`),
/// 서버가 그 워크스페이스에서 surface 를 찾다가 다른 워크스페이스의 일꾼 탭을 "Tab not found" 로 거절한다 — `rpc
/// tab.action` 에 `surface_id` 만 주면 서버가 surface 로 워크스페이스를 찾는다. `new-split` 도 같은 꼴로 세션이 선 때의
/// `$CMUX_WORKSPACE_ID` 를 싣고, 칸 하나가 160pt 아래로 줄 자리에서는 split 을 거절한다(`Workspace+SplitSpace.swift`) —
/// 감독 곁에 한 줄로 쪼개는 새 칸은 대여섯에서 막히니, 거절되면 더 열지 않는 갈래를 글이 든다.
///
/// **cmux 0.65.0 실기로 잰 것**(2026-10-11, moai-p5sz.6uv). 글의 줄을 그대로 쳐서 —
///
/// - `new-split --command` 는 `OK surface:<n> (<UUID>) workspace:<n> (<UUID>)` 를 내고 포커스를 안 뺏으며 `cd` 가 먹는다.
///   짝은 새 세션을 그 UUID 에 잇는다
/// - 갓 뜬 Claude 의 흐린 자리글(`Try "…"`)이 선 칸과 `/clear` 뒤의 칸은 `state` 가 `empty`, 친 초안은 `draft` 다. 부분
///   슬래시 명령(`/cle`)도 `draft` 라 `/clear` 를 두 번에 나눠 치면 둘째 앞에서 칸이 초안이 된다 — 한 번에 친다
/// - 초안 앞의 `paste` 는 "nothing was sent" 로 1 을 낸다(cmux 의 Claude 훅이 선 탭). 여러 줄 `paste --submit` 은 한 덩이로
///   제출된다. `send … '/clear\n'` 은 치고 눌러 대화를 비운다. `equalize_splits` 는 `equalized: true` 다
/// - `rpc tab.action` 의 이름은 Claude 의 차례가 도는 동안에도 남고, `clear_name` 이 Claude 의 제목으로 돌려놓는다. 그런데
///   Claude 의 제목은 한 꼴이 아니다 — 갓 뜨면 `Claude Code`, 차례 뒤에는 화제를 글리프 없이도 쓴다. cmux 는 사람이 준
///   이름을 따로 대지 않는다(`tree`·`surface.list` 모두 `title` 하나). 그래서 제목 글자로 사람의 이름을 가리던 규칙을
///   걷고, 바퀴마다 묻는 질문에 그 사실을 담고, 걷기 직전 제목이 이름표 꼴일 때만 걷는다
/// - `kill -9` 로 죽인 탭은 마지막 화면을 남긴다(그때는 zsh 의 `%` 가 칸에 서서 `draft` 로 읽혔다). 짝은 그 줄을 `dead`·`-`
///   로 내니, 빈 칸 판정이 짝을 새로 보게 한 리뷰의 고침이 이 자리를 막는다. 깨끗한 `/exit` 뒤에는 `unknown` 이다
/// - 못 잰 것: 권한 물음의 `waiting_on_human`, `dialog` — 열린 대화상자에서는 cmux 가 홀로 선 키도 거절해 `--force` 없이
///   닫을 길이 없어 시험 탭에 띄우지 않았다
///
/// Claude Code 에만 심는다([`crate::skill::Skill::claude_only`]) — 감독 스킬과 같은 까닭이다.
fn cmux_full() -> String {
    format!(
        r#"---
name: moai-cmux
description: Use in Claude Code together with moai-supervise when the supervisor runs inside cmux (CMUX_SURFACE_ID is set, HERDR_ENV is not 1, and $TMUX is not set or is the /tmp/cmux- stand-in that cmux claude-teams sets) — to find a worker's surface from its ListAgents name, label its tab, clear a reported worker's window, deliver a message SendMessage could not, read why a worker stalled, and open new worker splits once the person says yes. Triggers on "worker surface", "worker tab", "open a worker", "clear the worker", "일꾼 탭", "일꾼 창 열어", "탭 비워".
---

# moai-cmux — the supervisor's hands on the workers' surfaces

This is the supervisor's (`moai-supervise`) companion **when it runs inside cmux** —
`CMUX_SURFACE_ID` is set in its shell and `$TMUX` is not. A `$TMUX` that starts with
`/tmp/cmux-` counts as not set: it is cmux's own stand-in, which cmux's `claude-teams` sets for
Claude Code's agent teams, and the `tmux` on that `PATH` is cmux in disguise — it passes
`set-option` by and refuses `load-buffer`. Inside a real tmux — one running in a cmux tab
included — what you type goes to tmux: that is `moai-tmux`, and none of this applies.
**Inside herdr** — `HERDR_ENV` is `1` in its shell and `$TMUX` is not set or is that stand-in, a herdr
run in a cmux tab included — what you type goes to herdr:
that is `moai-herdr`, and none of this applies either. A real tmux inside herdr (any other `$TMUX`) is `moai-tmux`'s.
Outside tmux, herdr and cmux none of this applies: the supervisor works through messages
and the person alone. The cmux app here is **the person's own**: every workspace they have lives
in it, and every surface you touch is a tab they are looking at.

cmux's words: a window holds workspaces (the rows of its sidebar), a workspace holds panes (its
splits), and a pane holds surfaces (the tabs of that split). A surface is one terminal — what you
read and what you type into.

## First, the version

This needs cmux 0.65.0 or later. Look once, at the start of the round:

    cmux capabilities

If its `methods` do not list `surface.input_state`, the cmux here is older: tell the person once
that `moai-cmux` needs cmux 0.65.0 or later, and go on as if this skill were not here. Updating
restarts cmux, and with it every session inside — yours too — so when is theirs to choose. If it
prints an error instead of a `methods` list — a socket it cannot reach, a sandbox — that says
nothing about the version: tell the person what it said, and go on as if this skill were not here.

## What never happens

- **No headless run.** A worker you open is an ordinary interactive `claude` the person can
  see and type into. Never `claude -p`, never a `--dangerously-*` flag, never
  `--permission-mode`. The moai binary launches and drives nothing; this skill is you
  typing cmux commands where the person can watch
- **Nothing is closed.** Never `close-surface`, `close-workspace` or `close-window`, never
  `respawn-pane`, never `pkill` or `killall` aimed at cmux. A worker that is done stays open;
  closing a tab is the person's
- **Never `--force`.** cmux refuses to type into a Claude Code box that holds someone's words or a
  dialog — but only for a session its own Claude hook knows, which is why you read the box
  yourself first — and `--force` skips that refusal. A refusal is an answer — tell the person
- **Only a worker's surface.** Type only into a surface found through the session map below,
  or the Codex process check in "Codex workers", for this repository — never your own
  (`$CMUX_SURFACE_ID`), never a session of another
  repository. Every call names its surface by UUID, `--surface <surface>`: left out, cmux types
  into your own tab, and a `surface:N` name is handed out as asked for and does not outlive a
  restart
- **What the person looks at stays theirs.** No `focus-*`, no `select-workspace`, no
  `--focus true` — a split you open does not take focus
- **Never over the person's words.** If a worker's input box holds anything, do not type into
  it — tell the person
- **Never in their place.** A permission prompt or a question in a worker's tab is the
  person's to answer — you read it and tell them; you press no key
- **No polling of screens or sessions.** Every look below is one look. A second one comes after your next step, as
  its own call — never a loop, never a `sleep`, never `wait-for`
  (the Codex epic-note monitor below reads the tracker only)
- **The person's cmux settings stay theirs.** No `reload-config`, `themes`, `set-hook` or
  `bind-key`

## Which surface is which worker

`ListAgents` names a session; cmux needs a surface. Claude Code keeps one record per process
under `~/.claude/sessions/`, and the lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
{SESSIONS}
```

- **Read only `alive` rows.** A `dead` row is a record a process left behind — its pid is gone,
  or now belongs to another process (the start time differs)
- `name` is the `ListAgents` name, `pane` the surface UUID that `--surface` takes. cmux itself
  answers which processes run in which surface (`cmux top`). It is `-` when that session is not
  in a cmux tab of yours — another terminal, or tmux, tmux inside a cmux tab included — when it
  shares its tab with another live session, or when cmux gave no answer (a line on its own says
  so), and then this skill has nothing for that worker. A session started with cmux's
  `claude-teams` is matched like any other: the tmux its record carries is the stand-in's
  answer, not a tmux pane, so the map leaves it out
- **No row at all, and a line saying no record reads alive:** this shell cannot tell live from
  dead — act on no row, and tell the person what it said
- **A row whose `saycode` is not `-` is a Saycode session** — one Saycode started, so its pane
  is `-`. Inside Saycode (`moai-saycode`) it is driven through Saycode, not a tab
- `cwd` is where the session stands: the root, or one of the worktrees `git worktree list`
  names — wherever they stand. A row standing elsewhere is not a worker of this repository, whatever its name
- `status` is `idle`, `busy` or another word. It has to agree with `ListAgents` where a step
  below asks for `idle`
- Your own row is the one whose pane is `$CMUX_SURFACE_ID`

Run it when a step below needs a surface, and once more just before you type into one — a
reading from earlier in the round may be a worker that has died since (the next section).

## Is the input box empty

{CMUX_EMPTY_BOX}

**Then do not type. Tell the person which tab holds what, and go on as if this skill were not
here.**

## Label the tab

When you send work (the supervisor's 3), you may write the worker and the work onto its tab.
**Ask the person once per round** whether worker tabs should carry labels — unlike a pane option
in tmux, a label replaces the tab's name where they look, a name they gave it included. On a yes:

    cmux rpc tab.action '{{"surface_id":"<surface>","action":"rename","title":"<worker> <id>"}}'

`<id>` is the backlog or epic you sent. Go through `rpc`, not `rename-tab`: the CLI's tab words
add your own workspace to the call, and cmux then cannot find a worker tab that stands in
another workspace. A name given this way stays over the title Claude Code keeps writing
(`✳ <topic>`) until it is taken off. Take it off when that work's report is checked (the
supervisor's 5):

    cmux rpc tab.action '{{"surface_id":"<surface>","action":"clear_name"}}'

**A tab the person named stays theirs.** cmux does not say whether a tab's name came from the
person: its title is one field, and Claude Code's own title takes several forms — `Claude Code`
on a fresh session, then the topic of the conversation, with or without a status glyph (`✳`, a
spinner frame such as `◑`). So the round's question says it plainly, and a tab whose name the
person tells you is theirs gets no label. Before you take a label off, read the title once more —
`cmux --id-format both tree --all` prints each surface's title, in quotes, beside its UUID — and
take it off only while it still reads a label: `<worker> <id>`, that tab's worker and a backlog
or epic id, yours or one a supervisor before you left. Any other title is a name someone gave the
tab after your label, and `clear_name` would erase it. Rename no workspace: the names in the
sidebar are the person's.

## Clear a worker's window

Before you send a worker its next work, you may clear its window (`/clear`) yourself — all of
these first:

1. **Its report is checked** — the supervisor's 5 held all three checks and the
   `Report-checked:` note is written
2. **It reads `idle`** — in `ListAgents` and in its row of the session map
3. **Its input box is empty** (above)

Then:

    cmux send --surface <surface> -- '/clear\n'

To `send`, `\n` is the Enter key: this types `/clear` and presses it, in one call. Then, as a
separate call, look once: the session map reads `idle` for it and

    cmux read-screen --surface <surface> --lines 20

shows the cleared screen — the conversation gone, an empty box. Then send with `SendMessage`
as the supervisor's 3 says. **If any condition fails, cmux refuses to type, or the look does not
show it cleared, do not type again** — do what the supervisor's 5 says without cmux: ask the
person, or send to another idle worker. When it was the look that failed, tell the person that
`/clear` may stand typed in that tab's box: pressed later, it would erase the next message
sent there.

## When a message does not arrive

When `SendMessage` to a worker fails — an error, no such session — and that worker has a surface
whose input box is empty (above), you may put the message into the box yourself. **A message
held for the person's approval is not one that failed:** that hold is the person's gate, like
a permission prompt, and the held message still arrives once they approve it — pasting it too
skips their gate and hands the worker the same work twice. Tell the person it waits for them
instead. Typed keys submit at every newline, so paste it as one block:

1. Write the message to a file in your scratchpad, with one line at the end naming you — a
   pasted message carries no sender, and the worker reports to the message's `from`. The
   first line stays the message's own, which names the work and the step to start from:
   `from: <your ListAgents name>`
2. Paste and submit it — the lone `-` reads the file from stdin; after a `--` it would be pasted
   as the text itself:

       cmux paste --surface <surface> --submit - < <file>

   It goes in as one paste, and cmux presses the key that submits it. If cmux refuses —
   someone's words or a dialog in the box — do not try again. If it warns that the text was
   pasted but the submit key was not sent, do not paste again either: the message stands in
   that box unsent
3. **Tell the person** you did, and into which tab — and, after that warning, that the message
   waits there unsent

The worker still answers with `SendMessage`. A worker that answered your message by refusing
the work is not a delivery that failed — it comes out of the candidates (the supervisor's 2).

## When a worker stalls

When a `notify_when_idle` notice comes with no report, or the person asks about a worker that
has read `busy` far longer than its work should take, look at its tab once:

    cmux read-screen --surface <surface> --lines 40

and read why it stopped — a permission prompt, a question (`AskUserQuestion`), an API or
rate-limit error, or a process that ended (a shell prompt where the box was, or under its last
box). The input box check above gives a hint when you have it: `waiting_on_human` says the
session last asked the person something — it can outlast an API error, so the screen decides —
and `unknown` is a screen that is no longer Claude Code's; whether the session is still alive,
the session map says. **Tell the person** what the tab
shows and which tab it is. Do not answer the prompt, do not press a key, and do not look again
in a loop. A process that ended is a dead session: bringing it back is `moai-recover`, once
the person asks for it.

## No idle worker left

When the supervisor's 2 finds no worker, ask the person **once** whether to open new worker
tabs, and how many — one question covers several. Open one only on their yes, or when they
asked you for it. On a yes, for each:

    cmux --id-format both new-split right --surface "$CMUX_SURFACE_ID" --command 'cd "<root>" && claude --model <model>'

`<root>` is the `root dir` of the supervisor's 2 and `<model>` the model picked in 2-1. **No
other flag** on `claude`. If `<root>` contains `!`, do not build this command: tell the person the path, because the destination interactive shell can expand it. Keep the double quotes around `<root>` inside the single ones;
write each `'` in the path as `'\''` there. It prints `OK surface:<n> (<UUID>) workspace:<n> (<UUID>)` — the first
UUID is the new surface, the second your workspace. `--command` is typed into the new tab's
shell, so the shell stays when `claude` exits and what it said stays readable, and the split
does not take focus. **If cmux refuses the split** — no space for a new pane, as every split
lands in your row, or it cannot find your tab in the workspace this session started in — open
no more: tell the person how many opened and what it said. When all are open, even the splits
out once:

    cmux rpc workspace.equalize_splits '{{"workspace_id":"<workspace UUID>"}}'

The tab belongs to the same person — it is their interactive session like any other.

Once it has started (a separate call: the input box check above reads `empty` for the new
surface), look at `ListAgents` once more. The new row is a worker like any other (the
supervisor's 2) — send to it as in 3. If it does not show yet, look once more after your next
step; if a prompt stands in the new tab (trusting the folder, say), tell the person — it is
theirs to answer.

## Codex workers

A Codex worker is an interactive session in a tab, not a Claude review subagent. Use this
path when the assignment says `Worker: codex`. The Claude session map above has no Codex
records: do not add them to it or try to resume them through `moai-recover`.

{CODEX_WORKER_RULES}

### Find the Codex surface

Read `cmux --json --id-format both top --all` once. For each surface's `cmux_process_pids`,
check `ps -p <pid> -o args=`: the first executable's basename must be `codex`, including a
full path ending in `/codex`. `comm` can be truncated; host processes and temporary children
are not the Codex session. This script prints `surface<TAB>pid<TAB>cwd` for candidates.
Save it in the scratchpad and run `bash "<script>" "<root>"`:

```sh
python3 - "$1" <<'MOAI_CODEX_SURFACES'
import collections, json, os, pathlib, shlex, subprocess, sys
def output(*args):
    return subprocess.check_output(args, text=True).strip()
try:
    top = json.loads(output("cmux", "--json", "--id-format", "both", "top", "--all"))
    root = os.path.realpath(sys.argv[1])
    worktrees = output("git", "-C", root, "worktree", "list", "--porcelain", "-z")
    allowed = {{root}} | {{os.path.realpath(x[9:]) for x in worktrees.split("\0") if x.startswith("worktree ")}}
    surfaces = collections.defaultdict(set)
    def walk(value):
        if isinstance(value, dict):
            if value.get("kind") == "surface":
                for pid in value.get("cmux_process_pids") or []:
                    surfaces[pid].add(value["id"])
            for child in value.values():
                walk(child)
        elif isinstance(value, list):
            for child in value:
                walk(child)
    walk(top)
    candidates = collections.defaultdict(list)
    for pid, tabs in surfaces.items():
        if len(tabs) != 1:
            continue
        try:
            args = output("ps", "-p", str(pid), "-o", "args=")
            try:
                first = shlex.split(args)[0]
            except (ValueError, IndexError):
                first = args.split(" ")[0]
            if pathlib.Path(first).name != "codex":
                continue
            if sys.platform.startswith("linux"):
                cwd = os.path.realpath(f"/proc/{{pid}}/cwd")
            else:
                names = output("lsof", "-a", "-p", str(pid), "-d", "cwd", "-Fn").splitlines()
                cwd = os.path.realpath(next(x[1:] for x in names if x.startswith("n")))
            if cwd in allowed:
                candidates[next(iter(tabs))].append((pid, cwd))
        except (OSError, ValueError, StopIteration, subprocess.CalledProcessError):
            continue
    emitted = False
    for surface, rows in candidates.items():
        if len(rows) == 1:
            pid, cwd = rows[0]
            print(f"{{surface}}\t{{pid}}\t{{cwd}}")
            emitted = True
    if not emitted:
        print("No verified Codex surface; do not type", file=sys.stderr)
except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
    print(f"Codex surface check failed: {{error}}; do not type", file=sys.stderr)
    sys.exit(1)
MOAI_CODEX_SURFACES
```

Run from the supervisor's repository root. Only its root and paths named by `git worktree
list` qualify; check the `cwd` column and skip your own surface. A missing, ambiguous or
unreadable process is no candidate. A live PID says where Codex runs, not that it is idle.
Re-run this check just before each input; never trust a tab title or an earlier PID.

### Open a Codex worker

Ask once before opening new tabs, as above. On a yes, open an ordinary interactive Codex:

    cmux --id-format both new-split right --surface "$CMUX_SURFACE_ID" --command 'cd "<root>" && codex --model <codex>'

If `<root>` contains `!`, do not build this command: tell the person the path, because the destination interactive shell can expand it. Keep the double quotes around `<root>` inside the single ones; write each `'` in the path
as `'\''` there. Keep the returned surface UUID. The same split refusal rule applies: stop opening and tell
the person. Read its startup screen in a separate call; folder trust, hooks trust and any
permission prompt belong to the person. The first assignment can use a verified fresh box.

### Is the Codex input box empty

    cmux read-screen --surface <surface> --lines 40

{CODEX_EMPTY_BOX}

### Clear the Codex window

Only after `Report-checked:` and a verified live Codex with an empty idle box, type the
command text, without assuming a newline is Enter:

    cmux send --surface <surface> -- '/clear'

Read the screen once, then send an explicit Enter in a separate call:

    cmux read-screen --surface <surface> --lines 40
    cmux send-key --surface <surface> enter
    cmux read-screen --surface <surface> --lines 40

Before the Enter, the composer holds `/clear` and nothing else — if it does not, stop and
tell the person. Never guess an Enter count. Require a fresh screen in the same cwd and an
empty composer before assigning work.
An unexpected menu, question or permission prompt belongs to the person: tell them which
tab shows it, and read the screen again after they answer. If a command remains typed, a
screen is cropped, or cmux refuses any input, stop and tell the person. Do not resend the
command or paste the work over it.

### Paste the assignment

Use the supervisor's `message()` assignment fields, with `<codex>` as the model in `Model:`
(not a Claude model), plus `Worker: codex`. Replace the steps-file path in the first line with the **absolute** path
to `references/worker-codex.md` beside the supervisor skill. The last line is
`from: <supervisor name>`. If `.moai/config.toml` has `[supervise] extra_lines`, those lines go
just before it — `moai -C "<root>" supervise message <id>` assembles the whole message with them,
flags as its `--help` lists. Save the whole message in the scratchpad and paste only after
the live PID, cwd and empty box checks. Use the same "Label the tab" rules above.

    cmux paste --surface <surface> --submit - < <file>

The lone `-` reads stdin. It submits the whole multiline block as one message. Guards can
refuse a draft or dialog, but do not always protect a fresh Codex box; check it yourself.
On refusal stop and tell the person. If paste succeeded but submission failed, the work
is already in the box: do not paste again. Tell the person which tab holds it unsent.

{REPORT_WATCH}
"#
    )
}

/// **빈 입력 칸의 잣대, herdr 꼴**(moai-hjy0). tmux 는 `capture-pane` 이 낸 화면을, cmux 는 `surface.input_state` 가 읽은
/// 값을 잣대로 삼는다. herdr 는 화면 읽기(`pane read --format ansi`)와 칸의 에이전트 상태(`agent get`), 스크롤(`pane get`),
/// 앞 프로세스(`pane process-info`)를 따로 낸다 — 하나로는 못 가르니 넷이 다 서야 비었다. 멤버 6 의 되살리기도 이 글을 싣는다.
///
/// **herdr 0.8.0 으로 읽기만 해서 잰 것**(2026-12-01). `agent list` 가 칸마다 `pane_id`·`agent`·`agent_status`·
/// `agent_session.value`·`cwd` 를 내고, `agent_session.value` 가 `~/.claude/sessions/<pid>.json` 의 `sessionId` 와 같았다.
/// `pane get` 이 `scroll.offset_from_bottom` 을, `pane process-info` 가 앞 프로세스의 `argv`·`pid`·`cwd` 를 낸다. 놀고
/// 있는 Claude 칸의 `❯` 줄에 선 제안 글은 `ESC[2m`(흐림)으로 그려진다. herdr 자신의 스킬(`herdr --skill`)은 `idle` 과 `done`
/// 을 둘 다 입력을 받을 수 있다고 쓰고(`done` 은 사람이 아직 안 본 칸), `blocked` 는 허락·질문 화면, `unknown` 은 끝남의
/// 증거가 아니라고 쓴다.
///
/// **`agent_status` 만으로는 칸이 비었다고 못 한다.** `idle` 인 칸에도 사람이 쓰다 만 글이 설 수 있고, 위로 스크롤해 읽는
/// 칸도 `idle` 이다. 그래서 화면을 읽는 넷째 조건이 따로 서고, 못 가르면 사람의 것이다. 앞 프로세스는 셸이면 죽은 Claude
/// 의 마지막 화면 위다 — [`CMUX_EMPTY_BOX`] 가 `kill -9` 한 탭에서 잰 것과 같은 꼴이다.
pub const HERDR_EMPTY_BOX: &str = "    herdr pane get <pane>
    herdr agent get <pane>
    herdr pane process-info --pane <pane>
    herdr pane read <pane> --source visible --format ansi --lines 20

The box is **empty** only when all four hold, and the session map, run again just before, still
reads that session `alive` and still pairs it with that same pane:

1. `pane get` — `scroll.offset_from_bottom` is `0`. A pane the person has scrolled up to read
   is theirs: do not type
2. `agent get` — `agent` is `claude`, `agent_status` is `idle` or `done`, and
   `agent_session.value` is that row's `sessionId`. `done` is a pane the person has not looked
   at yet; it takes input like `idle`. `working` is a turn in progress and `blocked` is a
   permission prompt or a question — both are the person's. `unknown` is not proof that the
   session ended, and not a box either. An error, or an answer with no `agent_status`, is no
   answer: do not type
3. `process-info` — the foreground process (`foreground_processes[0].name`, or the first word of
   its `argv`) is `claude`. A shell there means Claude Code ended: the screen above it is its last
   frame, box and all, and keys would run in that shell
4. `pane read` — Claude Code's input box is what stands under the conversation between two `─`
   rules, and it starts with the `❯` line. **Empty** is `❯` followed by nothing, or by Claude Code's
   dim placeholder, with every other line between the two rules blank — a draft can begin on the
   line under `❯`. The placeholder is drawn dim (SGR `2`) where the person's text is not; a
   grey you cannot tell from dim is not a placeholder. Anything else — a word, a pasted block, a half-typed command — is the
   person's, and if you cannot tell the placeholder from their draft, it is theirs. A pane with no
   `❯` box at all (a shell prompt, a dialog) is not a box either

If the map no longer reads that session `alive` in that pane, or pairs it with another pane, do
not type: tell the person which pane holds what.";

/// 선택 스킬 `moai-herdr` 의 SKILL.md — herdr 안에서 도는 감독의 손이다(2026-12-01 사용자 결정, moai-hjy0). `moai-cmux`
/// ([`cmux`])의 herdr 짝이고 같은 자름으로 첫 판을 낸다 — 판 확인, 하지 않는 것, 칸 찾기, 빈 입력 칸 넷에 새 일꾼 칸 열기
/// (moai-hjy0.f4t)와 일꾼 칸의 이름표·비우기·못 간 메시지(moai-hjy0.hyp), 사람을 기다리는 일꾼 알아채기(moai-hjy0.iv2)가 얹혔다.
/// Codex 일꾼(찾기·열기·비우기·붙이기)은 moai-hjy0.w00 이 얹었고 되살리기는 이어지는 멤버가 얹는다. **Codex 칸은 예외다**
/// — 거기서는 `agent prompt` 가 과제를 붙이지만 `/clear` 는 `send-text`·`send-keys enter` 로 따로 친다(cmux 선례: Enter 를
/// 셈하지 않고 앞뒤로 읽는다). 0.8.0 실기(codex 0.154.0)에서 `agent start --kind codex … -- --model <codex>` 는 폴더 신뢰 물음이
/// 선 채로도 성공으로 돌았고(물음은 사람의 것), `process-info` 의 `argv` 는 `codex --model <모델>` 하나였고, 네 줄 과제가 한
/// 메시지로 들어갔으며, `/clear` 는 친 직후의 첫 읽기에 안 보이다 다음 읽기에 보였다. 설정한 모델이 이 계정에서 안 열려도
/// (`model_not_found`) 붙이기·비우기는 서므로, 그 오류는 감독이 사람에게 말할 일이지 칸의 상태가 아니다. 고른
/// 사람에게만 심는다(`skill::OPTIONAL`, 표식 `HERDR_ENV`).
///
/// **일꾼 칸에 치는 길은 `herdr agent prompt <pane> <글>` 하나다**(0.8.0 실기, moai-hjy0.hyp). 글과 Enter 를 한 번에, 칸의
/// bracketed paste 로 넣어 여러 줄 메시지가 한 메시지로 들어간다(`from:` 세 줄을 든 글을 haiku Claude 가 한 메시지로 받아 답했다).
/// `/clear` 도 같은 길로 들어가 명령으로 돈다 — 화면이 비고 `~/.claude/sessions/<pid>.json` 의 `sessionId` 와 `herdr agent get`
/// 의 `agent_session.value` 가 같은 새 값이 된다(`send-text`+`send-keys enter` 로 바꿀 까닭이 없었다). **`--` 를 글 앞에 두면
/// `unknown option` 이다** — herdr 의 파서가 `--` 를 모르는 깃발로 읽는다. 대신 `-`·`--wait` 로 여는 글도 둘째 인자 자리에서는
/// 글자다(`-x …`·`--wait reply GAMMA` 가 글로 들어갔다). `--wait` 는 안 쓴다: 도움말대로 칸이 `idle`·`done`·`blocked` 가 될 때까지, 곧 일꾼의 한 차례가 끝날
/// 때까지 감독의 호출을 붙든다(리뷰 moai-hjy0.hyp.g5h 7). 일하는 칸에 또 치면 글이 앞 글 뒤에 이어 붙는다(큐) — 그래서 빈 입력 칸이 먼저다.
/// **`label` 은 없으면 키째 없다**(`--clear` 뒤에도 `null` 이 아니라 키가 없다) — `jq -r '.result.pane.label // empty'` 로 읽는다. 라벨은 Claude 가
/// 쓰는 `terminal_title` 과 따로 서서 한 차례 돈 뒤에도 남는다.
///
/// **표식은 `HERDR_ENV` 이름째다.** herdr 가 제 칸의 셸에 `HERDR_ENV=1` 을 세우고 herdr 자신이 그것으로 제 칸 안인지
/// 가른다. 같은 머리의 `HERDR_PANE_ID` 따위로는 안 읽는다.
///
/// **짝은 세션 지도([`SESSIONS`]) + `herdr agent list` 다.** 지도의 `alive` 줄의 `sessionId` 를 `agent_session.value` 와 맞춘다.
/// `SESSIONS` 는 고치지 않는다 — tmux·cmux·되살리기가 함께 싣는 상수라 고치면 남의 글이 바뀐다. herdr 안에서 그 지도의 `pane`
/// 칸은 `-` 이고(tmux 도 cmux 도 아니라서) 이 글은 그 칸을 안 읽는다. 이으는 열쇠는 `sessionId` 하나다 — 제목·`cwd`·herdr 이름으로
/// 잇지 않고, 같은 값을 두 칸이 대면 둘 다 칸이 없다. `agent_session` 이 없는 칸은 herdr 의 Claude 통합이 안 깔린 기계라 짝이
/// 없다 — 깔 것은 사람이다(그 명령이 `~/.claude/settings.json` 을 고친다).
///
/// **차례는 Saycode → tmux → herdr → cmux 다.** `HERDR_ENV` 가 `1` 이고 `$TMUX` 가 안 섰거나 cmux 의 가짜(`/tmp/cmux-…`)일 때 이 글이 선다. herdr 칸 안에서
/// 돈 진짜 tmux 에 친 것은 tmux 로 간다(`moai-tmux`, [`cmux`] 의 "tmux 가 이긴다"와 같다). cmux 탭 안에서 돈 herdr 에 친 것은
/// herdr 로 간다 — `moai-cmux` 의 첫 문단이 `HERDR_ENV` 가 `1` 이면 물러선다.
///
/// **판의 바닥은 0.8.0 이다** — 읽기만으로 잰 판이다. 판을 재는 줄이 오류를 내면(닿지 않는 소켓·샌드박스) 그것은 판에 대해
/// 아무것도 말하지 않는다 — 그 말을 전하고 이 스킬이 없는 것처럼 간다. 올리기(`herdr update`)는 사람의 것이다.
///
/// **herdr 명령 줄은 칸을 id 로 대거나 읽기 전용 목록이다.** 맨 `herdr` 는 TUI 를 띄우고, 칸을 안 대는 쓰기는 UI 포커스 칸에
/// 간다 — `the_herdr_skill_touches_only_named_panes` 가 글의 줄을 하나하나 잰다. 닫기·멈추기·포커스 옮기기·`send-keys`·
/// 통합·설정은 하지 말라는 절에만 선다. 감독 글에는 `herdr` 명령이 한 줄도 없다.
///
/// **허락 창 앞에 선 일꾼은 `blocked` 로 알아챈다**(moai-hjy0.iv2). 그 일꾼은 차례가 안 끝나 `notify_when_idle` 의 `idle` 알림이
/// 안 오고 감독은 오지 않을 보고를 기다린다. herdr 의 `blocked` 는 herdr 가 허락·질문 UI 를 알아본 것이라 그 빈자리를 채운다.
/// 알림이 보고 없이 오거나 사람이 물으면 한 번 읽고(`agent get`·`pane read`) 사람에게 어느 칸이 무엇에 섰는지 말한다 — 키를 안
/// 누르고 다시 안 본다. 일을 보낸 뒤 `working` 일 때만 배경 기다림 하나(`agent wait <pane> --until blocked --timeout 3600000`,
/// Bash `run_in_background`·`timeout` 3660000 — Bash 는 이르지 않으면 30분에 배경 명령을 끊는다)를 건다. `--timeout` 없는
/// 기다림은 끝이 없고, `idle`·`done` 은 이미 `notify_when_idle` 의 몫이라 `--until blocked` 만 건다. 감독의 4 가 이 절을 댄다.
///
/// Claude Code 에만 심는다([`crate::skill::Skill::claude_only`]) — 감독 스킬과 같은 까닭이다.
fn herdr_full() -> String {
    format!(
        r#"---
name: moai-herdr
description: Use in Claude Code together with moai-supervise when the supervisor runs inside herdr (HERDR_ENV is 1 and $TMUX is not set or is the /tmp/cmux- stand-in that cmux claude-teams sets) — to find the pane in herdr that a worker stands in from its ListAgents session, to tell whether that pane's input box is one the person left empty, to label a worker's pane, to clear its window and to put a message into it that SendMessage could not deliver, to notice a worker that waits on the person (a permission prompt, a question) and say which pane waits on what, to open new worker panes once the person says yes, and to run a Codex worker in a pane of herdr's (find, open, clear, paste the assignment). Triggers on "herdr", "worker pane", "worker's pane", "open a worker", "label the pane", "clear the worker", "worker stalls", "Codex worker", "일꾼 칸", "일꾼 창", "일꾼 칸 열어".
---

# moai-herdr — the supervisor's eyes on the workers' herdr panes

This is the supervisor's (`moai-supervise`) companion **when it runs inside herdr** —
`HERDR_ENV` is `1` in its shell and `$TMUX` is not set or is cmux's stand-in. A `$TMUX` that
starts with `/tmp/cmux-` counts as not set: it is cmux's own stand-in, which `cmux claude-teams`
sets for Claude Code's agent teams, so a herdr run in a cmux tab or a `cmux claude-teams`
supervisor inside herdr is yours. Inside a real tmux — any other `$TMUX`, one running in a
herdr's panes included — what you type goes to tmux: that is `moai-tmux`, and none of this applies.
Outside both herdr and tmux none of this applies either: the supervisor works through messages
and the person alone. The herdr here is **the person's own**: every workspace and tab they have
lives in it, and every pane you read is one they may be looking at.

herdr's words: a workspace holds tabs, a tab holds panes, and a pane is one terminal. A pane id
reads `<workspace>:p<n>` (`wQ:p3`); your own is `$HERDR_PANE_ID`. A herdr command that names no
pane acts on the pane the person has in front of them — so every command here names its pane.

**This skill types into a worker's pane in two places only** — "Clear a worker's window" and "When a
message does not arrive" — and writes onto a pane's label in one ("Label the pane"). It finds each
worker's pane, says whether its input box is one that could be typed into, and opens new worker panes
once the person says yes ("No idle worker left"). A worker that stalls is read, never typed to ("When a
worker stalls"). A Codex worker's pane takes the same two kinds of typing ("Codex workers"). Everywhere else, and for any pane that fails the empty-box check, tell the person what
you found.

## First, the version

This needs herdr 0.8.0 or later. Look once, at the start of the round:

    herdr --version
    herdr pane current --current

If the version is older than 0.8.0, tell the person once that `moai-herdr` needs herdr 0.8.0 or
later, and go on as if this skill were not here. Updating herdr is theirs. If either line prints an
error instead — a socket it cannot reach, a sandbox — that says nothing about the version: tell the
person what it said, and go on as if this skill were not here.

## What never happens

- **No headless run.** A worker you read is an ordinary interactive `claude` (or, in "Codex
  workers", `codex --model <codex>`) the person can see and type into. Never `claude -p`, never a
  `--dangerously-*` flag, never `--permission-mode`
- **Nothing is closed or stopped.** Never `pane close`, `tab close` or `workspace close`, never
  `server stop`, never `session stop` or `session delete`, never `herdr update`. A worker that is
  done stays open, and so does a pane you opened; closing either is the person's
- **The person's screen stays theirs.** No `focus`, no `--focus`, no `move`, `swap`, `zoom` or
  `resize`. A bare `herdr` starts the TUI: it is never run here
- **Names stay theirs, but two.** The only names you write are a pane's `label` ("Label the pane") and the
  `worker-<n>` of an agent you start ("No idle worker left"). Never
  `tab rename`, `workspace rename` or `agent rename` — the tabs, workspaces and agents are named by the
  person, or by herdr
- **The person's settings stay theirs.** No `herdr integration install` or `uninstall`, no
  `herdr config`, no `server reload-config`, no `channel`. A pane with no `agent_session` below
  means herdr's Claude integration is not installed on this machine: tell the person once per round
  that `herdr integration install claude` fills it — it edits `~/.claude/settings.json`, so
  installing is theirs
- **Never over the person's words.** If a worker's input box holds anything, it is not yours
- **Never in their place.** A permission prompt or a question in a worker's pane is the person's to
  answer — you read it and tell them; you press no key to answer it, `send-keys` included. The one Enter
  of "Clear the Codex window" only submits the `/clear` you typed
- **No polling of screens or sessions.** Every look below is one look. A second one comes after
  your next step, as its own call — never a loop, never a `sleep`. The background wait of "When a
  worker stalls", one per worker, is a single call that herdr itself holds open, not a poll
- **Only a worker's pane.** Never your own pane (`$HERDR_PANE_ID`), and never a pane of another
  repository. Your own pane is named in one place, to read its layout and split it in "No idle
  worker left"

## Which pane is which worker

`ListAgents` names a session; herdr needs a pane. Claude Code keeps one record per process under
`~/.claude/sessions/`, and the lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
{SESSIONS}
```

- **Read only `alive` rows.** A `dead` row is a record a process left behind
- `name` is the `ListAgents` name, `cwd` is where the session stands, `sessionId` is the key.
  **Ignore the `pane` column** — it is for tmux and cmux, and the id of a pane in herdr never stands in it
- `cwd` is where the session stands: the root, or one of the worktrees `git worktree list` names —
  wherever they stand. A row standing elsewhere is not a worker of this repository, whatever its name
- **No row at all, and a line saying no record reads alive:** this shell cannot tell live from
  dead — act on no row, and tell the person what it said

herdr answers which agent stands in which pane. One read, no pane to name — it is a list:

    herdr agent list

It prints JSON: `result.agents[]`, one per pane herdr watches, in **every** workspace of that
server. Each has `pane_id`, `agent`, `agent_status`, `agent_session.value` and `cwd`. With
`jq`, one line each:

    herdr agent list | jq -r '.result.agents[] | [.pane_id, .agent, .agent_status, (.agent_session.value // "-"), .cwd] | @tsv'

Join the two on the id, and on nothing else:

- **A row's pane is the `pane_id` whose `agent_session.value` equals that row's `sessionId`.**
  Never by title, by `cwd`, or by a name herdr or the person gave the pane — a title is whatever
  Claude Code last wrote, and two workers can stand in one directory
- **A `sessionId` that two panes both claim has no pane** — neither is yours to read
- **A pane with no `agent_session` has no pair.** herdr's Claude integration fills it
  (see "What never happens"), and without it a worker's pane cannot be found; the worker has no
  pane for this skill
- **A row no pane claims is not in herdr** — another terminal, or a server other than this herdr's: this
  skill has nothing for that worker
- The row whose pane is `$HERDR_PANE_ID` is your own

`agent` should read `claude` for a worker pane; a pane whose `agent` is another program is not a
Claude worker of this skill (a Codex worker is found by "Codex workers", not by this value). `agent_status` is herdr's own word for the pane's state — it has to agree with
`ListAgents` where a step of the supervisor asks for `idle`, and it is **not** the answer to the
next section.

Run it when a step needs a pane, and once more just before you type into one — a reading from earlier
in the round may be a worker that has died or moved since.

## Is the input box empty

{HERDR_EMPTY_BOX}

**Then do not type. Tell the person which pane holds what.** — that is the rule for a pane where one
of the four fails. A pane where all four hold is one that could be typed into: only such a pane takes
`agent prompt`, in "Clear a worker's window" and "When a message does not arrive" and nowhere else —
a Codex pane has its own checks, in "Codex workers".

## Label the pane

When you send work (the supervisor's 3), you may write the worker and the work onto its pane's
label — herdr draws it on the pane's border. **Ask the person once per round** whether worker panes
should carry labels: a label is what they read on the pane where they look. On a yes:

    herdr pane rename <pane> '<worker> <id>'

`<worker>` is the worker's `ListAgents` name and `<id>` the backlog or epic you sent. The label is
not the title Claude Code keeps writing (`terminal_title`) — it stays through the worker's turns
until it is taken off. Take it off when that work's report is checked (the supervisor's 5) —
before you clear its window, since a pane that lost its pair can no longer be read — or at once
when the send failed and nothing was delivered, or the worker refused the work:

    herdr pane rename <pane> --clear

**A label the person gave stays theirs.** herdr does not say who set `label`, so read it before you
set one, and again before you take one off:

    herdr pane get <pane> | jq -r '.result.pane.label // empty'

A `pane get` that fails prints an error and no JSON, so `jq` prints nothing too — that is no answer:
set no label and take none off. Set it only when `pane get` answered and that prints nothing — `label` is absent from a pane that has
none — or when it reads `<worker> <id>` of this pane's worker, a label of an earlier send, which you
replace. Take it off only
while it still reads a label: `<worker> <id>`, that pane's worker and a backlog or epic id, yours or
one a supervisor before you left. Any other label is a name someone gave the pane, and `--clear`
would erase it. A pane that carries a name the person gave gets no label. Rename no tab and no
workspace: the names in their sidebar are theirs.

## Clear a worker's window

Before you send a worker its next work, you may clear its window (`/clear`) yourself. Its report
is checked (the first condition below), and if you labelled that pane ("Label the pane") the label
comes off then — **take the label off first**, before you read anything below: a pane that loses its
pair after the clear can no longer be reached, and the label would stay on its border. Then all of these:

1. **Its report is checked** — the supervisor's 5 held all three checks and the
   `Report-checked:` note is written
2. **It reads `idle`** — in `ListAgents` and in its row of the session map
3. **Its input box is empty** (above), read just before the next line, after the label is off

Then, once, to that pane:

    herdr agent prompt <pane> /clear

That types `/clear` and presses Enter in one call. Do not add `--wait`: it holds your call open for
the worker's whole turn. Then, as a separate call,
look once: the session map, run again, reads `idle` for that process and `alive` under a **new**
`sessionId`, and the screen is cleared — the conversation gone, an empty box:

    herdr pane read <pane> --source visible --format ansi --lines 20
    herdr agent get <pane>

`agent get` must show that same new value in `agent_session.value` — that is how the pane is found
again. Then send with `SendMessage` as the supervisor's 3 says. **If any condition fails, herdr
refuses, or the screen does not show it cleared, do not type again** — do what the supervisor's 5
says without herdr: ask the person, or send to another idle worker. When it was the screen that
failed, tell the person that `/clear` may stand typed in that pane's box: pressed later, it would
erase the next message sent there. When the screen is cleared and the map shows the new `sessionId`
but `agent get` still shows the old one, or none, the clear worked and only herdr has not caught up:
look once more after your next step, as its own call, and send once `agent get` shows the new value.
If it still does not, herdr's Claude integration did not tell herdr: that worker's pane is
lost to this skill from here on. Say so, and reach that worker with `SendMessage` alone.

## When a message does not arrive

When `SendMessage` to a worker fails — an error, no such session — and that worker has a pane whose
input box is empty (above, read just before), you may put the message into the box yourself. **A message held for the
person's approval is not one that failed:** that hold is the person's gate, like a permission
prompt, and the held message still arrives once they approve it — pasting it too skips their gate
and hands the worker the same work twice. Tell the person it waits for them instead.

1. Write the message to a file in your scratchpad, and end it with a line naming you — a pasted
   message carries no sender, and the worker reports to the message's `from`. The first line stays
   the message's own, which names the work and the step to start from. The `from:` line is the
   **last** line, because the worker reads the sender from its last line:
   `from: <your ListAgents name>`
2. Read the box once more (above) — the file took a call, and the person may have started typing in
   it since — and only if it is still empty, submit it:

       herdr agent prompt <pane> "$(cat <file>)"

   The whole text is one argument, and herdr pastes it into the box as one message and presses
   Enter once, so the lines of a multi-line message do not each submit. **Put no `--` before it**
   (0.8.0 reads `--` as an unknown option) — a text that begins with `-` goes in as it is — and
   **do not add `--wait`**: it holds your call open until the pane reads idle, done or blocked — the
   worker's whole turn. The text is an argument, at most 128 KiB on Linux; a message of the supervisor's
   is a few KB. If herdr refuses or errors, do not try again — tell the person what herdr said, and
   still look once (3): the text may stand in the box
3. As a separate call, look once: `herdr agent get <pane>` reads `working` — the worker took it.
   `blocked` is a worker that took it and waits on the person (a permission prompt, say): it went
   in, so do not send it again. A turn short enough to be over already reads `done` or `idle`, and
   those words are also the state from before herdr noticed the work — look once more after your
   next step. Either way the message then stands in the conversation and not in the box:

       herdr pane read <pane> --source visible --format ansi --lines 30

   Read it as the empty-box check does: Claude Code's dim placeholder after `❯` is not text left
   unsent. If neither shows, that is not proof the message did not go in, and not a reason to send again:
   tell the person that the message may stand in that pane's box unsent
4. **Tell the person** you did, and into which pane

The worker still answers with `SendMessage`, to the last `from:` line. A worker that answered your
message by refusing the work is not a delivery that failed — it comes out of the candidates (the
supervisor's 2).

## When a worker stalls

`notify_when_idle` tells you a turn ended. A worker that waits at a permission prompt or a question
has not ended its turn, so no notice comes and you would wait for a report that cannot arrive. herdr
sees that state: `agent_status` reads `blocked` when herdr recognised a permission or question UI.

**Look once** when a `notify_when_idle` notice comes with no report, when the background wait below
ends, or when the person asks about a worker that has read `working` far longer than its work should
take:

    herdr agent get <pane>
    herdr pane read <pane> --source visible --lines 40

`agent get` gives `agent_status` and `agent_session`; `unknown` is not proof the worker ended. The
screen says why it stopped — a permission prompt, a question (`AskUserQuestion`), an API or
rate-limit error, or a process that ended (a shell prompt where the box was, or under its last box). **Tell the person**
which pane it is (its id and the worker's name) and what it waits on — "pane `wQ:p3`, worker-1 waits
for a Bash permission". Do not answer the prompt, do not press a key, and do not look again in a
loop. A process that ended is a dead session: bringing it back is `moai-recover`, once the person
asks for it.

**One wait in the background per worker you sent work to.** Once the work is sent — by `SendMessage`
or by "When a message does not arrive" — look once as its own call with `herdr agent get <pane>`.
A look right after the send can still read the state from before herdr noticed the work (`idle` or
`done`): look once more after your next step, as its own call. If it reads `blocked`, the worker
already waits on the person: look once as above and tell the person; start no wait. Only when it
reads `working`, start this with the Bash tool's `run_in_background` and a Bash `timeout`
of 3660000 (Bash ends a background command after 30 minutes unless told otherwise):

    herdr agent wait <pane> --until blocked --timeout 3600000

`--timeout` is always there: without it the wait never ends. It returns when the pane reads
`blocked`, then look once, as above. When it ends because the hour ran out, look once, and start it
again only if that worker still reads `working`. If it errors — the pane is gone — look once and tell
the person.

**A `blocked` return ends that wait, and the person's answer does not start another.** Once they say
they answered — a second prompt in the same work must be noticed too — look once and, only if the pane
then reads `working`, start the wait again with the same line. It is still one wait per worker, started
only after the earlier one ended, and never a loop: a pane that still reads `blocked` is theirs, and
you wait for them to say so.

- **Only `--until blocked`.** A turn that ended (`idle`, `done`) is already `notify_when_idle`'s
- **Never on a pane that reads `idle`, `done` or `blocked`** — that is why you look first. A wait on
  one that already reads `blocked` would return at once with nothing new: the person is told already
- **One wait per worker.** Before you start another for it, see that the earlier one ended. When
  that worker's report is checked (the supervisor's 5), stop any wait still running for it with
  `TaskStop`
- It only reads: it types nothing into the pane and is never a loop or a `sleep`

## No idle worker left

When the supervisor's 2 finds no worker, ask the person **once** whether to open new worker
panes, and how many — one question covers several. Open one only on their yes, or when they asked
you for it. A new pane stands beside yours, in your own tab: a new tab or workspace is the person's
to ask for. On a yes, for each pane, three steps.

1. Before each split, read your own pane's layout to choose the direction:

       herdr pane layout --pane "$HERDR_PANE_ID" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'

   `rect` is your pane's size in cells — not `result.layout.area`, which is the whole tab's and
   does not shrink when you split. A cell is about twice as tall as it is wide: the direction is
   `right` when `width` is at least twice `height`, and `down` otherwise. Yours shrinks with every
   split, and a row of unusably narrow columns is what reading it again is for. If it prints
   nothing and `$HERDR_PANE_ID` is set, herdr failed or your pane is not in the layout it lists:
   use `down` and tell the person that you could not read your pane's size, with what herdr said. **If `$HERDR_PANE_ID` is unset, open nothing**
   — there is no pane of yours to split — and tell the person this shell does not stand in a pane of
   herdr's
2. Split it. The pane named here is **yours** — without `--pane` the split lands on whatever pane
   the person has in front of them — and the new pane does not take the focus:

       herdr pane split --pane "$HERDR_PANE_ID" --direction <direction> --cwd "<root>" --no-focus

   `<root>` is the `root dir` of the supervisor's 2. It stands in double quotes: a path holding `"`,
   `$`, a backtick or `\` is not one this line can carry — build none, and tell the person which
   path it is. It reaches herdr as `--cwd`, not through a shell, so a `!` in it is no trouble. The
   answer is JSON; the new pane's id is `.result.pane.pane_id`
3. Start Claude Code in the new pane:

       herdr agent start <name> --kind claude --pane <new-pane> -- --model <model>

   `<model>` is the model picked in the supervisor's 2-1. **Nothing else after `--`:** no `-p`, no
   `--dangerously-*`, no `--permission-mode`. `<name>` is herdr's own name for the agent — not its
   `ListAgents` name, and it has to be free: `worker-<n>`, with the smallest `<n>` (from 1) that
   no `name` among the live agents holds

       herdr agent list | jq -r '.result.agents[].name // empty'

   `agent start` takes a pane that stands at its shell prompt, and returns once Claude Code takes
   input — so that is the whole start, with no second look to tell. It waits at most 30 seconds:
   **never lengthen it with `--timeout`**

**If herdr refuses** — no room for a split, or `agent start` gives up — open no more, and do not
try the same pane again. Tell the person how many opened and what herdr said. Close nothing: a pane
that stands without Claude Code in it is theirs to close, so name it. A question that stands in a new
pane (trusting the folder, say) is theirs to answer: tell them which pane it is.

When all are open, look at `ListAgents` once more. The new row is a worker like any other (the
supervisor's 2) — send to it as in 3. If it does not show yet, look once more after your next
step, as its own call.

## Codex workers

A Codex worker is an interactive `codex` session in a herdr pane, not a Claude review subagent. Use
this path when the assignment says `Worker: codex`. The Claude session map above has no Codex
records: do not add them to it, do not pair them with `agent_session`, and do not try to resume
them through `moai-recover`. Typing into its pane is the same two places as for a Claude worker —
its window and its assignment — with the steps below.

{CODEX_WORKER_RULES}

### Find the Codex pane

Two reads name the candidates — the panes that stand in this repository:

    git -C "<root>" worktree list --porcelain
    herdr pane list | jq -r '.result.panes[] | [.pane_id, .cwd, .foreground_cwd] | @tsv'

A pane is a candidate when its `cwd` or `foreground_cwd` is the root or a path the first line names
after `worktree` (compare real paths), and it is not `$HERDR_PANE_ID` — your own pane is never one.
Then, for each candidate, as its own read:

    herdr pane process-info --pane <pane> | jq -r '.result.process_info.foreground_processes[] | [.pid, .cwd, (.argv | join(" "))] | @tsv'

It is a Codex pane only when **exactly one** foreground process has a first `argv` word whose
basename is `codex` — a full path ending in `/codex` counts — and that process's `cwd` is the root or
a worktree the first read named. A host or child such as `codex-code-mode-host`, and an npm
launcher `node …/bin/codex`, are not that process. herdr's own `agent` value for the pane is a hint
read from the screen: it never makes a pane a Codex pane, and no pane is ruled out by it. A pane
with none or several such processes is no candidate. Before each input the step that types reads the
pane's process, its cwd and its box again; never trust a tab title or an earlier pid.

### Open a Codex worker

Ask once before opening a pane — the question of "No idle worker left" covers it — and open only on
their yes. Choose the direction and split as its steps 1 and 2 do, then start Codex in the new pane
where that skill's step 3 starts Claude Code:

    herdr agent start <name> --kind codex --pane <new-pane> -- --model <codex>

`<codex>` is `codex` in `moai models --json`, the person's own choice. **Nothing else after
`--`.** `<name>` is the next free `worker-<n>`, as there. If herdr refuses, or `agent start` gives
up, open no more, close nothing and tell the person, as there. Read the new pane's start screen in a
separate call — folder trust, hooks trust and any permission prompt are the person's to answer: tell
them which pane shows it. The first assignment may go into a fresh box that passed the checks below.

### Is the Codex input box empty

    herdr pane get <pane>
    herdr pane read <pane> --source visible --lines 40

`pane get` must show `scroll.offset_from_bottom` `0`: a pane the person has scrolled up to read is
theirs. herdr's `agent_status` is not the Codex idle test, as cmux's `surface.input_state` is not:
it reads a pane's screen and sees no Codex draft, question or menu for certain, and herdr's own
Codex integration is not installed on every machine.

{CODEX_EMPTY_BOX}

### Clear the Codex window

Only after `Report-checked:`. If you labelled that pane ("Label the pane"), take the label off first,
before you read anything below. Then, just before typing, read the live Codex process and an empty box
in that pane. Type the command text, and do not assume a newline is Enter:

    herdr pane send-text <pane> '/clear'
    herdr pane read <pane> --source visible --lines 40
    herdr pane send-keys <pane> enter
    herdr pane read <pane> --source visible --lines 40

Each is its own call. A read right after the typing can still show the screen from before it —
0.8.0 live: the first read had no `/clear` in it, the next one did. If the first read does not show
`/clear`, read once more as its own call, and do not type again; press no Enter until a read shows
`/clear` in the composer — if a second read does not show it either, stop and tell the person.
Before the Enter, the composer holds `/clear` and nothing else — if it
does not, stop and tell the person. Never guess an Enter count: this one is the only key this skill
presses. Require a fresh screen in the same cwd and an empty composer before assigning work. An
unexpected menu, question or permission prompt belongs to the person: tell them which pane shows it,
and read the screen again after they answer. If a command remains typed, a screen is cropped or herdr
refuses any input, stop and tell the person. Do not resend the command or paste the work over it.

### Paste the assignment

Use the supervisor's `message()` assignment fields, with `<codex>` as the model in `Model:` (not a
Claude model), plus `Worker: codex`. Replace the steps-file path in the first line with the
**absolute** path to `references/worker-codex.md` beside the supervisor skill. The last line is
`from: <supervisor name>`. If `.moai/config.toml` has `[supervise] extra_lines`, those lines go just
before it — `moai -C "<root>" supervise message <id>` assembles the whole message with them, flags
as its `--help` lists. Save the whole message in the scratchpad. Label the pane as "Label the pane"
says, with the pane's agent name in herdr as `<worker>`. Paste only after you read the live process,
its cwd and the empty box again, just before:

    herdr agent prompt <pane> "$(cat <file>)"

The whole text is one argument — herdr pastes it into the composer as one message and presses Enter
once — with no `--` before it and no `--wait`, as "When a message does not arrive" says. If herdr
refuses or errors, do not try again: tell the person what herdr said and which pane may hold the text
unsent. If the paste went in and the work did not start, the message is already in the box: do not
paste again.

{REPORT_WATCH}
"#
    )
}

/// 넷째 늘 심는 스킬 `moai-recover` 의 SKILL.md — 죽은 세션을 되살려 이어 가게 한다(2026-10-10 사용자 결정, moai-uqf7).
///
/// **2026-10-10 에 실제로 걸은 길을 글로 옮긴 것이다.** 컨테이너가 다시 서며 감독(루트)과 일꾼 둘(워크트리)이 한꺼번에
/// 죽었고, 사람이 손으로 기록을 뒤져 `split-window … claude --resume` 으로 셋을 되살렸다. 일꾼 둘은 백그라운드
/// 서브에이전트가 끝나지 못한 채 커밋 안 된 고침을 워크트리에 남겼고, `/tmp` 가 비어 `target` 링크가 끊겼다. 그 걸음을
/// 다음 사람이 다시 짓지 않게 한다.
///
/// **새 moai 명령이 없다**(사람 결정) — Claude Code 의 세션 기록을 읽는 일은 Claude 만의 것이고 바이너리는 범용
/// 트래커다. 그래서 Claude Code 에만 심는다([`crate::skill::Skill::claude_only`]).
///
/// **세션과 칸을 잇는 짝은 [`SESSIONS`] 하나다.** `moai-tmux` 와 같은 상수를 `format!` 으로 싣는다 — 둘째 짝을
/// 적으면 기록의 꼴이 바뀌는 날 한쪽만 고쳐진다. 짝에 없는 것(역할·죽은 때·끝나지 못한 백그라운드 일)은 기록이 아니라
/// 대화 기록(`~/.claude/projects/…/<sessionId>.jsonl`)에서 읽는다. 워크트리에 든 일꾼의 대화 기록은 그 세션이 **처음
/// 선 자리**(루트)의 슬러그 밑에 남아 있었고(2026-10-10 에 본 `~/.claude/projects` — 일꾼 워크트리의 슬러그
/// 디렉터리는 비어 있었다), 같은 날 다른 판(2.1.296)에서는 워크트리의 슬러그 밑에 섰다. 판마다 갈리니 슬러그를 셈하지
/// 않고 id 로 찾는다.
///
/// **되살려 달라는 말이 곧 허락이다**(사람 결정) — tmux·cmux·herdr 안이면 묻지 않고 칸을 연다. 그 밖의 금은
/// `moai-tmux` 와 같다: 헤드리스·`--dangerously-*`·권한 모드가 없고, 아무것도 죽이지 않고, 한 번에 한 번 보고, 빈 입력
/// 칸에만 붙인다. 셋 다의 밖이면 아무것도 안 띄우고 칠 줄과 붙일 글만 낸다. 차례는 일꾼 먼저, 감독 마지막이다 —
/// 감독의 `ListAgents` 가 일꾼을 보고 시작해야 한다.
///
/// **cmux 안이면 탭을 연다**(moai-p5sz.kfi) — `moai-cmux` 의 새 칸 줄에 `--resume` 을 실은 꼴이다. 판(0.65.0)은 이
/// 글이 스스로 잰다: 되살리기는 모두에게 심기고 `moai-cmux` 는 고른 사람에게만 서니, 그 스킬의 판 절을 대면 없는 글을
/// 가리킨다([`EMPTY_BOX`] 를 제 글에 싣는 것과 같은 까닭, moai-o9je). 빈 입력 칸의 잣대도 [`CMUX_EMPTY_BOX`] 를 싣는다.
///
/// **herdr 안이면 칸을 연다**(moai-hjy0.8ih) — 절 7 이다. 차례는 tmux(5) → cmux(6) → herdr(7) → 밖(8) → Saycode(9) 로 감독 글과
/// 같다. `HERDR_ENV` 가 `1` 이고 `$TMUX` 가 안 섰을 때(또는 cmux 의 가짜 값일 때 — cmux 탭 안에서 돈 herdr 에 친 것은 herdr 로
/// 간다) 서고, 그래서 cmux 절(6)의 조건에 `HERDR_ENV` 가 `1` 이 아니라는 말이 든다. 판(0.8.0)과 빈 입력 칸의 잣대
/// ([`HERDR_EMPTY_BOX`])는 제 글에 싣는다 — `moai-herdr` 는 고른 사람에게만 심기니 그 스킬의 절을 대면 없는 글을
/// 가리킨다(cmux 와 같은 까닭, moai-p5sz.kfi). 쪼개는 줄은 `--pane "$HERDR_PANE_ID"`·`--no-focus`·`--cwd "<cwd>"`, 띄우는
/// 줄은 `--` 뒤에 `--resume <sessionId>` 하나다. `--cwd` 는 셸을 안 지나 `!` 줄이 이 절에 안 선다. herdr 가 거절하거나
/// `agent start` 가 못 서면(`--resume` 이 곧 실패하는 그런 대화 없음 포함) 더 열지 않는다. 남은 세션(감독 포함)은 어느 갈래든
/// 8 의 줄을 받는다 — 늦게 뜬 Claude 를 본 갈래에서도 "더 열지 않는다" 가 남은 세션을 칸도 줄도 없이 두지 않게 따로 한 문장으로
/// 이른다(moai-fvy8). 쪼개는 방향은 제 칸의 `rect` 를 `herdr pane layout` 으로 읽어 `width` 가 `height` 의 두 배 이상이면 `right`,
/// 아니면 `down` 이고(셀은 높이가 너비의 두 배쯤이라서), 못 읽으면 `down` 이다 — `moai-herdr` 의 규칙이고 `resize` 는 금지라 마지막
/// 칸이 작아지는 것은 그대로 둔다. `agent start` 가 시간이 다해도 Claude 가 뒤늦게 뜰 수 있어, 쪼개기가 칸을 만들었으면 그 세션에
/// 8 의 줄을 주기 전에 `herdr agent get <pane>` 으로 **한 번** 본다: `agent` 가 `claude` 이고 `agent_session.value` 가 그
/// `sessionId` 면 열린 것이니 줄도 다시 띄움도 없고, 아니면 8 의 줄이다. 한 번의 look 이라 더 늦게 뜬 Claude 는 놓치니, 줄을 받은
/// 사람에게 치기 전에 그 칸을 보라고 이른다. 붙이기는 `herdr agent prompt <pane> "$(cat <file>)"` 로 **`--` 없이** 한다 — 0.8.0 이 `--` 를 모르는 깃발로
/// 읽는다(moai-hjy0.w00 실기, 이슈 본문의 `--` 꼴보다 잰 값이 이긴다). 번호가 하나씩 밀려 글 안의 참조("go to 7"·"the lines of
/// 7"·"(8)")를 함께 옮겼고, 시험 `the_recover_skill_points_at_the_section_it_means` 가 그 참조를 모아 견준다.
///
/// **Saycode 가 돌린 세션은 칸에서 되살리지 않는다**(moai-l244.nj6). `claude --resume` 으로 칸에 띄우면 대화는
/// Saycode 밖에서 돌고 Saycode 세션은 `ended` 로 남는다. `happy agent` 에는 끝난 세션을 되살리는 낱말이 없고,
/// `happy resume <id>` 는 저장된 자리에서 `claude --resume` 을 **앞에서** 돌려 부른 셸을 쥔다 — 그래서 스킬은 그 줄을
/// 치지 않고 사람에게 낸다(tmux 밖의 길과 같다). 짝은 `ls --status` 의 `lastAgentText` 와 대화 기록의 마지막 말로
/// 맞춘다 — [`SESSIONS`] 의 `saycode` 칸은 기록의 표일 뿐 Saycode id 가 아니다. 같은 Saycode id 로
/// 돌아오는지는 재 보지 못했다.
///
/// **Saycode 세션인지는 짝이 아니라 대화 기록이 가른다**(리뷰 moai-l244) — 줄마다 `entrypoint` 가 서고, happy 의 데몬이
/// 띄운 세션은 `remote_mobile`, 터미널에서 띄운 세션은 `cli` 다. `lastAgentText` 는 도는 턴 동안 비어(2026-10-10 에
/// `responding` 줄이 `null` 이었다) 턴 가운데 죽은 일꾼 — OOM 의 흔한 꼴 — 은 짝이 안 지어지고, Saycode 밖에서 부른
/// 되살리기는 `ls` 를 못 부른다. 짝으로만 가르던 판은 그 둘을 칸에서 `claude --resume` 으로 되살렸다.
pub fn recover() -> String {
    let open_resume = open_pane("<cwd>", "claude --resume <sessionId>");
    format!(
        r#"---
name: moai-recover
description: Use in Claude Code when the person asks to bring back the sessions of this repository that died — after a restart, an OOM kill or a crash — so the supervisor and its workers carry on where they stopped. Finds the dead sessions, draws the state each was in, points out background work that never returned and broken target links, and resumes each one in a new tmux pane, cmux tab or herdr pane, or prints the command to type. Triggers on "recover the sessions", "bring the sessions back", "resume the dead sessions", "되살려", "세션 복구", "이어 가게 해".
---

# moai-recover — bring back the sessions that died

Use this when the person asks for it: the sessions of this repository — a supervisor, its
workers — died together, after a restart, an OOM kill or a crash, and the person wants them
to carry on. **Their asking is the yes:** inside tmux, cmux or herdr you open the panes without asking
again.
None of this is a moai command; it is you reading Claude Code's own records and typing where
the person can watch.

## What never happens

- **No headless run.** A session you bring back is an ordinary interactive `claude --resume`
  the person can see and type into. Never `claude -p`, never a `--dangerously-*` flag, never
  `--permission-mode`
- **Nothing is killed.** Never `kill-server`, `kill-session` or `kill-pane`, never `pkill`
  or `killall` aimed at tmux (hook rule 4); inside cmux never `close-surface`, `close-workspace`
  or `close-window`, and never `--force`; inside herdr never `pane close`, `tab close`,
  `workspace close` or `server stop`, and no `--focus` — the person's screen stays theirs. A
  session that is alive is left alone
- **Only the panes you opened.** Type only into a pane this skill opened, by the `%N` that
  `split-window` printed — every call names it, `-t <pane>`. Inside cmux it is the surface UUID
  `new-split` printed, `--surface <surface>`. Inside herdr it is the pane id `pane split` printed
  (`.result.pane.pane_id`), named in every call after it; your own pane, `$HERDR_PANE_ID`, is named
  in one place, to read its layout and split it
- **Never over the person's words.** Paste only into an empty input box ("Is the input box
  empty" below); otherwise tell the person
- **No polling.** Every look is one look; the next comes after your next step, as its own
  call — never a loop, never a `sleep`
- **Their work stays as it is.** No commit, no checkout, no stash, no build, no `moai` write —
  what a dead session left is for that session to pick up

## Is the input box empty

Inside tmux:

{EMPTY_BOX}

Inside cmux:

{CMUX_EMPTY_BOX}

Inside herdr:

{HERDR_EMPTY_BOX}

The session map is the lines of 1 below, run again. Inside herdr its `pane` column reads `-` (it
is for tmux and cmux): the pair is the `sessionId`, the one `agent get` gives as `agent_session.value`.

**When it is not empty, do not paste.** Tell the person which pane holds what — the words in it
are theirs.

## 1. Find the dead

Claude Code keeps one record per process under `~/.claude/sessions/`, and a process that dies
leaves its record behind. The lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
{SESSIONS}
```

- **No row at all, and a line saying no record reads alive** — not even your own: this shell
  cannot tell live from dead (a sandbox that hides other processes, say). Bring nothing back;
  tell the person what it said
- A **candidate** is a `dead` row with a `sessionId` whose `cwd` is the root or one of the
  worktrees `git worktree list` names. Two dead records with the same `sessionId` are one
  candidate
- **Drop it when it is back already** — a live row carries the same `sessionId` (`--resume`
  keeps the id), **your own row included**: a session the person resumed first and then asked
  for this is back already, and resuming it again puts one conversation in two windows. In a
  worktree, also drop it when a live row other than your own stands in that same `cwd`. The
  root is not such a place — several live sessions stand there at once, and one of them being
  alive says nothing about the dead one
- **Drop it when its conversation was left after it died.** Another process resumed it and
  ran `/clear` (or `/new` or `/reset`), or moved to another conversation with `/resume`
  (or `/continue`): that process's record carries the conversation it went to, so no live
  row carries the old id any more. Resuming it brings back a conversation already left
  behind. Its transcript does not say so; `~/.claude/history.jsonl` logs the command under
  the id it left. Give the lines below the candidates' `sessionId`s; they print each id left
  after its transcript last moved, with the command and its UTC time, tab-separated. Do not
  resume those, but name them under the table in 2. The lines written while interrupting a
  running turn within ten seconds of the command do not count as moving; a conversation
  that moved again later is not printed. A `/resume` picker can be cancelled, and a
  conversation deliberately resumed after `/clear` can die before writing a line — both
  can look left here, so bring one back when the person names it

```sh
{CLEARED}
```

- **Drop old crashes.** Records of earlier deaths stay too. Keep the candidates whose
  transcript (below) last moved around the same time; name older ones under the table in 2,
  and bring one back only if the person says so
- When several candidates stand in the same `cwd`, ask the person **once** — one question
  for all of them — which to bring back

{PATH_QUOTES}

If a candidate still standing after the drops above has a `cwd` holding any of those
characters, build no shell line on that `cwd` — no `git -C`, `readlink` or `test -e` in 2
and 3, no pane or tab, no line of 8. Tell the person its path and `sessionId`, so they can
quote it by hand and bring it back themselves.

**A Saycode session** comes back through Saycode (9), never in a pane — resumed in a pane, its
conversation would run outside Saycode while the Saycode session stays ended. Its transcript
(below) says which candidate is one: its lines carry `"entrypoint":"remote_mobile"`, where a
session opened in a terminal carries `"cli"`. That holds outside Saycode too, and for a
session that died in the middle of a turn.

Its Saycode id comes from Saycode. **Inside Saycode** — `SAYCODE_AGENT_ENV` is `1` in your
shell and `happy agent whoami` answers `"ok":true` — a session Saycode ran leaves a row behind:

    happy agent ls --status

A row whose `state` is `ended` and whose `directory` is the root or one of the worktrees is a
Saycode session that died. Pair it with a Saycode candidate by what it last said: its
`lastAgentText` is the start of the last assistant text in that candidate's transcript (2).
It is empty for a session that died in the middle of a turn — pair that one by its `summary`
against what the transcript was doing, and ask the person when two rows could match. Name an
ended row that pairs with no candidate to the person apart, with its `summary`. A Saycode
candidate left without an id — outside Saycode, or paired with no row — is still never
resumed in a pane: the person reopens it from Saycode's session list (9).

**A session's transcript** is `~/.claude/projects/<slug>/<sessionId>.jsonl`, one JSON object
per line. The slug is a directory with every character that is not a letter or a digit
turned into `-` (`/home/me/repo/.worktrees/moai-ab12` is `-home-me-repo--worktrees-moai-ab12`).
Which directory is not fixed: a worker that entered its worktree from the root has kept its
transcript under the root's slug on one Claude Code version and under the worktree's on
another, so do not work the slug out — find it by id:

    ls ~/.claude/projects/*/<sessionId>.jsonl

**When the records are gone too**, look under the root's slug and under each worktree's slug
for every `*.jsonl` that last moved around the time they died — the root's slug may hold the
supervisor's and a worker's both, so not only the newest one. A line's `cwd` and `sessionId`
say where that session last stood and which id to resume; its `timestamp` says when it last
moved.

## 2. Draw the state each was in

Read each candidate's transcript from the end — the last user line and the last assistant
line — and look at where it stood:

- **Role.** The supervisor's transcript runs `moai-supervise`; a worker's holds the
  supervisor's message naming `references/worker.md`. A session that is neither is brought
  back the same way, as a worker
- **Work.** The issue or epic id it held, and what it was doing or waiting for — a report,
  a review, a person's decision, a build
- **Died at** — the `timestamp` of its last line
- `git -C "<cwd>" status --short` — what it left uncommitted. In the root, leave `.moai/` out:
  the supervisor's steps commit the tracker once an epic closes or a round stops, so rows wait
  there by design, and they are every session's, not this one's
- `moai show <id>` — a `Next:` note on that id says where the session meant to go on

Show the person **one table**, a row per session: role, name, `cwd`, work id, what it was
waiting for, died at, uncommitted files — and the Saycode id of a Saycode session.
Under the table, name in one line what 1 dropped as left or as an older crash — not what is
back already: each `sessionId` and `cwd`, with the command and UTC time for a conversation
left, or that it is an older crash. Bring one back when the person names it. Then go on —
they asked for recovery already.

## 3. Point out what died with it

- **Background work that never returned.** A background launch is an `Agent` or `Bash`
  `tool_use` whose result reads `Async agent launched` (with its `agentId`), `Command running
  in background with ID: <id>`, or — a command that ran past its timeout —
  `moved to the background (ID: <id>)`. Whether the input carries
  `"run_in_background": true` differs by version and the timeout case carries nothing, so read
  the result; when it ends, a later user line carries a
  `<task-notification>` whose `<task-id>` is that id. A launch with no such line after it died
  with the session — the resumed session will never hear from it, and what it
  changed is uncommitted in that session's `cwd`
- **A broken target link.** In the root and each worktree, `target` may be a link to
  `/tmp/cargo-target/<name>`, and a restart can empty `/tmp`:

      readlink "<cwd>/target"
      test -e "<cwd>/target" || echo dangling

  Make the directory again, `mkdir -p /tmp/cargo-target/<name>`, so builds land there. The
  build output is gone: `./target/release/moai` needs `cargo build --release` before anything
  calls it. Do not build it yourself — the resumed session does

## 4. The text each one gets

One block per session, written to a file in your scratchpad:

    Recovery: this session died at <time> (<what happened>) and was resumed.
    - Background work that never returned: <each launch and what it was for>. It is dead,
      do not wait for it; what it changed is uncommitted in <cwd>.
    - git status --short in <cwd>: <files, or clean>.
    - target -> /tmp/cargo-target/<name> was gone and is made again; build before you
      call ./target/release/moai.
    Go on from where you stopped: <work id>, <what it was waiting for>.

Leave out a line that does not hold. The supervisor's block adds one line: **the workers are
back in new sessions and their names may have changed — run `ListAgents` again** before you
send or wait for a report.

**Workers first, the supervisor last**, in every way below — the supervisor's `ListAgents`
has to see the workers when it starts. A Saycode session is back only once the person
reopens it (9), so when a worker is one, give the person its line first and open the
supervisor's pane — or print its line — only after they say that worker is back.

## 5. Inside tmux — open a pane each

`$TMUX` is set in your shell and does not start with `/tmp/cmux-` (that one is cmux's stand-in —
6 below). For each session that is not a Saycode session (9), in that order. The panes open in
the window of `$TMUX_PANE` — inside a session Saycode's daemon started, that is the daemon's
pane, not yours — so say which window they are in:

{open_resume}

**No other flag**, and keep the double quotes around `<cwd>` — a path with a space stays one
argument. A `--resume` that fails at once (no such conversation) keeps its pane and its error.

{KEPT_PANE}

Then, as a separate call, look once: when its `❯` box shows and is empty
("Is the input box empty" above), paste the block:

    tmux load-buffer -b moai-recover <file>
    tmux paste-buffer -p -d -b moai-recover -t <pane>
    tmux send-keys -t <pane> Enter

In a pane you opened here, the session map's `pane` for the resumed session may stay `-`:
Claude Code records its tmux pane once, as it starts, and can miss it under load. There its row
reading that `sessionId` `alive` is what "alive in that pane" asks — the `%N` is the one
`split-window` printed. If the box has not shown yet, look again after your next step. A prompt
in the pane (trusting the folder, say) is the person's to answer — tell them which pane. When
all are open, tell the person which pane is which session.

## 6. Inside cmux — open a tab each

`CMUX_SURFACE_ID` is set in your shell, `$TMUX` is not or is cmux's stand-in
(`/tmp/cmux-…`), and `HERDR_ENV` is not `1` (a herdr running in a cmux tab is 7) — and the cmux
is 0.65.0 or later:
`cmux capabilities` lists `surface.input_state` in its `methods`. On an older cmux, tell the
person that this way needs cmux 0.65.0, and go to 8; when it prints an error instead of a
`methods` list, tell them what it said, and go to 8. For each session that is not a Saycode
session (9), in that order:

    cmux --id-format both new-split right --surface "$CMUX_SURFACE_ID" --command 'cd "<cwd>" && claude --resume <sessionId>'

If `<cwd>` contains `!`, do not build this command: tell the person the path and sessionId, because the destination interactive shell can expand it. **No other flag**, and keep the double quotes around `<cwd>` inside the single ones;
write each `'` in the path as `'\''` there. It prints `OK surface:<n> (<UUID>) workspace:<n> (<UUID>)` — the first UUID
is the new tab, the second your workspace. The command is typed into the tab's shell, so the
shell stays when `claude` exits, and the split does not take focus. **If cmux refuses a split**
— no space for a new pane, as every split lands in your row, or it cannot find your tab in the
workspace this session started in — open no more: the sessions left, the supervisor among them,
get the lines of 8, and tell the person what it said. When all are open, even the splits out
once:

    cmux rpc workspace.equalize_splits '{{"workspace_id":"<workspace UUID>"}}'

Then, as a separate call per tab, look once: when its box is empty ("Is the input box empty"
above — the session map reads the resumed session `alive` in that tab), paste the block:

    cmux paste --surface <surface> --submit - < <file>

The lone `-` reads the file from stdin. If cmux refuses — someone's words or a dialog in the
box — do not try again; tell the person. If it warns that the text was pasted but the submit key
was not sent, do not paste again either: tell the person the block stands unsent in that tab's
box. If the box has not shown yet, look again after your next step. A prompt in the tab (trusting
the folder, say) is the person's to answer — tell them which tab. When all are open, tell the
person which tab is which session.

## 7. Inside herdr — open a pane each

`HERDR_ENV` is `1` and `$HERDR_PANE_ID` is set in your shell, and `$TMUX` is not set or is cmux's
stand-in (`/tmp/cmux-…`) — a real tmux inside a herdr pane is 5, and a herdr inside a cmux tab is
this one. This way needs herdr 0.8.0 or later. Look once, before the first pane:

    herdr --version
    herdr pane current --current

If the version is older than 0.8.0, tell the person that this way needs herdr 0.8.0, and go to 8.
When either line prints an error instead — a socket it cannot reach, a sandbox — tell them what it
said and go to 8: an error says nothing about the version. `$HERDR_PANE_ID` unset means this shell
does not stand in a pane of herdr's, so there is no pane of yours to split: say so, and go to 8.
For each session that is not a Saycode session (9), in that order, read your own pane's size, split
that pane, then start Claude Code in the new one. Every split narrows your own pane, so choose the
direction each time:

    herdr pane layout --pane "$HERDR_PANE_ID" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'
    herdr pane split --pane "$HERDR_PANE_ID" --direction <direction> --cwd "<cwd>" --no-focus
    herdr agent start <name> --kind claude --pane <new-pane> -- --resume <sessionId>

`rect` is your pane's size in cells. A cell is about twice as tall as it is wide: the direction is
`right` when `width` is at least twice `height`, and `down` otherwise. If the read prints nothing,
use `down` and tell the person that you could not read your pane's size. The split prints JSON; the
new pane's id, `<new-pane>`, is `.result.pane.pane_id`. It does not take
the focus, and the person's screen stays as it is. `--pane "$HERDR_PANE_ID"` is not optional: a
split that names no pane lands on the pane the person has in front of them. `<cwd>` stands in double
quotes (1) and reaches herdr as `--cwd`, not through a shell, so a `!` in it is no trouble.
`<name>` is herdr's own name for the agent, not the session's: `worker-<n>`, with the smallest `<n>`
(from 1) that no `name` among the live agents holds, read just before each start:

    herdr agent list | jq -r '.result.agents[].name // empty'

**Nothing after `--` but `--resume <sessionId>`**, as in 5 and 6. `agent start` takes a pane that stands at its shell prompt and returns once
Claude Code takes input, after 30 seconds at most: **never lengthen it with `--timeout`**.
**If herdr refuses** — no room for a split, or `agent start` gives up or prints an error (a
`--resume` that fails at once, no such conversation, is one) — open no more, and do not try the same
pane again. When the split made a new pane, look once at it as its own call before that session is
handed any line:

    herdr agent get <pane>

A slow start or a folder question can still bring Claude Code up there. When `agent` reads `claude` and
`agent_session.value` is that `sessionId`, the session is open: do not hand out its line, and do not
start it again. Otherwise it gets the lines of 8. Either way, the sessions left, the supervisor among
them, get the lines of 8. Tell the person how many opened, what herdr said, and which pane stands
without Claude Code in it; close nothing — that pane is theirs to close. With the line of 8 for a session whose pane was
opened, tell the person to look at that pane before typing the line: if Claude Code came up there
with that session, it is already open, and the line is not typed.

Then, as a separate call per pane, look once: when its box is empty ("Is the input box empty"
above — the session map reads the resumed session `alive`, and `agent get` gives the same
`sessionId`), paste the block:

    herdr agent prompt <pane> "$(cat <file>)"

The whole text is one argument; herdr pastes it into the box as one message and presses Enter once.
**Put no `--` before it** (0.8.0 reads `--` as an unknown option) and **do not add `--wait`**: it
holds your call open for the session's whole turn. If herdr refuses or errors, do not try again;
tell the person which pane and what herdr said — the block may stand in its box. If the box has not
shown yet, look again after your next step, as its own call. A question in the pane (trusting the
folder, say) is the person's to answer — tell them which pane. When all are open, tell the person
which pane is which session.

## 8. Outside tmux, cmux and herdr — say what to type

None of the ways above stands: open nothing. Print, per session in the same order, the line the
person types in a terminal of their own, and under it the block to paste once its box shows:

    cd "<cwd>" && claude --resume <sessionId>

If `<cwd>` contains `!`, do not print this command: tell the person the path and sessionId so they can quote it themselves. The destination is an interactive shell, which can expand `!` even inside double quotes.

A Saycode session gets the line of 9 instead.

## 9. Saycode sessions — say how to reopen them

No `happy agent` verb brings an ended session back, and you open none in its place — a new
session from `spawn` is not the one that died. The person reopens each, in the same order as
above: in Saycode's session list, or in a terminal of their own:

    happy resume <saycode id>

It resumes the conversation in the path Saycode saved, **in the foreground of the terminal
that runs it** — so never run it yourself; print it, and under it the block of 4 to paste once
its box shows. A session with no Saycode id (1) has only the session list: name it by its
`cwd`, its `sessionId` and what it was doing. Whether it comes back under the same Saycode id
is not verified: add to the supervisor's block that it reads `happy agent ls --status` again
before it sends.
"#
    )
}

/// 되짚기(7-1)가 에픽 목적에 걸리는 backlog 를 선 에픽의 멤버로 되찾는 줄(moai-l288).
/// **이것도 promote 다**(moai-f3ml) — `add` 와 손 닫기로 적었던 판은 "backlog 를 일감으로 바꾸는
/// 길은 promote 하나" 를 어겼고, 그것을 지키던 시험에서 이 줄을 빼야 했다.
///
/// **`-C <루트>` 를 줄에 박는다.** 7-1 은 워크트리에서 치는데, 글로만 "4-1 대로" 라고 적고 줄을
/// 맨 `moai` 로 두면 그대로 옮겨 친 줄이 워크트리의 `.moai` 에 멤버를 세운다 — 병합에서 스냅샷이
/// 부딪히거나, 4-1 이 시키는 `git -C <워크트리> checkout -- .moai` 로 그 멤버가 사라진 채 에픽이 닫힌다.
/// `<루트>` 는 감독이 채우는 자리라 받은 줄에 실제 자리가 박혀 온다. 다른 자리 이름은 그 목록과
/// 겹치지 않는다 — 겹치면 맡긴 backlog 의 값이 이 줄에 미리 박힌다(`<등급>` 와 같은 덫).
const RECALL: &str = "moai -C \"<root>\" backlog promote <backlog id> -e <epic> --from -";

/// 7 이 `/code-review` 를 못 부르고 손으로 돈 리뷰의 첫 줄(moai-nzmp.ayq). 2026-10-14 saycode-extensions 회차에 일꾼 둘의
/// `/code-review` 가 규칙 3 에 막혀(다른 세션이 집은 줄을 초점으로 읽었다, moai-pyi4) 리뷰를 손으로 돌렸는데, 그 글을 리뷰
/// 이슈에 남기는 길이 없어 한 창은 안 남겼고 한 창은 리뷰어의 말처럼 남겼다. 머리 한 줄이 둘을 가른다 — 다음 사람이
/// `/code-review` 가 훑은 것과 일꾼이 제 눈으로 본 것을 섞지 않는다.
/// 그 명령 이름을 글자로 안 쓴다 — 브리프에 `/code-review` 가 하나라는 시험이 멤버 리뷰가 돌아오는 것을 잰다([`review_brief`] 와 같다).
const MANUAL_REVIEW: &str = "Manual review: the review command was refused by rule 3 — <the refusal's first line>";

/// 리뷰 이슈의 일한 AI 줄 — 세션과 서브에이전트가 **같은 줄**을 쓴다(moai-nzmp.fi4). 서브에이전트 길에만 서 있어 세션
/// 일꾼의 리뷰 이슈에는 아무도 안 적었다.
const REVIEW_WORK: &str = "moai note <review id> 'model: anthropic/<model it ran> (<grade> — epic-end review)'";

/// 9-1 이 빠진 멤버를 찾는 줄(moai-nzmp.fi4). 같은 회차에 세션 일꾼의 `model:` 줄이 몇 멤버에 없었다 — 9-1 은 닫기
/// 바로 앞의 걸음이라 병합이 막혔다 다시 돈 창이 건너뛴다. 노트를 읽은 값(`work`)이 늘 서는 배열이라 빈 배열이 곧
/// "아무도 안 적었다" 다. `--all` 은 이미 닫은 멤버까지 든다.
const UNWRITTEN: &str = "moai -C \"<root>\" show -e <epic> --all --json | jq -r '.[] | select(.work == []) | .id'";

/// 4-3 의 멤버를 훅이 막았을 때 대신 세우는 줄(moai-nzmp.e05). backlog 는 규칙 1 밖이고 `-e` 가 7-1 의 되찾기
/// ([`RECALL`])와 감독의 손을 그 에픽으로 잇는다. 2026-10-14 saycode-extensions 회차에 일꾼이 4-3 멤버를 만들다
/// 거절되자 거절문이 내민 남의 에픽(다른 세션이 집은 줄의 것)에 세울 뻔했다 — 브리프에 갈 길이 없었다.
const PARKED_MEMBER: &str = "moai -C \"<root>\" backlog add '<what>' -e <epic>";

/// 그 줄을 보고(12)에 싣는 꼴 — 감독의 5 가 이 머리로 읽어 멤버로 펼친다. 거절문의 근거 줄을 옮겨 실어야 감독이
/// 그 줄을 왜 이 세션의 것으로 읽었는지를 사람에게 보인다.
const REFUSED_MEMBER: &str =
    "member refused: <backlog id> for <epic> — rule 1 read <ids> as this session's (<their why lines>)";

/// 7 에서 리뷰 이슈를 세우며 멤버를 `review` 칸에 세우는 줄(사용자 결정 2026-10-03, moai-vxld).
/// 리뷰가 도는 동안 아무도 손대지 않는 멤버가 보드에서 `in_progress` 로 "하는 중" 을 말했고,
/// 브리프가 칸을 말하지 않아 창마다 옮기기도 두기도 했다.
///
/// **`--from in_progress` 가 첫 칸의 멤버를 거른다.** 4-3·7-1 로 남긴 멤버는 이 리뷰가 안 본
/// 일이라 `review` 에 서면 안 되는데, 글로 "빼라" 고만 하면 옮겨 친 줄이 그것까지 세운다 —
/// 본 칸이 다르면 옮기지 않는 `--from` 이 그 판단을 대신 한다.
const TO_REVIEW: &str = "moai -C \"<root>\" mv <member> review --from in_progress";

/// `review` 칸이 없는 저장소에서 [`TO_REVIEW`] 가 받는 거절의 머리. 칸 이름은 config 가
/// 정하는데, 브리프는 2 에서 이미 `in_progress`·`todo` 를 이름으로 박았다 — 그래서 칸이 있는지
/// 미리 알아내는 자리(감독이 채우는 `<review column>`, 보드를 먼저 읽는 걸음)를 두지 않고 이
/// 거절을 답으로 읽게 한다(사용자 결정, moai-vxld). 기본 칸과 `init` 이 적는 config 에는
/// `review` 가 든다 — 없는 것은 `statuses` 를 손으로 바꾼 저장소다.
/// `the_brief_stands_members_in_review` 가 이 글을 `refuse.no_column` 의 영어 글과 견준다.
const NO_REVIEW_COLUMN: &str = "`review` is not a column";

/// 메시지의 한 줄 — **워크트리에 들지 말라**(moai-9js2.3tl, 2026-10-25 사용자 결정). 걸음 파일의 "Stay in the root"
/// 절이 같은 말을 하지만, 그 절을 읽기 전에 `EnterWorktree` 를 부르는 창이 있다 — 그 한 번이 사람에게 승인 창을 띄운다.
/// 새 일과 거둔 일(감독 0)이 같은 줄을 싣는다: 거둔 일은 첫 두 줄만 바꿔 보낸다.
///
/// **[`message`] 의 글 위에 둔다**(리뷰 moai-9js2.s4s) — 그 글과 `fn message` 사이에 끼우면 rustdoc 이 메시지의 계약
/// 글 전부를 이 상수에 달고 `fn message` 는 글 없이 남는다.
const STAY_LINE: &str = "Worktree: stay in the root and reach it by absolute path — never EnterWorktree, every call into .worktrees/ asks the person to approve it";

/// 감독이 일꾼에게 `SendMessage` 로 보내는 메시지 — 맡길 일(첫 줄)과 감독이 채운 자리들(moai-obxm). 첫 줄이
/// [`worker`] 의 파일(`<steps file>`)을 읽고 몇째 걸음부터 할지를 댄다(moai-fim6). **일꾼이 아는 것은 이 메시지와 그 파일뿐이다** — 감독 스킬의 다른 절을 가리키면 일꾼에게
/// 없는 글을 가리키는 것이라(첫 판의 "아래 공유 main" 이 그랬다), 감독만 아는 값은 모두 자리로 싣는다. 자리마다 읽는
/// 법은 일꾼 글의 "The assignment" 가 댄다.
///
/// **보고할 곳은 자리가 아니다** — 메시지의 `from` 이 감독이다. 옛 편지의 `Supervisor <my name>` 은 출석(`hello`)이
/// 준 이름을 실었는데 출석을 걷었다. `After the report:` 도 걷었다 — 일꾼은 보고하고 턴을 끝내고, 다음 메시지가 깨운다.
///
/// **줄 머리의 낱말이 계약이다** — 일꾼 글이 `Model:`·`Base branch:` 따위를 그 이름으로 가리킨다.
/// `the_message_carries_every_slot_the_steps_read` 가 둘을 견준다.
fn message() -> String {
    format!(
        r#"    {BACKLOG_FIRST}
    Read first: moai show <id>
    {MODEL_SLOT}
    {EFFORT_SLOT}
    {WORKER_SLOT}
    {SUBAGENTS_SLOT}
    {WRITING_SLOT}
    {BESIDE}
    Root branch: <root branch>
    Base branch: <base branch>
    Milestone: <milestone>
    Due: <due>
    Root: <root>
    Subdir: <subdir>
    Person: <person>
    {STAY_LINE}"#
    )
}

/// 감독의 2-2 가 펼치기를 맡기는 메시지의 첫 줄(moai-w25x.jby) — 이미 펼친 에픽을 걸음 2 부터. 4-3 으로 남은 멤버를
/// 보낼 때(감독 5)와 한 줄이라 한 자리에 둔다.
pub(crate) const PLAN_FIRST: &str = "You are handed epic <epic> — <title>. It is already unfolded; do not promote. Read <steps file> and follow its steps from step 2.";

/// [`message`] 의 첫 줄 — backlog 를 걸음 1 부터(펼치기부터) 맡긴다. `moai supervise message` 가 backlog 에 같은 줄을
/// 쓴다: 둘로 적으면 Codex 에 붙이는 배정만 다른 걸음을 가리키는 날이 온다.
pub(crate) const BACKLOG_FIRST: &str =
    "You are handed backlog <id> — <title>. Read <steps file> and follow its steps from step 1.";

/// 감독이 `plan` 역할의 모델로 세우는 펼치기 서브에이전트의 프롬프트(moai-w25x.jby, 2026-10-26 사용자 결정). 역할 표의
/// `plan` 이 어디에도 안 쓰였다 — 일꾼은 제 모델로 펼쳐, 사람이 그 키를 적어도 안 들었다(리뷰 moai-9tqo.jdi 15번).
///
/// **일꾼의 걸음 1 이 하던 것을 그대로 옮긴다** — `--dry-run` 을 먼저 보고, 짧은 새 제목, 마일스톤과 기한을 에픽에,
/// **죽은 릴리스는 걷는다**(리뷰 moai-w25x.54r) — 일꾼은 걸음 2 부터 받아 걸음 1 의 그 줄을 안 지난다. 걷던 판은 닫힌
/// 릴리스를 `promote` 가 데려온 채 두어, 집는 순간 그 릴리스가 다시 돌아 `ready` 가 밖의 일을 통째로 감췄다.
/// 그 위에 **멤버의 본문을 채운다** — 펼치는 손이 코드를 읽은 손이라, 일꾼이 같은 조사를 다시 안 하게 한다. 난이도를
/// 멤버마다 돌려줘 감독이 역할(2-1)을 백로그가 아니라 멤버로 잰다. 집기·워크트리·코드는 일꾼의 몫이라 안 한다.
///
/// **펼치기가 쓸 자리는 3 의 자리 이름을 안 쓴다**(같은 리뷰) — 감독은 이 글을 "3 처럼 채워" 보내므로, `<title>`·`<why>`
/// 를 여기서 펼치기의 몫으로 쓰면 감독이 backlog 제목과 제 까닭으로 채워 버린다. 감독이 채우는 것은 머리의 자리뿐이다.
/// **다 지은 에픽에 `Sent:` 를 단다** — 감독이 그 사이에 다시 서면 보내지 않은 에픽을 아무 읽기도 못 찾는다. 걸음 3·4
/// (릴리스·기한·본문) 뒤에 단다: 다시 선 감독은 그 표가 선 에픽을 곧장 걸음 2 부터 보내므로, 앞에 달면 덜 지은 에픽이
/// 간다. 릴리스를 기한보다 먼저 건다 — 죽은 릴리스의 이른 기한이 사람의 기한을 거절한다(일꾼의 걸음 1 과 같은 차례).
fn plan_brief() -> String {
    let milestone_attach = MILESTONE_ATTACH.replacen("moai ", "moai -C \"<root>\" ", 1);
    format!(
        r#"You unfold backlog <id> — <title> — for the supervisor of this repository. You split it
into an epic and its issues; you do not develop it, pick anything up, raise a worktree or
change a repository file — the tracker and your scratchpad are yours. Create `<scratchpad>/<backlog id>/` before writing any plan files. Use that directory until the epic exists; then create `<scratchpad>/<epic>/` and use it for all subsequent bodies and review files. Never share a task directory across concurrent work.
Root: <root>
Milestone: <milestone>
Due: <due>
Person: <person>
Writing: <writing>

{core}

1. Read it — moai -C "<root>" show <id> — and as much of the code as the split needs. If it
   already stands done, hand back `already unfolded: <id>` and stop: unfolding again puts up
   two epics.
2. Write the plan: one `# <epic title>` line and one `- [pN] <member title>` line per issue. A plan
   line becomes the title verbatim, so write short new titles. Look first, then unfold:
   moai -C "<root>" backlog promote <id> --dry-run --from -
   moai -C "<root>" backlog promote <id> --from -
3. Hang the release on the epic, then the deadline, each unless its slot says `none` — the
   release first, as a dead one's earlier deadline refuses the person's. `Milestone: none`
   clears nothing `promote` carried, but for a dead release: when a line `promote` printed
   names the release it carried as already closed or deferred, clear it — left on, it
   re-opens a release that is out, or takes the whole plan out of the plan:
   {milestone_attach}
   {MILESTONE_CLEAR}
   moai -C "<root>" edit <epic> --due <due>
   A refusal because the day is later than the milestone's leaves the epic as it stands.
4. Give the epic a body, as `Writing:` says — `detailed`: the epic headings of the shared instructions above; combine it with the backlog context already carried onto it in a scratch file and write that combined body with `moai -C "<root>" edit <epic> -b - < <epic body file>`. Give every member a body the worker can start from, as `Writing:` says. `detailed`: these
   headings, each a list, with the two the shared instructions add after `what is decided` —
   {DETAILED_BODY}.
   `brief`: what to change · where (file and function) · how to test it. A design question the
   backlog and its notes do not settle goes in it, open, for the worker to ask — do not
   settle it here. Write each body under `<scratchpad>/<epic>/`, using a distinct filename per member, and run
   moai -C "<root>" edit <member> -b - < "<scratchpad>/<epic>/<member>.md"
5. Mark the epic, last — a supervisor that starts again sends an epic it finds marked so, so
   mark it only once 3 and 4 stand:
   {PLAN_SENT}
   Then hand back. The first line is Model ran: anthropic/<your real model name> — the name in
   your system prompt, not an alias. The second is epic: <epic id>. Then one line per member,
   <member> <{levels}> — <reason>, on this rubric:
{rubric}
   Open the reason with `docs` for a member that only touches the wiki or the CHANGELOG, and
   with `bulk` for sorting, summing up or the same mechanical fix many times. Then a line
   `not hung: <what and why>` for each release or deadline 3 left as it was or cleared.
   If you could not unfold, the first line after Model ran: is `not unfolded: <reason>`."#,
        core = plan_core(),
        levels = DIFFICULTY.iter().map(|(level, _, _)| *level).collect::<Vec<_>>().join("|"),
        rubric = indent(&difficulty_rubric(), "   - "),
    )
}

/// 펼치기가 걷는 죽은 릴리스의 줄(리뷰 moai-w25x.54r) — 일꾼의 걸음 1 이 같은 일을 `moai edit <epic> --milestone none` 으로
/// 한다. 펼치기는 루트를 자리로 받으므로 `-C <root>` 를 단다.
const MILESTONE_CLEAR: &str = "moai -C \"<root>\" edit <epic> --milestone none";

/// 펼치기가 펼친 에픽에 다는 보낸 표(리뷰 moai-w25x.54r) — 감독의 1 이 `moai show -g 'Sent:'` 로 다시 읽는 그 낱말이다.
/// 감독이 일꾼에게 보내면 그 일꾼의 `Sent:` 가 뒤에 선다.
const PLAN_SENT: &str = "moai -C \"<root>\" note <epic> 'Sent: plan <id>'";

/// 리뷰 브리프를 넘기는 파일(moai-i26i.p00). 에픽마다 한 디렉터리라 나란히 도는 리뷰가 서로의 브리프를 안 덮는다.
/// 갈래 글의 절과 걸음 7 의 `Agent(…)` 줄이 이 한 글을 쓴다 — 따로 적던 판은 절이 경로를 넘기라 하고 7 은 글을 통째로
/// `prompt` 에 실으라 했다.
const REVIEW_BRIEF_AT: &str = "<scratchpad>/<epic>/brief.md";

/// 서브에이전트 일꾼이 7 에서 세우는 리뷰 서브에이전트의 프롬프트(moai-9tqo.p1p). **리뷰는 일꾼의 중첩
/// 서브에이전트로 돈다**(2026-10-12 사용자 결정 5) — 일꾼 안에서 부른 리뷰는 일꾼의 모델을 물려받으니(moai-9tqo.fxp
/// 4: `code-review` 포크의 모델이 부른 쪽의 것이었다), `review` 역할의 모델로 따로 세워야 그 모델로 돈다.
///
/// fxp 가 잰 사실이 글의 뼈다 — `Skill(code-review, "<등급> --fix <워크트리>")` 는 그 자리에서 돌지 않고 **백그라운드
/// 포크**로 뜨므로 끝난 알림을 기다린 뒤 돌려준다; 경로 대상은 그 워크트리를 보고 `--fix` 는 커밋 없이 작업 트리에
/// 남긴다; 서브에이전트는 제 실명을 시스템 프롬프트에서 안다(`Model ran:`).
///
/// **`/code-review` 라는 글자를 안 쓴다** — 브리프에 그 명령이 하나라는 시험(`the_supervisor_picks_a_model_by_difficulty`)
/// 은 멤버마다 보던 판이 돌아오는 것을 잰다. 이 프롬프트는 같은 에픽 끝 리뷰를 다른 손으로 부르는 것이라 셈에 안 든다.
/// 다섯 자리([`REVIEW_ANGLE`])는 옮겨 싣지 않고 걸음 파일의 절을 가리킨다 — 두 벌이면 한쪽만 고쳐진다.
fn review_brief() -> String {
    let over = indent(REVIEW_OVER_LIMIT, "   ");
    format!(
        r#"You run the epic-end review of <epic> — <title> — for the worker that raised you. You are a
subagent of the same session, so the hook reads you as that worker.
Worktree: <root>/.worktrees/<epic>, on branch worktree-<epic>
Range: from <merge-base hash> (where the branch left <base branch>) to HEAD
Review issue: <review id>, picked up already; its body is the angle — moai -C "<root>" show <review id>
Grade: <grade>
Root: <root>

1. Run the review on that worktree: Skill(code-review, "<grade> --fix <root>/.worktrees/<epic>").
   It runs as a background fork of its own — wait for the notice that it ended, and do not
   hand back before it. If the hook refuses it (rule 3) and the review issue above is picked
   up, do not work around the hook: review the range by hand at that grade, fix in the working
   tree, and open the text of 4 with the line below — "If the review stays refused" in
   <steps file>, 7
   {MANUAL_REVIEW}
2. Its fixes stay in the worktree's working tree, uncommitted. Do not commit, reset, rebase
   or amend there — the worker takes them in. If anything you started still runs, stop it
   with TaskStop
3. Hold what came back against "Five places the review keeps finding" in <steps file>, and
   look yourself at any of the five the review left out
4. Leave the reviewer's own words on the review issue — write them to
   `<scratchpad>/<epic>/review.md`, beside this epic's `brief.md`, and run
   moai -C "<root>" note <review id> -b - < "<scratchpad>/<epic>/review.md"
{over}
5. Hand back with SubagentHandback. The first line is Model ran: anthropic/<your real model
   name> — the name in your system prompt, not an alias. When 1 ran the review by hand, the
   second line is Manual review. Then what was fixed (finding number, file) and what was left,
   by finding number"#
    )
}

/// 일꾼의 걸음 파일 둘의 이름(moai-w25x.mgu) — 본 글과 갈래 글이 서로를 이 이름으로 가리킨다.
pub const STEPS_FILE: &str = "worker.md";
pub const BRANCHES_FILE: &str = "worker-branches.md";

/// 일꾼의 걸음 — 감독 스킬의 `references/worker.md`(moai-obxm). 감독의 [`message`] 가 첫 줄에서 이 파일을 읽으라고 이른다
/// (moai-fim6). 일꾼이 하는 일을 바꾸지 않는 내력·측정 글은 여기 안 싣는다 — 그것은 이 주석과 커밋 메시지에 선다.
/// 일꾼 스킬(`moai-work`)을 걷었으니 일꾼이 지킬 것은 모두 여기 적는다.
///
/// **Claude Code 의 것이다**(2026-10-06 사용자 결정). 감독 스킬이 Claude Code 에만 심기니 이 글을 받는 창도 Claude
/// Code 다 — 낱말표의 *기울인* 걸음 이름을 걷고 도구를 바로 적는다(`ExitWorktree(keep)`·`AskUserQuestion`·
/// `/code-review`·`/model`·`TaskStop`·`/clear`). Codex·Antigravity 를 위한 갈래 글도 걷었다. `EnterWorktree` 는 부르지
/// 말라는 말로만 선다(moai-9js2) — 시험이 `EnterWorktree(path)` 가 다시 서면 붉어진다.
///
/// **고리가 없다.** 출석·기다림·편지(`moai hello`·`moai inbox`·`moai send`)를 걷었다 — 메시지가 창을 깨우고, 일꾼은
/// 보고하고 턴을 끝낸다. 다음 메시지가 다음 일이다.
///
/// **리뷰 줄은 규칙 3 의 조각으로 적는다.** 손으로 줄인 `-t review --parent <에픽>` 은 관점(`-b`)이 빠져, 에픽 리뷰가
/// 무엇을 왜 보는지 없이 섰다.
///
/// **닫기는 워크트리를 지운 뒤다.** 워크트리가 남아 있으면 훅이 그 에픽을 옆 워크트리의 일로 읽을 수 있어
/// (`worktree::away`) — 이 세션이 집은 줄이 아니면 — `-m` 없는 리뷰 닫기를 못 막는다. 충돌과 시험은 워크트리에서
/// 풀고, 루트 병합이 막히면 되돌리고 돌아간다. 루트를 고치지 않는 것은 규칙 2 가 다시 지킨다 — 쥔 줄이 모두 제
/// 워크트리를 가지면 루트 체크아웃에 쓰는 것을 막고 같은 파일의 워크트리 경로를 낸다(moai-9js2.3xn, `hook::homed`).
///
/// **워크트리에는 세션도 서브에이전트도 들지 않는다**(moai-9js2, 2026-10-25 사용자 결정) — 그 절([`STAY_IN_ROOT`])이
/// 둘의 걸음 앞에 한 번 선다. `.worktrees/` 로 드는 `EnterWorktree` 는 부를 때마다 사람에게 승인을 물었다.
///
/// **서브에이전트 길은 한 절과 걸음마다 한 줄이다**(moai-9tqo.p1p). 서브에이전트에는 `EnterWorktree`·`AskUserQuestion`·
/// `/model` 이 없다(moai-9tqo.fxp) — 걸음을 두 벌로 적으면 한쪽만 고쳐지니, 규칙은 "In a subagent" 절에 한 번 서고
/// 더 할 말이 있는 걸음(1·2·4·7·9-1·10·12)만 **In a subagent** 줄을 단다 — 3 은 세션도 루트에서 띄우고 안 들게 되어
/// 두 길이 같은 걸음이 되었다(moai-9js2). 보고는 노트가 먼저다 — 감독이 다시
/// 섰으면 끝난 알림이 사라진다.
///
/// **보고가 마지막이다**(moai-snyk). 감독은 보고를 받고서야 다음을 보낸다 — 보고 뒤에 `Next:` 노트를 적던 판은
/// 감독이 읽을 때 노트가 없었다. 그래서 11 이 노트, 12 가 보고다.
///
/// **넘칠 때의 길도 여기 적는다**(리뷰 moai-4u6b.5hl). 닫는 걸음이 싣는 것은 `(64KB 를 넘으면 요약)` 한 마디뿐이라,
/// 이 글만 받은 일꾼은 줄이라는 말은 읽고 **요약이라고 밝히라는 말은** 못 읽었다 — 밝히지 않은 요약은 다음 사람이
/// 리뷰어의 말로 읽는다.
///
/// **마일스톤 일은 마일스톤 가지로 병합한다**(2026-10-08 사용자 결정, moai-nvju). 그 가지는 루트 밖의 오래 사는
/// 워크트리(`.worktrees/milestone-<id>`)에 체크아웃돼 있어, 병합과 그 HEAD 대조와 `branch -d` 를 **루트에서
/// `git -C <그 워크트리>`** 로 친다. 충돌도 그 워크트리를 절대 경로로 겨눠 푼다 — 일꾼은 어느 워크트리에도 들지 않는다
/// ([`STAY_IN_ROOT`], moai-9js2).
/// `branch -d` 를 루트에서 치면 루트의 가지가 아직 그 병합을 안 들어 "not fully merged" 로 거절한다(재 봤다).
fn worker_full() -> String {
    let rule = indent(&model_rule(), "  ");
    let detail = indent(DETAIL, "  ");
    let review = make_review("--parent <epic>");
    let close = indent(&close_steps("<review id>", "moai"), "      ");
    let over = indent(REVIEW_OVER_LIMIT, "    ");
    let levels = difficulty_levels();
    // 잣대는 걸음 5 안의 글머리 목록이다 — 맨 줄로 두면 GitHub 에서 세 낱말이 한 문단으로 뭉친다(리뷰 moai-bkn4.c3d).
    let rubric = indent(&difficulty_rubric(), "   - ");
    let epic_rule = indent(&epic_review_rule(), "   ");
    let angle = indent(REVIEW_ANGLE, "   ");
    // 7-4 는 목록 밖의 문단이라 명령 줄이 네 칸이다(`the_worker_steps_follow_the_markdown_list_rules`).
    let wiki_commit = indent(WIKI_COMMIT, "    ");
    let untracked = tracker_out_of_git();
    let stand_in = crate::skill::CMUX_STAND_IN;
    format!(
        r#"# Worker steps

A supervisor — a Claude Code session running `moai-supervise` on this repository — sent you
a message that names this file. The message's lines are your assignment; this file is how to
do it. You know nothing else of the supervisor's conversation and need nothing else. **The
person comes first** — this window is theirs; when they speak, answer them.

## The assignment

The message's first line names the work and the step of this file to start from —
`from step 1` for a new backlog, `from step 2` for an epic already unfolded, or
`from "Carrying on stalled work"` for work a session left behind.

**This file is the path every assignment takes.** The rare branches stand in
`{BRANCHES_FILE}` beside it — read that file too, the section a line here names, when your
assignment takes one: `Person: away` ("When the person is away"), a `Subdir:` line ("A
subdirectory project"), `from "Carrying on stalled work"`, a review rule 3 keeps refusing
("When the review stays refused"), and, in a subagent, the review brief of 7 ("The review
brief").
The message's `from` is the supervisor — `<supervisor>` below; "tell the supervisor" is `SendMessage(to: <supervisor>, …)`.
A message the supervisor pasted into this window (`moai-tmux`, `moai-cmux` or `moai-herdr`) or sent as a Saycode prompt
(`moai-saycode`) carries no `from`; its last line,
`from: <name>`, names the supervisor instead. Every
other line fills a slot the steps use; a line the supervisor adds beyond those — who already
said yes to taking over a row that is not yours, say — belongs to the assignment as well.

- `Model:` — `<model>` and `<difficulty>`.
{rule}
- `Effort:` — `<effort>`, the reasoning effort that goes with the model. Like the model, a
  subagent was raised on it and a session's person sets it — you do not
- `Worker:` — `subagent` or `session`, how you were raised. A step that differs between the
  two says so in the step
- `Subagents:` — `<subagent ladder>`, the models you may raise subagents of your own on, one
  per role with its effort, for a piece of the work: `Agent(subagent_type: "general-purpose",
  model: <that role's model>, effort: <its effort>, …)`. If `Agent` refuses a model, do that
  piece yourself. Hand a piece to the role it reads as on the rubric in 5 — searching,
  summing up and the same mechanical fix many times to `bulk`; a piece of code to the role for
  development, or to `complex` when it touches the write path, concurrency, the storage format
  or hooks. Never to a lighter role than the piece reads as. What has to be decided stays in
  this window: a design question (4), what to take in from the review (7), the merge (8). A subagent of yours
  has no `EnterWorktree` — give it absolute paths under the worktree and the words of 4-1, 4-2
  and 4-3, and have it name its real model in what it hands back, for 9-1. The epic-end review
  stays as 7 says. `none` — do the work yourself
- `Writing:` — `detailed` or `brief`, the person's value the supervisor read this round. It
  stands for the board and for `moai writing --json` below: keep to it for tracker writing
  throughout the work, and pass it on to subagents of yours.

{detail}

- `Work running alongside:` — the worktrees and work beside you, and the files they hold (4-3)
- `Root branch:` — `<root branch>`, the branch the root checkout stands on. The supervisor read
  it in the root; do not read it again — read inside a worktree, it gives that worktree's own branch
- `Base branch:` — `<base branch>`, the branch your worktree splits from and merges back into.
  Outside every milestone it is `<root branch>`; inside a milestone it is that milestone's own
  branch, `milestone/<milestone id>` ("The milestone branch")
- `Milestone:` — `<milestone>`, the release the epic hangs (1)
- `Due:` — `<due>`, the deadline the person gave for this work, `YYYY-MM-DD`, or `none`.
  The epic hangs it (1); `none` hangs nothing and never stands for a day you make up
- `Root:` — `<root>`, the root checkout's place (4-1)
- `Subdir:` — `<subdir>`, only for a subdirectory project in a monorepo (3). Without it the
  root is the top of the repository
- `Person:` — `here`, or `away` ("When the person is away" in `{BRANCHES_FILE}`)
- `Worktree:` — the same words to every worker: you never go into the worktree, you aim at it
  ("Stay in the root")

Ask two things where the window stands now, before you move anywhere.
**If this window runs `moai-supervise` itself**, it is a supervisor, not a worker: do
nothing of it, reply to the message's `from` that you are a supervisor, and end the turn.
**If `Root:` is not this window's repository** — the window stands neither in it nor in one
of its worktrees — the supervisor took you for a worker by a name that only looks like its
repository's. Do nothing of it: reply to its `from` that you stand in another repository, and
end the turn.
The steps begin in the root the message names (`Root:`) — if this window stands anywhere
else in that repository, go there first: `cd "<root>"` from a subdirectory or from a worktree
a `cd` moved into, `ExitWorktree(keep)` from a worktree this session entered with
`EnterWorktree`.
A message that hands over no work is not work: if it asks something, answer it with
`SendMessage` to its `from`, and end the turn.

{STAY_IN_ROOT}

## In a subagent

When `Worker:` says `subagent`, the supervisor raised you with `Agent` inside its own session,
and four things a session has are not yours. The rule for each stands here once; a step that
needs more says so in a line of its own, **In a subagent**.

- **No `EnterWorktree` or `ExitWorktree`.** A session does without them too ("Stay in the
  root"); for you they do not exist
- **No `AskUserQuestion`, and nobody watches you.** Where a step asks the person, hand back
  instead and end (4). `Person: away` still decides by recommendation —
  "When the person is away" in `{BRANCHES_FILE}`
- **No `/model`.** The model and the effort you were raised on stay (the assignment's `Model:` line)
- **What you hand back is the report** (12) — `SubagentHandback`, and your turn ends with it.
  Where a step says to tell the supervisor and stop, that is your hand-back; where it says to
  tell the supervisor and go on, it goes in the report. A message that hands over no work is
  answered the same way
- **Your tool calls carry the supervisor's session.** The hook reads you two as one: your
  pick-ups are recorded as the supervisor's, its rules see what the supervisor's other workers
  hold, and the supervisor's turn-end holds what you hold

## Before the steps

{BRANCH_CHECK}

{untracked}

## The milestone branch

When `Base branch:` reads `milestone/<milestone id>`, the work is inside a milestone —
`<milestone id>` below is the part after `milestone/`. Every epic of that milestone merges
into that branch, not into `<root branch>`; `<root branch>` takes the milestone branch in
once, at the release, and the release is the person's, not yours. The branch is checked out
in a long-lived worktree of its own, `.worktrees/milestone-<milestone id>`, because the root
stays on `<root branch>` and git checks a branch out in one place only. You do not work in
it — you merge there (8) and nothing else — and you never remove it: it goes after the
release. Outside a milestone this section does not exist. `Milestone:` can say `none` while
`Base branch:` names a milestone — that milestone stands but has not started running, and
`promote` still carries it over in 1; the branch is where this work goes all the same, and
in 1 you hang `<milestone id>`, not `none`.

**Raise it if it is missing**, from the root, right before the `worktree add` of 3 — look
at `git worktree list` first. The first line raises the branch from the local
`<root branch>`; the second is for a branch that stands while its worktree does not. If
`worktree add` says the branch or the place already exists, a worker beside you raised it
first — look at `git worktree list` again and carry on with what stands

    git worktree add -b milestone/<milestone id> .worktrees/milestone-<milestone id> <root branch>
    git worktree add .worktrees/milestone-<milestone id> milestone/<milestone id>
If the repository's own worktree convention adds something to a new worktree (a link for
the build output, say), add it to this one too.

**Git aimed at the milestone's worktree runs from the root**, where you stand —
`git -C .worktrees/milestone-<milestone id> …`. That worktree is shared by every worker of the
milestone, like the root: if git refuses a merge there because one is already open
(`MERGE_HEAD`), it is another worker's — never `merge --abort` it; wait for it to finish
and run yours again. Before you merge into it, check its HEAD the way
the root's is checked; if it does not stand on the milestone branch, do not merge: tell the
supervisor

    git -C .worktrees/milestone-<milestone id> symbolic-ref -q HEAD      it has to be refs/heads/milestone/<milestone id>
**The milestone branch takes `<root branch>` in only at the release.** If this epic needs a
fix that landed on `<root branch>` after the milestone branch split off, take it in at that
moment, from the root, and then pull the milestone branch in 6 as usual. If it stops on a
conflict, resolve it inside the milestone's worktree, by its absolute path ("Stay in the
root"), never in the root

    git -C .worktrees/milestone-<milestone id> merge --no-ff <root branch> -m "merge: take <root branch> in for <epic>"

## The steps

1. Unfold it in the root — the one way to turn a backlog item into work is
   `moai backlog promote <id> --from -`. Unfold into an epic plus issues even for a single
   issue. Look at `--dry-run` first — that is for this window to see, not to show a person
   and ask. Showing a split plan to a person once is a step of work a person asked for
   directly; what a supervisor hands you is work a person already passed on. Design
   decisions are asked in 4.
   **In a subagent, measure before you unfold** — read the backlog against the rubric in 5
   first, and if it reads heavier than `Model:` says, hand back `{RAISE_HEAD} — <why>` and end.
   Nothing is unfolded yet, so the worker raised after you starts from step 1 as you did.
   If that backlog is already done (someone unfolded it), do not unfold: tell the supervisor —
   unfolding again puts up two epics. **Write a short new title** — a line in the plan
   becomes the issue title verbatim, so copying over a backlog item title that grew long while it
   was parked spreads that length into the issues. The original text stays on that backlog and
   the history leads back to it.
   Then hang the milestone on the epic you unfolded — `promote` brings over the body and the
   release the backlog stood in, and a milestone is inherited, so the epic alone carries it to
   every member and to the members added later in 4-3 and 7-1. Hanging the same one again
   changes nothing. **Hang only the `<milestone>` in the message, and nothing else**: work is
   never pulled into a running release, so a release you noticed running is not yours to
   attach — not to this epic, not to a member you create later. Inside this epic the release
   is inherited, which is the one door that stays open. **If `<milestone>` is `none` but
   `Base branch:` names `milestone/<milestone id>`**, that milestone stands and has not started
   running — hang that `<milestone id>` in its place: `none` would clear the release `promote`
   carried while the merge still lands on its branch. Otherwise, if `<milestone>` is `none`, this work
   stands outside every release — that is nothing running, or a backlog item that stood under none,
   or one whose release is already dead, and you cannot tell which from the word alone. What
   came over is still the release that backlog stood in, so read the line `promote` printed and clear a
   release that has already shipped or been deferred with `moai edit <epic> --milestone none`;
   a dead one is named on stderr. Under a deferred one the whole plan is out of the plan:
   not in `ready`, not in `held`, no warning

       {MILESTONE_ATTACH}
   Then hang `<due>` on the epic the same way, unless it is `none` — `none` hangs nothing
   and does not clear a deadline `promote` carried over from the backlog. The members are
   bounded by it without carrying it. If the write is refused because the day is later than
   the milestone's deadline, leave the epic's deadline as it stands and name it in the report

       moai edit <epic> --due <due>
2. Pick the members up with `moai mv <member> in_progress --from todo` in the root.
   **Pass the column you saw** — this is a place where several sessions share one `.moai`,
   and overwriting a row picked up beside you means two of you do the same work. A non-zero
   code means it is taken, so leave that member and tell the supervisor.
   **Do not commit the pick-up.** Every session reads the root's file, not git, so the row
   shows beside you the moment it is written; the one tracker commit in 11 carries it.
   **A member that is someone else's, or nobody's, is asked about** — the hook refuses that
   pick-up (rule 5). Ask the person watching this window — a yes the message already carries
   counts; on a yes, run the line the refusal hands you (`--take -m '<who said yes>'`), on a
   no leave that member and tell the supervisor.
   **In a subagent** there is nobody to ask: without a yes in the message, leave that member
   and name it in the report. Handed an epic `from step 2`, measure first as `Model:` says,
   before you pick anything up
3. Right after 2, branch from the local <base branch> with
   `git worktree add -b worktree-<epic> .worktrees/<epic> <base branch>` from the root, and do
   not go in: from here on aim every command at `<root>/.worktrees/<epic>` ("Stay in the
   root"). If the repository's CLAUDE.md says what a new worktree gets (a link for the build
   output, say), do that first. The name is the unfolded epic's id, not the backlog's.
   Inside a milestone the milestone branch has to stand first — raise it if it is missing
   ("The milestone branch").
   Until the worktree stands, the other sessions in the root read this member as their own focus.
   **If the message carries `Subdir:`**, the root is a subdirectory of the repository — work
   in that subdirectory of the worktree, as "A subdirectory project" in `{BRANCHES_FILE}` says.
4. Before you ask about a design decision, read the `Wiki` block of `moai show <member>` and
   `moai wiki search '<that place>'`; do not ask a person what the wiki already answers.
   Do not guess a design decision that is not in the notes — ask with `AskUserQuestion`;
   a person is watching the worker's window. With `Person: away` in the message, decide by
   recommendation instead ("When the person is away" in `{BRANCHES_FILE}`).
   **In a subagent** there is no `AskUserQuestion`: hand back with `SubagentHandback`, its
   head `{DECISION_HEAD}`, then the situation, options A and B, and your recommendation —
   and end. The supervisor asks the person and wakes you with the answer (`SendMessage`);
   carry on from where you stopped

4-1. **The tracker you edit is always the root's.** `<root>` is the root checkout's place,
   filled in by the supervisor — do not guess it from inside the worktree. **The tool moves
   that by itself** — even a bare `moai` typed inside the worktree reads and writes the
   root's tracker, and when it writes, one line says where. `moai -C "<root>" <command>` lands
   in the same place, so writing it that way is fine too. Short of a branch with no tracker
   in the root, the only thing that stops the move is `MOAI_HERE`, so **do not turn it on** —
   turn it on and that worktree's `.moai` changes, and the snapshots conflict on the merge
   (and merging them overwrites someone else's rows).
   Put `-e <epic>` on a backlog item you park mid-epic — it does not keep the epic open, and 7-1
   reclaims it through that even if the window is cleared or the work is taken over.
   **Give a review subagent the same words.** If that worktree's `.moai` changed anyway,
   undo it with `git -C "<root>/.worktrees/<epic>" checkout -- .moai` — aimed at the worktree:
   the same line in the root throws away every session's rows not committed yet, yours
   included — and if the row was already committed, undo that commit too and park it again
   from the root

4-2. **If you test tmux, do it on a separate server only** — `env -u TMUX tmux -L <unique name>`
   on every call. Put the epic id in the name so it cannot collide with the test servers of
   the workers beside you or of a review subagent. `-S <socket>` works too, but a socket path
   does not stand past the unix limit (about 100 bytes), and a scratchpad path is usually too
   long. Never use `kill-server` or `kill-session` without `-L`/`-S`: inside tmux a bare
   `tmux` goes to the person's default server and kills every session, and `TMUX_TMPDIR` does
   not fence it in. A script that calls `tmux` inside itself cannot be given `-L` by hand, so
   run it with a wrapper at the front of `PATH` that calls the real `tmux` by absolute path
   and inserts `-L`. Do not send keys into a pane someone else raised. If you raise a test
   agent on that server, keep its cwd outside the root (the scratchpad) — raised in the root,
   it stands in `ListAgents` as a session of this repository and a supervisor takes it for a worker.
   **Under cmux claude-teams** (`$TMUX` starts with `{stand_in}`) the `tmux` on `PATH` is cmux's shim,
   which drops `-L`, `-S` and `-f` and so reaches the person's cmux whatever socket you name — call a
   real tmux by absolute path instead (`{TMUX_OWN_REAL}`; `type -a tmux` lists the candidates, take one whose
   `readlink -f` has no `cmux` in it), and point a wrapper script at that same path. With no real tmux there,
   do not test tmux in that shell.
   **Give a review subagent these words too**

4-3. **If you would have to touch a file that work running alongside holds, do not fix it** —
   the files named by `Work running alongside` in the message, or files a sibling branch in
   `git worktree list` already changed
   (`git diff --name-only <base branch>...<sibling branch>`). When two of them change the
   same place, one waits for the other at the merge. If this epic cannot deliver what it
   promised without that, it is not a backlog item but a member — create it with
   `moai -C "<root>" add '<what>' -e <epic>`, leave it in the first column, and name it in 12
   as **a member left because the work beside it holds the file**, together with that other
   work. The supervisor sends it once that work is done. Do not defer it.
   **If the hook refuses that line** (rule 1), read the refusal's `Why this session holds them:`
   lines — they name the rows the hook reads as this session's, and why. That head comes in the
   screen's language, and a refusal that would run too long carries none. Do not take the
   `-e` or `--parent` it offers for another epic or another row, and do not work around it.
   Park it instead — a backlog item is free of rule 1, and `-e <epic>` lets 7-1 find it
   (`{PARKED_MEMBER}`), then name it in 12 in one line

    {REFUSED_MEMBER}
   The supervisor makes it a member from its own window, with the line of 7-1. In 7-1 it is
   one of the backlog items to reclaim like any other — if the hook lets `promote` through
   there, reclaim it yourself and say so in that line instead

5. **Do not review member by member.** When one member is finished, run the tests, commit and
   move to the next — the review looks at the whole epic once, in 7, after every member is
   finished. One review is expensive; do not call it as many times as there are members. The
   cost of member 2 piling onto a bug in member 1 is paid in that one review.
   {levels} is the rubric the model in the message was picked on, and the same rubric measures
   the members when you pick the grade in 7.
{rubric}
6. When the members' work is all done, pull <base branch> into the worktree, resolve the
   conflicts and run the tests. Fix things here, never in the root — the root is shared and
   stands on `<root branch>`; the hook refuses a write there only while everything you hold
   has its worktree standing ("Stay in the root"), and this line is what holds the rest.
   Inside a milestone that is the milestone branch, not `<root branch>` — the epics merged
   beside you are there
7. Before merging, review the whole epic with `/code-review <grade> --fix <root>/.worktrees/<epic>`
   — aimed at the worktree: you stand in the root, and a call with no target reviews the
   root's diff. The members were not reviewed separately, so this once is the only review.
   **It runs inside this session** — never start another agent program for it.
{epic_rule}
   If the window is not on that model, ask the person watching it to change it before you
   call — `/model <that model>` (a review agent inherits the window's model).
   **In a subagent** the review is a subagent of your own — still this session, not another
   agent program — because a review called from you runs on your model. Read the `review`
   model from `moai models --json`, create the review issue and stand the members in `review`
   as below, **pick the review issue up** —
   `moai -C "<root>" mv <review id> in_progress --from todo` — and only then raise it on the
   review brief ("The review brief" in `{BRANCHES_FILE}`), every slot filled, for the reason below.
   Save it as `{REVIEW_BRIEF_AT}`, as that section says, and pass the path, not the text.
   It leaves its fixes uncommitted and the reviewer's
   words on the review issue, and hands back what it fixed and what it left — take that in as
   below

       Agent(subagent_type: "general-purpose", model: <review model>, description: "review <epic>", prompt: "Read {REVIEW_BRIEF_AT} whole before you start, then follow it")
   Write the grade you picked and why in one line in the angle (`-b`). The diff runs from
   where the branch left <base branch> — `git -C "<root>/.worktrees/<epic>" merge-base <base branch> HEAD`;
   asked in the root, `HEAD` is the root's own tip and the range comes out empty. You pulled it
   in 6, so the conflict resolution is inside it too. Read the epic body and put the contents
   of its `{REVIEW_FOCUS}` section (either heading) first in the review issue angle,
   followed by any focus discovered during development — a section of several lines or one
   holding a single quote goes in through `-b -` from `<scratchpad>/<epic>/angle.md`, not inside `-b '…'`. Create the epic directory first; never share the angle file with another epic.
   If neither heading exists, write the angle as before. Create the review issue (rule 3)

       {review}
   Run this line as `moai -C "<root>"`, per 4-1, wherever the shell stands.
   **In the same breath, stand the finished members in `review`** — while the review runs
   nobody is working on them, and `in_progress` on the board says somebody is. One id per
   call, as in 2

       {TO_REVIEW}
   `--from in_progress` passes over the members left in the first column by 4-3 (and by 7-1
   when you came back from 8) — this review does not see them, so they do not stand in it.
   moai answers that such a member already stands in the first column and moves nothing, with
   a non-zero code: that is the pass-over, not a lost pick-up as in 2. moai answers in the
   screen's language (`MOAI_LANG`, or `lang` in the user config), so read what it says, not
   the words: if it refuses `review` itself and lists the columns there are without it — in
   English "{NO_REVIEW_COLUMN}" — this repository's columns have no `review` and the step
   does not exist here: leave the members where they stand and go on. If it answers that the
   member already stands `review`, you came back from 8 — leave it. What you take in goes in
   a separate fix: commit; what you hand on goes in a note with the issue id.
   **Then pick the review issue up, and only then call the review** — in a session as in a
   subagent: `moai -C "<root>" mv <review id> in_progress --from todo`. You stand in the root,
   so the hook reads a review issue nobody picked up under `.worktrees/<epic>` as that
   worktree's, and rule 3 refuses the review — asking for another review issue, which it
   reads the same way, while the first one stays open and keeps the epic from closing.
   A refusal from the hook, such as a missing angle, is not worked around: fix it the way the
   refusal's own command says.
   **If the review stays refused** — the review issue picked up, every refusal's command run,
   and rule 3 still ties the review to a row that is not this epic's — do not work around the hook
   and do not start another agent program: review by hand, as
   "When the review stays refused" in `{BRANCHES_FILE}` says.

{angle}

   **While the review is running, do not touch this worktree's branch or its working tree.**
   A review that fixes leaves its fixes in the working tree uncommitted, so `reset --hard`,
   `rebase` and `commit --amend` throw them away — even when it is before the merge and
   looks fixable. Nothing blocks it; this line is what holds. Fixing a commit subject waits
   until the review has returned.
   **Nor is the branch rebased or squashed when it merges** — it goes in with
   `git merge --no-ff` as it stands (8). `moai show` finds an issue's commits by the id in
   their subject, and a squash folds them away; the review's fixes stay as their own `fix:`
   commits; and rebasing a branch that already holds merges — the milestone branch — changes
   the merge hashes the `Report-checked:` notes point at. Rewording a subject on this branch
   before the review starts is fine — nobody else has it yet.
   **When it returns, stop what it left running with `TaskStop` before you touch the tree**
   — in a subagent, the review subagent too if it still runs — and read the working tree's
   status. A sweep subagent still alive writes its own version into this same worktree and covers a commit you already made without a word, and a
   `cargo test` after that measures that agent's files rather than yours.

7-1. Before merging, go back over the backlog parked mid-epic
   (`moai -C "<root>" show --type backlog -e <epic>` and what this window remembers) and what the
   review handed on — **can the epic deliver what it promised without them.** If not, it is
   not a backlog item but an unfinished member. What you sorted as "not for now" while parking has
   these mixed in — the one waiting on a person's decision, the one pushed out because a
   worker beside you held that file. This step sits after 7 so that it sees what 7's review
   handed on too. Unfold such a backlog item as a member of the epic already standing — write only
   `- issue` lines in the plan; the backlog closes by itself and its source stays. You type this
   from the worktree, so pin the root into the line (4-1). **If that backlog is already done, do
   not unfold it** — someone unfolded it, or you came back from 8 and are going round again.
   promote unfolds a closed backlog too, and the same member stands twice

    {RECALL}
   Do not do a reclaimed member here: merge with it left in the first column — work that has
   not been through 7's review does not get mixed into the merge, and a member still standing
   keeps the epic open. Do not `defer` that member. Deferring it closes the epic without its
   promise delivered. 7's review did not see that member, so write it in the `Next:` note in
   11 — the window that closes the epic with that member calls the epic-end review again

7-2. **If the epic ran inside a milestone, sort what you handed on once more, by the release
   bar.** A review makes its findings without regard to the release bar, so fixing all of them
   inside pushes the release out by as many findings as there are, and sending all of them
   outside ships with bugs in. This window is what sorts them — you already decided in 7 what
   to take in and what to hand on, so this is the extension of that. **Bug-level stays
   inside**: create it as a member of that epic (`-e <epic>`) or under an epic in the same
   milestone. **What this release can do without goes outside** — not "not doing it", but
   "not in this release"

    moai -C "<root>" edit <that row> -e none --milestone none
   **Pass `-e none` with it.** A milestone is inherited from the epic, so on an epic member
   `--milestone none` alone changes nothing and comes back with one line saying the place
   comes from the epic and cannot be cut — a row 7-1 reclaimed stands as that epic's member,
   so take it out of the epic here as well. That the row stops keeping the epic open is the
   point: it is a row decided out of this release.
   **Bug-level is measured with the words that already exist** — does a `#bug` tag fit, and
   can a `Regression-of:` line be written (did something already merged break). Those two are
   inside; the rest is outside. Do not make a new tag or field for it

7-3. **If the repository keeps a CHANGELOG, check that this epic's line stands in the section
   for the release being prepared**, and write it if it does not. Write it **here, in the
   worktree, before the merge**: after 8 the worktree is gone and the only checkout left is
   the root, which every session shares and where the only commits that belong are the
   tracker's and the merge itself. Committed here it rides the merge commit instead. Aim the
   line below at the worktree like every step there (`git -C "<root>/.worktrees/<epic>" commit …`,
   "Stay in the root") — and 7-4's two lines the same way.
   **One commit for the epic**, written once the members and the review's fixes are in —
   every line the epic needs goes into it. If a fix lands after it and changes what the epic
   ships, put the CHANGELOG line in that fix's own commit rather than raising a second
   `docs(changelog):`

    git commit -m "docs(changelog): <what this epic changed> (<epic>)" -- CHANGELOG.md
   This window is the only one that knows what the epic did, and it is the only one that
   knows what was taken out as well as what went in — a section filled in later from commit
   subjects shows what was added and misses what was removed, because a removal stands under
   a revert subject of its own. The release notes are that section as it stands, so a
   missing line reads to whoever receives them as a change that never shipped.
   **Nothing checks this** — a check here would be a gate, and an empty section must not
   stop a release

7-4. **If the repository keeps a wiki** (`moai wiki ls` lists pages), ask once whether this
   epic changed what a person does — {CHANGED_USE}.
   If it did, follow the `moai-wiki` skill, its `moai wiki` calls aimed at the worktree (`moai -C "<root>/.worktrees/<epic>" wiki ls` —
   bare, they read the root's pages), and commit what it wrote for the same reason as 7-3 — here, in the worktree, before the merge. `<wiki dir>` is `dir` in `moai wiki ls --json`

{wiki_commit}
   If it did not, write nothing. **Nothing checks this**
   Also ask whether a finding of this epic's review is one a single rule would have stopped — if so, follow Lessons in `moai-wiki`, in the same commit

8. Merge from the root, where you stand ("Stay in the root").
   Before merging outside a milestone, check that the root stands on <root branch> — if it
   does not, do not merge: tell the supervisor

       git symbolic-ref -q HEAD                  it has to be refs/heads/<root branch>
   **Inside a milestone you merge in the milestone's worktree, not in the root** — check that
   worktree's HEAD instead, with the line in "The milestone branch", and run the merge and its
   abort below with `-C .worktrees/milestone-<milestone id>` after `git`, from the root.
   Merge **in one call**. Overlap with the workers beside you was split when the
   supervisor sent the work, and where it still collides, undo as below and resolve in the
   worktree — do not go looking for the other session to tell it. Do not use `--no-commit`.
   Without `--no-ff` it ends as a fast-forward and no merge commit stands

       git merge --no-ff worktree-<epic> -m "merge: …"
       git -C .worktrees/milestone-<milestone id> merge --no-ff worktree-<epic> -m "merge: …"     inside a milestone
   If the merge is refused over the root's uncommitted `.moai` — yours since 2 or another
   session's — take them in first with a commit with a path, as in 11, its subject
   `chore(tracker): take the root's rows in before <epic> merges`. If it stops on a conflict,
   do not resolve it where it stopped — undo with `git merge --abort`, aim at the worktree again
   and run again from 6
9. Once the merge has really landed, remove the worktree and the branch from the root with
   `git worktree remove .worktrees/<epic>` and `git branch -d worktree-<epic>`.
   **Inside a milestone delete the branch in the milestone's worktree** —
   `git -C .worktrees/milestone-<milestone id> branch -d worktree-<epic>`. `-d` asks whether
   the branch is merged into the HEAD it runs in, and `<root branch>` in the root does not
   hold this merge until the release, so from the root it refuses. Do not reach for `-D`.
   Leave the milestone's worktree standing

9-1. Before closing, leave one line per member **on what did this work** in this window —
   leaving out the members left in the first column by 7-1 and 4-3, which nobody did. Not the
   suggestion in the message but the model that **actually ran** in this window. The line below
   was filled in by the supervisor as a suggestion, so if you raised it, or the window was on
   a different model from the start, correct the model and the difficulty to the real ones and
   write why in the reason — the next person reads "what was put on work of this size" there.
   It is a note, not a field. The supervisor does not fill `<vendor>` — the vendor is
   `anthropic`, and the model is its real name (`opus-5.5`), not the `/model` alias — the
   `<model>` the supervisor filled in is an alias (`opus`), so write the real name even if you
   did not change models. **No token count**: the line carries no `tokens=` — what a window
   shows is not what the work cost, and a false number is worse than none.
   Quote free text with single quotes — inside double quotes the shell expands backticks and
   `$(…)` as commands. If the text itself contains a single quote, stream it from stdin with `-b -`

    moai note <member> 'model: <vendor>/<model> (<difficulty> — <why>)'
   **A subagent of yours (`Subagents:`) that did a share of a member gets a line of its own** on
   that member, the same form, by the real name it handed back and with `subagent` in the
   reason — a member can carry several lines, one per model that worked on it.
   **In a subagent, skip this step** — the supervisor writes these lines from your report's
   `Model ran:` and `Subagent ran:` lines (12)

10. Close them after that. **Run `moai mv <member> done` only once that merge has really
    landed** — closed before it, a merge that stops on a conflict leaves them done on work
    that is not in. It closes a member from `review`, where 7 stood it, and from
    `in_progress` where there is no `review` column alike. Do not close the
    members left in the first column by 7-1 and 4-3 — those members keep the epic open. While
    the worktree still stands, the hook reads what this session did not pick up as a sibling
    worktree's and cannot refuse such a review closed without `-m`. Close the review issue
    leaving what came out of it

{close}
{over}

    Leave one line on the review issue too, naming the model the review ran on. In a session
    that is this window's model, by its real name — a review agent inherits the window's model —
    and `manual` joins the reason when the review ran by hand (7, or a review subagent's
    hand-back whose second line says `Manual review`)

        {REVIEW_WORK}
    **In a subagent** the review subagent already left the reviewer's words on the review
    issue, so write only your own call (`mv … done -m`) and that line —
    `<model it ran>` is the name after `anthropic/` on the first line of its hand-back, so the
    vendor stands once.

    **Then look for a member left without its line** — 9-1 is the step that gets skipped, and a
    member closed without it is counted as nobody's work. Every id this prints, other than the
    members left in the first column and the ones finished before this epic came to you, is a
    member 9-1 missed: write its line now. A row this window never worked on stays without a
    line — your model on it is a false line. In a subagent skip this — the members' lines are
    the supervisor's, from your report's `Model ran:`

        {UNWRITTEN}
    Leave the tests passing in the root
11. Leave the line to take over from — `moai note <epic> 'Next: …'`. If anything is left (a
    background review, say), finish it before the note — the supervisor reads the note as this
    work being over; what you cannot finish, name in the report (12).
    Then take the tracker into the root with a commit with a path — **one** for the epic. It
    carries the pick-up of 2, the lines of 9-1, the closes of 10 and this note together, not one
    commit per step. A report left as a note in 12 — and, in a subagent, the `model:` lines the
    supervisor writes from it — come after it; the supervisor's own tracker commit carries those.
    When a step says "a commit with a path, as in 11", this is its shape. The root is shared by
    every session — a commit made while someone has a merge open (MERGE_HEAD) seals that merge
    with its own subject. So give the tracker commit a path. With a merge open git refuses it,
    so wait for that merge to finish and run it again

        git commit -m "chore(tracker): close <epic> with its merge" -- .moai/
12. Report to the supervisor, **last of all**, with `SendMessage(to: <supervisor>, message: …)`
    — `report: <epic>` at its head. It carries the merge hash,
    the unfolded epic's id, a line or two of summary, what you handed on and any new backlog,
    the members reclaimed in 7-1 and left in the first column,
    the members left in 4-3 because the work beside you held the file, with that other work
    named, the `member refused:` lines of 4-3,
    the wiki pages 7-4 changed — or that it changed none — and anything still running that 11
    could not finish. **A subagent worker adds a `Lessons:` piece** — the slug of each new
    lesson page and each `Lesson:` note that met an old one, or `Lessons: none` — so
    what the epic learned stands in the report as well as on the branch.
    **If that send fails** — the supervisor restarted, so its old name is gone — the report
    must not be lost: leave the same text, `report: <epic>` at its head, on the epic with
    `moai note <epic> -b -` — it stands in the root's file, where the next supervisor reads it,
    so it needs no commit of its own. Tell
    the person watching that the report is on the epic; the next supervisor reads it there.
    Then **say when the window can be cleared**, in one line to the person watching. The
    context lives in the tracker, not in the conversation: issue bodies, notes, review texts,
    commit messages. If you can see your own context usage, put that number in the line too.
    **Say the opposite in the same line** — not to clear while a review is running in the
    background, while a merge conflict is being resolved, while waiting on a person's answer,
    or after the supervisor's next message has arrived in this window. Clearing (`/clear`) then
    loses what is not yet moved into the tracker, or the message that arrived.
    Then end the turn. The supervisor's next message is the next work.
    **In a subagent** the report goes two ways, the note first: leave the text on the epic
    with `moai note <epic> -b -`, `report: <epic>` at its head — a supervisor that restarted
    has lost the notification and reads the note from the root's file; it needs no commit of
    its own. Then hand back the same text with `SubagentHandback`, and your turn ends.
    Its second line is `Model ran: anthropic/<your real model name>` — the name in your own
    system prompt (`opus-5.5`), not the alias in `Model:`; the supervisor writes 9-1's line
    from it. Below it goes one `Subagent ran: anthropic/<its real name> on <member>` line for each
    subagent of your own (`Subagents:`) that did a share of a member — 9-1's line of its own.
    Nothing about clearing a window is yours
"#
    )
}

/// 일꾼 걸음의 **드문 갈래** — 감독 스킬의 `references/worker-branches.md`(moai-w25x.mgu, 2026-10-26 사용자 결정).
/// 일꾼은 매번 `worker.md` 전부를 읽었다(사용후기 2026-10-12: 규칙 글이 1,568줄). 늘 타는 길(1→12)은 [`worker`] 에 두고,
/// 갈래 — 사람이 비운 판, 모노레포의 하위 디렉터리, 멈춘 일 잇기, 거절이 안 풀리는 리뷰 — 는 여기로 옮겼다.
/// 서브에이전트의 리뷰 브리프는 기본 길이라 `worker.md` 로 돌아갔다(moai-mm6m). 본 글의 줄이 어느 절을 읽을지 이름으로 댄다. 걸음 번호는 본 글의 것이다 — 여기는 번호를 안 매긴다.
pub fn worker_branches() -> String {
    format!(
        r#"# Worker steps — the rare branches

This file stands beside `{STEPS_FILE}`, the steps every assignment takes; a line there names
the section here that your assignment needs. Read only that section.

## When the person is away

When the message says `Person: away`, decide by recommendation. A design question the notes
do not settle is not asked (step 4) — settle it the way you would have recommended, and write it
on the issue where the next person reads it

    moai note <id> 'Decided alone: <what you chose> — <why>, and what the other way was'

Nothing else waits on the person either. A model the window is not on is not asked for —
work on the window's model and say so in the reason of 9-1. A row that is someone else's or
nobody's (rule 5) is taken over only on a yes the message carries; without one, leave that row
and name it in the report.

**Stop at what cannot be undone** — deleting what is not yours, rewriting history someone
else has, a release, anything outside this repository — and report that instead of doing
it. When the person is back in the window, what they say overrides what you decided alone.

## A subdirectory project

When the message carries `Subdir:`, the root is not the top of the repository (a
subdirectory project in a monorepo). In step 3 the
worktree stands for the whole repository, so aim at the same subdirectory in it and work
there — standing at the worktree top, `moai` walks up and finds the root's
`.moai` to write, and the hook does not count edits under `.worktrees/`. `<subdir>` is that
relative path, filled in by the supervisor; with no `Subdir:` line the root **is** the top and this
section does not exist

    {SUBDIR}

## When the review stays refused

Step 7 sends you here: the review issue stands with its angle, you picked it up
(`moai -C "<root>" mv <review id> in_progress --from todo`), you ran what each refusal handed
you, and rule 3 still ties the review to a row that is not this epic's (its
`Why this session holds them:` lines, when it carries them, say which and why).
Do not work around the hook and do not start another agent program.
**Review by hand, in this session**: read the diff from the
merge-base yourself at the grade you picked, against the angle and the five places of step 7, fix
what you find in the working tree, and write your words to a file whose first line is

    {MANUAL_REVIEW}
That file is the review text 10 leaves on the review issue — without the line, the next
person reads your own sweep as what the review command found. The rest goes on as written: the
fixes in a `fix:` commit of their own, the close in 10, and the model line of 10 naming this
window's model with `manual` in its reason

## Carrying on stalled work

A session died holding a member of `<epic>`, the epic the message's first line names; that
member still stands picked up. Read how far it got (`moai show <epic>`, its history and
notes), then

- If the worktree is there, aim at it ("Stay in the root" in `{STEPS_FILE}`) — read how far it got with
  `git -C "<root>/.worktrees/<epic>" log <base branch>..HEAD` and `git -C "<root>/.worktrees/<epic>" status`
  (asked in the root, both read the root and show nothing of it), and carry on
- If it is not, raise it again from the root. If the branch survives, on that branch
  (`git worktree add .worktrees/<epic> worktree-<epic>`); if it does not,
  `git worktree add -b worktree-<epic> .worktrees/<epic> <base branch>` — inside a milestone,
  raise the milestone branch first if it is missing ("The milestone branch" in `{STEPS_FILE}`)
- **If the root is not the top of the repository** (a subdirectory project in a
  monorepo), aim at the same subdirectory inside the worktree and work there — standing
  at the top, `moai` finds and writes the root's `.moai`, and the hook does not count edits
  under `.worktrees/`. `<subdir>` is that relative path, filled in
  by the supervisor; with no `Subdir:` in the message, the root is the top and this step
  does not exist

      {SUBDIR}
- The member's column is already picked up — do not move it to another column, but **record
  it as this session's** with a move to the column it stands in, on a line of its own:
  `moai mv <member> <its column> --from <its column>` — nothing moves; the pick-up is
  written down for this session (`moai mv` records it itself). Standing in the root, the hook reads a member this session never picked up
  under `.worktrees/<epic>` as that worktree's, so without it you hold nothing: rule 1 stops
  fencing what you create, rule 3 refuses the review, and the turn's end does not hold the
  member for you. **If its assignee
  is not you** (`moai show <member>`), ask the person watching before you carry it on; on
  a yes, `moai mv <member> <its column> --from <its column> --take -m '<who said yes>'` — the
  column stays, the assignee becomes you, a note keeps whose it was, and the pick-up is
  written down the same way
- The note in 9-1 records this window's share only. Append `reclaimed work, the previous
  session's share is unknown` to the end of the reason — the previous session's model is
  written nowhere, and without it the whole member reads as this window's work
- Then go on with the steps from 4-1 to the end
"#
    )
}

/// Codex 일꾼의 차이만 — Claude 걸음은 그대로 읽고, 보고와 리뷰의 길만 바꾼다(moai-uzhx.65h).
pub fn worker_codex() -> String {
    let review = make_review("--parent <epic>");
    format!(
        r#"# Codex worker steps

Read `worker.md` first — it stands beside this file, whose absolute path the assignment's
first line names. Follow its assignment and step numbers; this file changes only the rows below.
You are Codex, a session in a tab or pane. The person watching this window comes first.
The supervisor skill remains Claude Code only; reading this file does not install it here.

| Instead of (worker.md) | Do this here |
|---|---|
| Never `EnterWorktree` ("Stay in the root") | The same: aim at the worktree's absolute path on every command call (`workdir` or `cd`). |
| `ExitWorktree(keep)` | Run every root command at the assignment's `Root:` absolute path. |
| `AskUserQuestion` | Ask this window's person with the available question tool; otherwise ask in conversation and wait. |
| `/code-review` (7) | Send the review readiness note below and wait for the supervisor's review. |
| `TaskStop` | No equivalent step here; the supervisor manages its review subagent. |
| `SendMessage(to: <supervisor>, …)` | Write an epic note in the root's tracker, as below. |
| `/clear` | The person or supervisor sends `/clear`. |

`/model` exists in Codex too. The person changes the model; use the assignment's `Model:`
as the suggestion, and record the model that actually ran. Do not change it yourself.
`Model:` names the Codex model (`[models] codex`); worker.md's Claude models and their ladder
do not apply here — when the work reads harder than its difficulty, say so in 9-1's reason.
`Subagents:` names Claude models raised with Claude Code's `Agent`; it does not apply here —
do the work yourself.
A question tool can depend on the mode: use `request_user_input_async` when available,
or `request_user_input` in Plan mode; without either, ask in conversation and wait.
One call's `cd` may not persist into the next: always supply the absolute command directory.

## Step 1: name the epic you unfolded

A backlog has no epic for the supervisor to watch until you unfold it. Right after the
promote in 1, before 2, name the epic on the backlog `<id>` you were handed:

    moai -C "<root>" note <id> 'Unfolded: <epic>'

Until it is written, a note the steps below put on the epic goes on that backlog instead.

## Steps 2–6

Keep worker.md's pick-up, worktree, design questions, root tracker, test server and file
ownership rules (2, 3, 4, 4-1, 4-2, 4-3, 5, 6). Never set `MOAI_HERE`.
The root branch check and path-only tracker commits apply here too. Return to `Root:`
before `git symbolic-ref -q HEAD`, `git status -- .moai/` and each root tracker commit (8, 11).
The assignment's base branch is where the worktree splits and eventually merges.
Hooks may be words only here: keep the five yourself. The person trusts moai in `/hooks`;
check that screen rather than assuming a wrapper or another installation enabled them.

## Step 7: hand the review to the supervisor

When the members are finished, pull the base branch as in 6, test and commit in the worktree.
Create the review issue using the shared command, called with `moai -C "<root>"` (4-1):

    {review}

Read `review_grade` and `review_raise` from `moai models --json` and apply the shared rule in `worker.md` step 7. Fill the angle with the resulting grade, why, and "review by the supervisor's review subagent", then
the epic body's `{REVIEW_FOCUS}` section (either heading) and the focus development
added, as `worker.md` step 7 says.
Do not run the review yourself. Move each finished member to review, one id per call:

    {TO_REVIEW}

Keep `worker.md`'s handling of missing review columns and members left in todo.
Record the worktree absolute path, branch, `git merge-base <base branch> HEAD` hash and
review issue id in a note whose first line is `Review-ready: <epic>`:

```sh
moai -C "<root>" note <epic> -b - <<'CODEX_REVIEW'
Review-ready: <epic>
- Worktree: <absolute path>; branch: <branch>; merge-base: <hash>
- Review issue: <review id>; grade: <grade>; tested: <checks and results>
CODEX_REVIEW
```

The note stands in the root's file, where the supervisor reads it — it needs no commit.
Stop until the supervisor pastes "merge and close — review <id> done"; its reviewer used
"The review brief" in `references/worker.md` and its review model in this worktree. Then finish 7 as `worker.md` says — the
review's fixes stand uncommitted in the worktree: take them in as a separate `fix:` commit
and note what you hand on with the issue id — and go on with 7-1 to 11, and 12 below.

## Step 9-1: name the model that did the work

Use the actual OpenAI model name from the assignment's `Model:`; correct it if different.
The person's decision here is to omit token counts. Leave one line per finished member:

    moai note <member> 'model: openai/<model> (<difficulty> — <why>)'

Do not write the review issue's model line: the supervisor's reviewer writes its own.

## Step 12: report by epic note

Put worker.md's final report details in `moai note <epic> -b -`, called with
`moai -C "<root>"` from the worktree. Its first line is `report: <epic>`.
It stands in the root's file, where the supervisor reads it — it needs no commit.
For a decision needed during work, use the same note, starting with
`Decision needed:` or `진행 중 결정이 필요합니다`, and ask this window's person too.
The supervisor watches these notes; a note does not grant permission for a decision.
When the report is complete, tell the person here they may clear this window with `/clear`.
Do not clear it yourself; unexpected menus and permission prompts belong to the person.
"#
    )
}

/// 줄마다 앞에 붙인다. 빈 줄은 빈 채로 둔다 — 꼬리 공백은 diff 를 더럽힌다.
fn indent(text: &str, by: &str) -> String {
    text.lines().map(|l| if l.is_empty() { String::new() } else { format!("{by}{l}") }).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    // **이 다섯은 곁 파일로 덜기 전의 온 글이다**(moai-w0zr) — 옛 시험은 글이 어느 파일에 서든 그 글이 있는지를 본다.
    // 심는 글 그대로를 재야 하는 시험(빈 줄, 가리키는 줄, 크기)은 `super::worker()` 처럼 밖의 이름을 부른다.
    fn worker() -> String {
        super::worker_full()
    }
    fn supervise() -> String {
        super::supervise_full()
    }
    fn tmux() -> String {
        super::tmux_full()
    }
    fn cmux() -> String {
        super::cmux_full()
    }
    fn saycode() -> String {
        super::saycode_full()
    }
    fn herdr() -> String {
        super::herdr_full()
    }

    use super::*;

    /// 셸 글을 재는 도구(`bash`·`python3`)의 자리 — 돌려 봐서 서는 것만 낸다. 없으면 한 줄 말하고 `None` 이다
    /// (moai-lag7.sk7).
    ///
    /// 이 글들은 에이전트가 bash 에서 칠 것이라 문법은 어느 기계의 bash·python3 로 재도 같다 — 그래서 막지 않고
    /// 찾는다. 다만 **있다는 것만으로는 못 믿는다**: Windows 의 `Command::new("bash")` 는 PATH 보다 System32 를
    /// 먼저 찾아 WSL 껍데기를 잡고(WSL 이 없으면 `execvpe(/bin/bash) failed`), `python3` 는 스토어 별칭이 받아
    /// "Python was not found" 로 끝난다. bash 는 git 이 선 자리(`git --exec-path` 의 세 층 위 `bin/bash.exe`,
    /// Git for Windows)를 먼저 본다.
    fn tool(name: &str) -> Option<std::path::PathBuf> {
        let mut seen = Vec::new();
        if cfg!(windows)
            && name == "bash"
            && let Ok(out) = crate::git::command().arg("--exec-path").output()
        {
            let exec = std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
            seen.extend(exec.ancestors().nth(3).map(|git| git.join("bin").join("bash.exe")));
        }
        seen.push(std::path::PathBuf::from(name));
        let probe = if name.starts_with("python") { "pass" } else { "exit 0" };
        // bash 의 탐침도 시작 파일을 안 읽는다([`crate::test_shell`]) — 읽으면 판마다 bashrc 가 돌고, 진 bashrc 하나가
        // `needed("bash")` 를 붉힌다. python3 에는 `BASH_ENV` 를 걷는 것뿐이라 뜻이 안 바뀐다.
        let found = seen
            .into_iter()
            .find(|at| crate::test_shell::shell(at).args(["-c", probe]).output().is_ok_and(|o| o.status.success()));
        if found.is_none() {
            eprintln!("{name} 가 이 기계에서 안 돈다 — 셸 글의 문법은 못 재고 글만 잰다");
        }
        found
    }

    /// [`tool`] 이되 **유닉스에서는 없으면 붉다** — 거기서는 늘 있던 도구라 빠지면 시험이 아무것도 안 재며 푸르게 선다.
    /// Windows 만 건너뛴다: python3 가 안 깔린(스토어 별칭만 선) 기계가 흔하고, Git Bash 없이 cargo 만 든 기계도 있다.
    fn needed(name: &str) -> Option<std::path::PathBuf> {
        let found = tool(name);
        assert!(found.is_some() || cfg!(windows), "{name} 를 실행하지 못했다 — 이 시험에는 {name} 가 있어야 한다");
        found
    }

    /// 가짜 도구의 자리를 앞에 두되, UTF-8 이 아닌 PATH 도 그대로 잇는다.
    #[cfg(unix)]
    fn path_with(dir: &std::path::Path) -> std::ffi::OsString {
        std::env::join_paths(
            std::iter::once(dir.to_path_buf())
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())),
        )
        .expect("PATH 에 넣을 수 없는 자리")
    }

    /// 일꾼 글의 번호 걸음 — "The steps" 절 하나. 그 앞(맡은 일·사람이 비울 때·걸음 앞)과 뒤(이어받기)는 번호가
    /// 없는 절이라, 번호 목록의 규칙을 잴 때는 이 토막만 본다.
    fn numbered_steps(worker: &str) -> &str {
        let head = "## The steps\n\n";
        let from = worker.find(head).expect("일꾼 글에 걸음 절이 없다") + head.len();
        let to = worker[from..].find("\n## ").map_or(worker.len(), |at| from + at);
        &worker[from..to]
    }

    /// 일꾼 걸음의 `n` 번째가 여는 자리 — 줄 머리의 `<n>. `. 첫 걸음은 글의 맨 앞이라 앞에 줄바꿈이 없다.
    /// 들여쓴 `1. `(다섯 자리의 번호)는 걸음이 아니다.
    fn step_at(brief: &str, n: &str) -> usize {
        let open = format!("{n}. ");
        if brief.starts_with(&open) {
            return 0;
        }
        brief.find(&format!("\n{open}")).map(|at| at + 1).unwrap_or_else(|| panic!("일꾼 걸음에 {n} 이 없다"))
    }

    /// 감독이 채우는 자리 목록 한 줄 — 셋이 이 줄에서 자리 이름을 센다. 손으로 세 벌 찾던 판은
    /// 줄의 모양이 바뀔 때 한 곳만 고쳐졌다.
    fn slot_list(supervise: &str) -> &str {
        supervise.lines().find(|l| l.starts_with("Fill in `<id>`")).expect("감독이 채울 자리 목록이 없다")
    }

    /// **공통 조각은 두 표면에 똑같이 든다.** 한쪽만 고치면 여기서 붉어진다 —
    /// 조각을 거치지 않고 표면에 글을 직접 적는 순간 두 벌이 다시 생긴다.
    #[test]
    fn compact_guidance_preserves_the_reference_and_avoids_duplicate_lines() {
        let (agents, skill, reference) = (agents(), skill(), reference());
        assert!(agents.len() <= 8192, "AGENTS block is {} bytes", agents.len());
        for text in [&agents, &skill] {
            assert!(text.contains("references/commands.md"));
        }
        let common =
            agents.lines().filter(|line| line.len() >= 40 && skill.lines().any(|other| other == *line)).count();
        assert_eq!(common, 0, "long duplicated lines: {common}");
        for piece in [
            CHEATSHEET,
            FORKS,
            WRITING,
            DETAIL,
            MARKDOWN,
            CTL,
            GROUPS,
            DEFERRING,
            PROJECTS,
            LANGUAGE,
            UPDATES,
            MERGE_DRIVER,
            ARCHIVE_STORAGE,
            COMMITS,
            WORK,
            WIKI,
            CLOSING,
        ] {
            assert!(reference.contains(piece), "missing reference content: {}", piece.lines().next().unwrap());
        }
    }

    #[test]
    fn markdown_guidance_names_syntax_and_terminal_limits() {
        let block = agents();
        for marker in ["footnotes", "math", "Mermaid", "snippets", "moai image add", "references/commands.md"] {
            assert!(block.contains(marker), "block misses {marker}");
        }
        // 노트는 snippet 을 어느 표면에서도 안 편다 — 블록이 노트까지 뭉뚱그려 "snippets" 를 대면 거짓이다.
        assert!(block.contains("notes\nall but snippets"), "the block must keep snippets out of notes");
        let parsed = crate::markdown::parse(&reference());
        assert!(
            parsed.iter().any(|block| matches!(block,
                crate::markdown::Block::Heading { spans, .. }
                    if spans.iter().any(|span| span.text == "The five things the hook actually watches")
            )),
            "the heading after markdown guidance must remain a heading"
        );
        for surface in [reference(), wiki()] {
            for marker in [
                "[^1]",
                "$$",
                "```mermaid",
                "<<< ",
                "moai image add <file> --to <id>",
                "--wiki <slug>",
                "terminals show code",
                "inline `^[aside]`",
                "print notes",
            ] {
                assert!(surface.contains(marker), "guidance misses {marker}");
            }
        }
    }

    #[test]
    fn conditional_worker_guides_preserve_steps_and_extracted_text() {
        let full = super::worker_full();
        let short = super::worker();
        assert!(short.len() * 10 < 50_934 * 7, "default subagent worker reads {} bytes", short.len());
        for (start, end, reference) in [
            ("## The milestone branch", "## The steps", super::worker_setup()),
            ("1. Unfold it in the root", "2. Pick the members", super::worker_setup()),
            ("4-2. **If you test tmux", "4-3. **If you would have to touch", super::worker_tmux_tests()),
        ] {
            assert!(reference.contains(super::guide_slice(&full, start, end)));
        }
        // 7 과 7-1~7-4 는 조각이 아니라 줄여 쓴 글이다(moai-mm6m) — 온 글을 재는 옛 시험은 이 글을 못 본다. 심는 글에서 잰다.
        let seven = &short[step_at(&short, "7")..step_at(&short, "7-1")];
        for piece in [
            "still this session, not another",
            "Only with `review_raise = \"write-path\"`",
            "measured as one epic",
            "`never` keeps the configured grade",
            "non-zero code",
            "not a lost pick-up",
            "do not work around the hook",
            "\"When the review stays refused\" in `worker-branches.md`",
            "section (either heading) first in the angle",
        ] {
            assert!(seven.contains(piece), "심는 7 에 {piece} 가 없다");
        }
        let tracker = &short[step_at(&short, "4-1")..step_at(&short, "4-2")];
        assert!(
            tracker.contains("do not guess it from inside the worktree"),
            "4-1 이 `<root>` 를 워크트리에서 짐작하게 둔다"
        );
        // 리뷰 브리프가 이름으로 대는 두 자리 — 7 에 그 이름이 없으면 리뷰 서브에이전트가 없는 절을 찾는다.
        for (named, label) in [
            ("\"If the review stays refused\" in", "**If the review stays refused**"),
            ("\"Five places the review keeps finding\" in", "**Five places the review keeps finding.**"),
        ] {
            assert!(review_brief().contains(named) && seven.contains(label), "브리프가 대는 {label} 가 7 에 없다");
        }
        let pick = seven.find("**pick the review issue up**").expect("심는 7 이 리뷰 이슈를 집지 않는다");
        assert!(pick < seven.find("Agent(").unwrap(), "심는 7 이 리뷰 이슈를 집기 전에 리뷰를 세운다");
        let four = &short[step_at(&short, "7-4")..step_at(&short, "8")];
        assert!(
            four.contains("both git lines below at `git -C \"<root>/.worktrees/<epic>\"`"),
            "7-4 의 커밋이 루트에 선다"
        );
        // 기본 길(`from step 2`)의 서브에이전트가 걸음 1 을 읽으러 `worker-setup.md` 로 가지 않는다.
        let two = &short[step_at(&short, "2")..step_at(&short, "3")];
        assert!(!two.contains("as 1 does"), "2 가 갈래 파일의 걸음 1 로 잰다");
        for name in ["worker-setup.md", "worker-tmux-tests.md"] {
            assert!(short.contains(name));
        }
        for step in [
            "1.", "2.", "3.", "4.", "4-1.", "4-2.", "4-3.", "5.", "6.", "7.", "7-1.", "7-2.", "7-3.", "7-4.", "8.",
            "9.", "9-1.", "10.", "11.", "12.",
        ] {
            assert!(short.lines().any(|line| line.starts_with(step)), "missing step {step}");
        }
        assert!(super::worker_codex().contains("worker.md"));
        assert!(short.contains("## In a subagent"));
        assert!(short.contains("review_grade") && short.contains("review_raise"));
        assert!(short.contains("backlog promote <backlog id> -e <epic> --from -"));
        assert!(short.contains("git add -- <wiki dir>"));
    }

    #[test]
    fn conditional_supervisor_guides_preserve_every_extracted_section() {
        let full = super::supervise_full();
        let short = super::supervise();
        // moai-mm6m 의 목표는 70% 였다. 42,017 바이트는 회차마다 서는 두 토막(아래)이 세션 파일에 빠진 값이라, 되돌리면
        // 45,202(75%)다. 약속을 덜어 70% 를 맞추지 않는다 — 이 금은 더 불지 않게 잡을 뿐이고, 70% 를 다시 걸지는 사람이 정한다.
        assert!(short.len() * 100 < 60_052 * 76, "subagent supervisor reads {} bytes", short.len());
        for marker in ["**0. Reclaim first", "**2-2. Unfold", "**3. Send.**"] {
            assert!(short.contains(marker));
        }
        // 감독 회차마다 서는 것 — `<root>`·`<subdir>` 를 내고 따옴표로 못 싣는 뿌리에서 멈추는 줄, 다시 섰을 때 `Sent:`·`report:`
        // 를 훑는 줄 — 은 서브에이전트 회차도 밟는다. 세션 파일로만 가면 그 회차는 그것을 못 읽는다(moai-mm6m.u08).
        let sessions = super::supervise_sessions();
        for (start, end, reference) in [
            ("## Workers in sessions", "## Before the round", &sessions),
            ("**A session.**", "Either way, the root checkout", &sessions),
            ("Either way, the root checkout", "**2-1. Pick the role", &short),
            ("**A session's report comes back", "**A report reaches only the name", &sessions),
            ("**A report reaches only the name", "For a session worker, if the supervisor", &short),
            ("For a session worker, if the supervisor", "**5. Check the report", &sessions),
            ("**2-2. Unfold", "**3. Send.**", &short),
        ] {
            assert!(reference.contains(super::guide_slice(&full, start, end)), "{start} 가 제 자리에 없다");
        }
        for piece in ["Either way, the root checkout", "**A report reaches only the name"] {
            assert!(!sessions.contains(piece), "회차마다 서는 {piece} 가 세션 파일에도 실렸다");
        }
        assert!(!short.contains("For a session worker, if the supervisor"), "세션 일꾼의 글이 감독 본문에 남았다");
        assert!(
            short.contains("when `<milestone>` in 3 says `none`"),
            "아직 안 도는 마일스톤의 일이 `Milestone: none` 이라 뿌리 가지에서 뜬다"
        );
        // 3 의 채울 자리 목록은 줄여 쓴 글이다(moai-mm6m) — 온 글의 `slot_list` 는 심는 줄을 못 본다. 메시지의 자리마다
        // 심는 목록에 서야 감독이 채운다.
        let list = short.lines().find(|l| l.starts_with("Fill every message slot:")).expect("심는 자리 목록이 없다");
        for slot in message().split('<').skip(1).filter_map(|s| s.split_once('>')).map(|(s, _)| format!("`<{s}>`")) {
            assert!(list.contains(&slot), "심는 감독이 메시지의 {slot} 를 안 채운다");
        }
        assert!(list.contains("leave the `Subdir:` line out"), "하위 디렉터리가 아닌 일에 `Subdir:` 줄이 실린다");
        assert!(!short.contains("Never remove that long-lived worktree"), "마일스톤 워크트리가 릴리스 뒤에도 남는다");
        assert!(short.contains("supervise-sessions.md"));
        for text in [super::tmux(), super::cmux(), super::saycode()] {
            assert!(text.contains("session-map.md"));
            assert!(!text.contains(SESSIONS));
        }
        for text in [super::tmux(), super::cmux(), super::herdr()] {
            assert!(text.contains("codex-workers.md"));
        }
        assert!(super::session_map_reference().contains(SESSIONS));
        assert!(super::codex_worker_reference().contains(CODEX_WORKER_RULES));
    }

    #[test]
    fn both_surfaces_carry_the_same_pieces() {
        let (agents, skill, reference) = (agents(), skill(), reference());
        for piece in [CHEATSHEET, FORKS, WRITING, DETAIL, MARKDOWN, CLOSING] {
            assert!(reference.contains(piece), "reference missing {}", piece.lines().next().unwrap());
        }
        // 블록이 없는 저장소(`--guide hook`·`none`)의 세션은 스킬만 읽는다 — 승인 게이트가 없다는 약속과 블록을 받는 길이
        // 그 한 화면에 서야 한다(moai-w0zr 리뷰).
        assert!(agents.contains(NO_GATE) && skill.contains(NO_GATE), "승인 게이트가 없다는 약속이 한 표면에서 빠졌다");
        assert!(skill.contains("`moai init --print`"), "블록이 없을 때 그 글을 받는 길을 스킬이 안 댄다");
        assert!(agents.contains("references/commands.md") && skill.contains("references/commands.md"));
        // 블록은 저장소 뿌리에서 읽힌다 — 참고 문서가 심기는 자리를 뿌리부터 대고, 안 심겼을 때의 길도 댄다.
        for at in [format!("`{}/skills/moai/`", crate::skill::DIR), format!("`{}/moai/`", crate::skill::AGENTS_DIR)] {
            assert!(agents.contains(&at), "블록이 참고 문서의 자리 {at} 를 안 댄다");
        }
        assert!(agents.contains("`moai skill install` plants it"), "블록이 참고 문서를 심는 명령을 안 댄다");
        assert!(CLOSING.contains(&handoff("<id>")));
        assert!(reference.contains(&rules()) && reference.contains(&verbs_section()));
        let backlog = backlog();
        for piece in [GROUPS, backlog.as_str(), DEFERRING, PEOPLE, PROJECTS, LANGUAGE, UPDATES, COMMITS, WIKI, CTL] {
            assert!(reference.contains(piece), "reference missing {}", piece.lines().next().unwrap());
        }
    }

    #[test]
    fn the_supervisor_reads_the_writing_detail_each_round() {
        let s = supervise();
        assert!(s.contains("moai writing --json"));
        assert!(s.contains("`<writing>`"));
        assert!(message().contains(WRITING_SLOT));
        assert!(plan_brief().contains(DETAILED_BODY));
        assert!(worker().contains("`Writing:`"));
        // **기계가 읽는 줄은 다 댄다** — `Lesson:` 은 `model::parse_lesson` 이 슬러그를 첫 낱말로 읽고, `Model ran:`·
        // `Subagent ran:`·`Unfolded:` 는 감독과 Codex 지켜보기가 줄 머리로 읽는다. 빠진 줄은 `detailed` 에서 글이 끼어 깨진다.
        for key in [
            "model:",
            "Lesson:",
            "Report-checked:",
            "Review-ready:",
            "Regression-of:",
            "Summary:",
            "Sent:",
            "Next:",
            "report:",
            "Model ran:",
            "Subagent ran:",
            "Unfolded:",
            "Decided alone:",
            "Plan stopped:",
        ] {
            assert!(DETAIL.contains(&format!("`{key}`")), "{key}");
        }
        assert!(DETAIL.contains("moai writing --json"));
        for value in crate::user_config::DETAILS {
            assert!(DETAIL.contains(value));
            // **심는 글에 값을 굽지 않는다**(moai-d1zn.vg2) — 감독이 회차마다 읽어 채우는 자리라, 채운 줄이 커밋된 글에
            // 서면 사람의 설정이 아니라 그 글이 일꾼의 자세함을 정한다.
            let filled = format!("Writing: {value}");
            for (name, text) in [
                ("supervise", supervise()),
                ("message", message()),
                ("plan_brief", plan_brief()),
                ("worker", worker()),
                ("worker_codex", worker_codex()),
                ("agents", agents()),
                ("skill", skill()),
                ("reference", reference()),
            ] {
                assert!(!text.contains(&filled), "{name} 에 `{filled}` 가 구워졌다");
            }
        }
    }

    /// **예시의 머리는 펼치기 브리프의 머리와 한 목록이다** — 손으로 따로 적으면 브리프가 시키는 머리와 예시가 보이는
    /// 머리가 갈린다(`order and the files it shares` 와 `Order and shared files` 가 그랬다).
    #[test]
    fn the_detailed_example_carries_every_heading() {
        let body = WRITING_EXAMPLE.split_once("<<'DETAILED'\n").unwrap().1.split_once("\nDETAILED").unwrap().0;
        let headings: Vec<String> = DETAILED_BODY
            .split(" · ")
            .map(|h| h.split_once(" (").map_or(h, |(head, _)| head))
            .map(|h| {
                let mut c = h.chars();
                c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
            })
            .collect();
        assert_eq!(headings.len(), 8, "{headings:?}");
        let mut seen = Vec::new();
        for line in body.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                seen.push(heading);
            } else {
                assert!(line.starts_with("- "), "{line}");
            }
        }
        assert_eq!(seen, headings);
    }

    /// **심는 글은 한국어 글 다듬기를 시키지 않는다**(사용자 결정 moai-vtfu, 2026-10-03). 그 절(moai-5wk4)과
    /// 용어 규칙(moai-iloh)을 걷었다 — 글은 기본으로 쓴다. 한 표면에만 남으면 그 표면을 읽은 세션이 깔리지도
    /// 않은 플러그인을 부르려 든다. 심는 다섯 글과 브리프를 다 훑는다.
    #[test]
    fn no_surface_asks_for_the_korean_writing_plugins() {
        for (surface, text) in [
            ("AGENTS 블록", agents()),
            ("SKILL.md", skill()),
            ("참고 문서", reference()),
            ("감독 스킬", supervise()),
            ("위키 스킬", wiki()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            for gone in ["Korean text", "korean-skills", "humanize-korean", "_workspace", "korean-terms"] {
                assert!(!text.contains(gone), "{surface} 에 걷은 한국어 글 절이 남았다 — {gone}");
            }
        }
    }

    /// **가르친 커밋 제목을 커밋 칸이 실제로 읽는다**(moai-wqm7). 예시 제목에서 id 를 못 뽑거나
    /// 트래커 커밋의 머리가 `git` 이 거르는 머리와 다르면, 시킨 대로 커밋해도 칸이 비거나 트래커
    /// 커밋이 상세에 선다.
    ///
    /// **가르친 트레일러 낱말도 함께 잰다**(moai-dig5). 이 글은 squash 로 합치는 저장소에
    /// `Refs: <id>` 를 달라고 시킨다 — 그 낱말을 `git::trailed` 가 안 읽으면 시킨 대로 단
    /// 저장소의 커밋 칸이 통째로 빈다. 낱말은 글에서 뽑아 견준다: 손으로 두 벌 적으면
    /// 한쪽만 고쳐도 여기가 안 붉어진다.
    #[test]
    fn the_commit_guide_teaches_what_the_commit_column_reads() {
        let example = COMMITS.split('`').nth(1).expect("예시 제목이 없다");
        assert!(example.contains("<id>"), "예시 제목에 이 저장소의 id 를 박았다 — {example:?}");
        // 자리에 어떤 저장소의 id 가 들어가도 그 id 하나만 읽힌다.
        let subject = example.replace("<id>", "web-a1b2");
        assert_eq!(crate::git::ids_in(&subject).collect::<Vec<_>>(), ["web-a1b2"], "예시 제목 {subject:?}");
        assert!(
            COMMITS.contains(&format!("`{}:`", crate::git::TRACKER)),
            "트래커 커밋의 머리가 git 이 거르는 것과 다르다"
        );

        let rule =
            COMMITS.lines().find(|l| l.contains("only lines that open with a trailer word")).expect("본문 규칙이 없다");
        let heads: Vec<&str> = rule.split('`').skip(1).step_by(2).collect();
        assert!(heads.len() >= 3, "가르친 트레일러 낱말이 셋이 안 된다 — {rule:?}");
        for head in heads {
            let line = format!("{head} web-a1b2");
            assert!(
                crate::git::trailed(&line).any(|w| w == "web-a1b2"),
                "가르친 트레일러를 커밋 칸이 안 읽는다 — {line:?}"
            );
            // squash 가 담는 모양(네 칸 들여쓴 줄)도 같게 읽는다.
            assert!(
                crate::git::trailed(&format!("    {line}")).any(|w| w == "web-a1b2"),
                "squash 가 들여쓴 트레일러를 못 읽는다 — {line:?}"
            );
        }
    }

    /// **이모지를 쓰지 말라는 글이 제 손으로 이모지를 쓰지 않는다**(moai-j8aq). 가르치는 글이
    /// 제 규칙을 어기면 읽는 쪽은 그것을 규칙이 아니라 취향으로 읽는다.
    ///
    /// 세는 자리는 넷이다 — 이모지 판(U+1F300 위), **이모지로 그리라는 표시(U+FE0F)**, 그리고
    /// 기호 판의 이모지 구역(U+2600–U+27BF·U+2B00–U+2BFF). 판 위만 세면 `⚠️`·`❗`·`✅` 가
    /// 그대로 지나간다 — 실제로 에이전트가 제일 잘 쓰는 것이 그 셋이다.
    ///
    /// `⎇`·`→` 같은 글리프는 구역 밖이라 저절로 살고, 구역 안의 `✓` 만 따로 뺀다 — 보드가 색
    /// 대신 쓰는 기호라 여기서 막으면 안 된다. 색이 혼자 뜻을 지지 않게 하는 쪽이 먼저다.
    #[test]
    fn the_style_piece_obeys_itself() {
        assert!(WRITING.contains("emoji"), "글 스타일에 이모지 이야기가 없다");
        // `❯` 도 뺀다 — Claude Code 의 입력 칸 머리라 tmux 스킬이 그 글자로 칸을 알아본다(moai-u99i). 한 칸 너비의 딩뱃이다.
        let emoji = |c: char| {
            !matches!(c, '✓' | '❯')
                && (c >= '\u{1F300}' || matches!(c, '\u{FE0F}' | '\u{2600}'..='\u{27BF}' | '\u{2B00}'..='\u{2BFF}'))
        };
        for (surface, text) in [
            ("AGENTS 블록", agents()),
            ("스킬", skill()),
            ("참고 문서", reference()),
            ("감독 스킬", supervise()),
            ("tmux 스킬", tmux()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            let found: String = text.chars().filter(|c| emoji(*c)).collect();
            assert!(found.is_empty(), "{surface} 이 이모지를 쓴다 — {found}");
        }
    }

    /// **심는 글은 사람 없이 도는 고리를 가르치지 않는다**(moai-jo1u). moai 바이너리는 세션을 띄우지도
    /// 헤드리스로 몰지도 않는다(2026-10-04 사용자 결정) — 그래서 그 고리를 보이던
    /// `examples/bash-agent`·`examples/python-agents` 를 걷었다. 글에 경로가 남으면 모든 저장소에
    /// 없는 파일을 가리키고, 사람 없이 돌리라는 말을 그대로 심는다.
    ///
    /// **바꾼 말이 서 있는지도 본다.** 걷은 낱말만 재면 문단이 통째로 빠져도 초록이다 —
    /// `ready --json` 의 꼴을 읽는 쪽이 사람이 띄운 세션이라는 것이 이 문단이 남긴 뜻이다.
    ///
    /// **tmux 안의 감독은 칸을 비우고, 붙이고, 사람이 그러라면 연다**(2026-10-10 사용자 결정, moai-u99i) — 그래서 "moai 는
    /// 세션을 띄우거나 몰지 않는다" 를 **바이너리**의 말로 좁히고 그 곁에 감독의 tmux 갈래를 적었다. 둘 중 하나만 서면
    /// 블록과 스킬이 다른 말을 한다.
    #[test]
    fn the_planted_text_teaches_no_headless_loop() {
        for (surface, text) in [
            ("AGENTS 블록", agents()),
            ("스킬", skill()),
            ("참고 문서", reference()),
            ("감독 스킬", supervise()),
            ("tmux 스킬", tmux()),
            ("Saycode 스킬", saycode()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            for gone in ["examples/bash-agent", "examples/python-agents", "runs without a person"] {
                assert!(!text.contains(gone), "{surface} 이 걷은 헤드리스 예제를 아직 가리킨다 — {gone}");
            }
        }
        {
            let (surface, text) = ("참고 문서", reference());
            assert!(
                text.contains("the moai binary never launches or drives a session itself"),
                "{surface} 이 바이너리가 세션을 띄우지 않는다는 말을 잃었다"
            );
            assert!(
                text.contains("Only the supervisor skill, inside\ntmux, cmux or herdr,")
                    && text.contains("once the person says yes"),
                "{surface} 이 tmux·cmux 안의 감독이 칸을 만진다는 말을 안 한다"
            );
            assert!(
                !text.contains("moai never launches or drives"),
                "{surface} 이 옛 말(감독도 안 만진다)을 들고 있다"
            );
        }
        let block = reference();
        let team = &block[block.find("## The supervisor and its workers").expect("감독 절이 없다")..];
        assert!(
            team.contains("the moai binary never\nlaunches or drives a session"),
            "감독 절이 바이너리의 말을 잃었다"
        );
        assert!(
            team.contains("`moai-tmux`") && team.contains("after the person says\nyes"),
            "감독 절에 tmux 갈래가 없다"
        );
        assert!(team.contains("`moai-cmux`"), "감독 절에 cmux 갈래가 없다");
        assert!(!team.contains("never launches a session;"), "감독 절이 옛 말을 들고 있다");
        // **리뷰는 일꾼의 세션 안에서 돈다**(moai-5kk1) — 새 에이전트를 띄우는 명령이 리뷰의 낱말로 서면 감독도
        // 일꾼도 에이전트를 안 띄운다는 결정이 깨진다. 일꾼 글은 Claude Code 만 받으니(moai-obxm) 다른 벤더의 그
        // 명령을 이름으로 댈 까닭도 없다.
        let spawns = ["codex review", "codex exec", "agy -p"];
        for (surface, text) in [
            ("낱말표", verbs_section()),
            ("규칙 셋", rules()),
            ("감독 스킬", supervise()),
            ("tmux 스킬", tmux()),
            ("Saycode 스킬", saycode()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            for spawn in spawns {
                assert!(!text.contains(spawn), "{surface} 이 새 에이전트를 띄우는 {spawn} 를 가르친다");
            }
        }
        let brief = worker();
        let review = &brief[step_at(&brief, "7")..step_at(&brief, "7-1")];
        assert!(review.contains("never start another agent program"), "7 이 다른 에이전트를 띄우지 말라고 안 한다");
    }

    /// **예시가 제 스타일을 지킨다**(moai-1xf2). 스타일을 가르치는 글에서 예시가 어긋나면
    /// 읽는 쪽은 규칙이 아니라 예시를 따라 적는다 — 예시가 실제 글이고 규칙은 설명이다.
    ///
    /// 제목의 잣대는 **보드가 실제로 쓰는 자**다 — `view::TITLE_CAP` 을 `text::width` 로 잰다.
    /// 손으로 적은 숫자를 `chars().count()` 로 재던 판은 둘 다 틀렸다: 한글 한 글자는 두 칸이라
    /// 글자 수로 재면 상한이 두 배로 늘고, 그렇게 지나간 첫 예시 제목이 48칸으로 보드에서
    /// 실제로 잘렸다 — 짧게 쓰라고 가르치는 글이 잘리는 제목을 내밀고 있었다.
    ///
    /// 규칙이 아니라 **예시에만** 매는 잣대다 — 이슈 제목을 셈해 막는 자리는 없다.
    #[test]
    fn the_style_example_obeys_the_style() {
        let reference = reference();
        assert!(reference.contains(WRITING_EXAMPLE), "참고 문서에 글 스타일 예시가 없다");
        // 여는 `moai add '` 에 맨다 — 첫 따옴표로 찾으면 앞 산문에 따옴표가 하나 들면
        // 조용히 엉뚱한 토막을 제목으로 재고도 초록이다.
        let title = WRITING_EXAMPLE
            .split_once("moai add '")
            .and_then(|(_, rest)| rest.split_once('\''))
            .map(|(t, _)| t)
            .expect("예시 명령에 제목이 없다");
        let cap = crate::view::TITLE_CAP;
        let w = crate::text::width(title);
        assert!(w <= cap, "예시 제목이 보드({cap}칸)에서 잘린다 — {w}칸, {title}");
        assert!(!title.contains('\n'), "예시 제목이 두 줄이다 — {title}");
        // 본문은 목록이고, 가르친 갈래는 셋이다(무엇이 어긋났는가·무엇을 봤는가·어디를 고치는가).
        // 여는 줄에서 자른다 — 닫는 줄(`BODY\n`)로 자르면 heredoc 뒤의 글을 본문으로 읽는다.
        let body = WRITING_EXAMPLE.split("<<'BODY'\n").nth(1).expect("예시 본문이 없다");
        let lines = body.lines().take_while(|l| *l != "BODY");
        assert!(lines.clone().count() >= 3, "예시 본문이 가르친 세 갈래를 다 안 보여 준다");
        for line in lines {
            assert!(line.starts_with("- "), "예시 본문이 목록이 아니다 — {line}");
        }
    }

    /// **넘겨받는 줄은 한 꼬리로 선다**(moai-0zjo 리뷰) — 규칙 5 의 글([`TAKE_OVER`])과 거절문·`mv` 의 알림
    /// ([`TAKE_YES`])이 갈리면, 글을 고친 사람은 거절문이 따라온다고 믿고 거절문은 옛 글을 낸다.
    #[test]
    fn the_take_over_line_ends_with_its_tail() {
        assert!(TAKE_OVER.ends_with(&format!(" {TAKE_YES}")), "{TAKE_OVER}");
        assert!(rules().contains(TAKE_OVER), "규칙 5 의 글이 넘겨받는 줄을 안 싣는다");
    }

    /// 규칙의 이름이 스킬에 그대로 선다. 훅의 거절문 쪽은 `hook` 의 시험이 본다.
    #[test]
    fn the_skill_names_each_rule_as_the_hook_does() {
        let skill = reference();
        let block = agents();
        for n in 1..=RULES.len() {
            let title = format!("**{n}. {}.**", RULES[n - 1]);
            assert!(skill.contains(&title), "스킬에 규칙 {n} 의 이름이 없다 — {title}");
            // 짧아진 블록도 같은 제목을 든다(moai-w0zr) — 규칙 5 만 제목 뒤에 쉼표가 붙는다.
            let short = format!("{n}. **{}", RULES[n - 1]);
            assert!(block.contains(&short), "AGENTS 블록에 규칙 {n} 의 이름이 없다 — {short}");
        }
        assert!(skill.contains(&make_review("--parent <the issue>")), "리뷰를 세우는 줄이 갈라졌다");
        for step in REVIEW_STEPS.lines() {
            assert!(skill.contains(step.trim()), "리뷰 걸음이 갈라졌다 — {step}");
            // **줄은 들여쓰기 뒤 곧바로 `moai ` 로 시작한다** — [`close_steps`] 가 그 첫 낱말을
            // 겨눌 트래커의 머리로 바꾼다(moai-j2vp). 설명 글이 앞서는 줄이 하나라도 서면 `-C` 가
            // 그 글 안에 박히고, 아예 없으면 말없이 맨 `moai` 가 남는다.
            assert!(step.trim_start().starts_with("moai "), "리뷰 걸음이 moai 로 안 시작한다 — {step}");
        }
    }

    /// **리뷰 원문을 그대로 붙이라는 글과 64KB 거절문이 한 길을 댄다**(moai-b8aj). 안내는
    /// `note -b -` 로 그대로, 거절문은 "요약하고 원문은 파일로" 라 서로 어긋나 있었다 — 큰 리뷰를
    /// 닫는 일꾼마다 밟는다.
    ///
    /// **상한은 표면마다 모든 자리를 잰다**(리뷰 moai-4u6b.5hl). 두 상수만 재던 판은 규칙 3·참고
    /// 문서·그때 있던 한국어 절차에 손으로 적은 `64KB` 를 안 봐, 상한을 올리면 그 셋이 옛 수를 대는 채로
    /// 초록이었다. 수째 읽어 견준다 — `contains("4KB")` 는 `64KB` 에도 맞는다.
    #[test]
    fn the_review_note_and_the_size_limit_say_one_thing() {
        let limit = crate::model::MAX_TEXT_BYTES / 1024;
        // `<크기>KB` 는 자리 표시라 수가 없다 — 그것만 건너뛰고 적힌 수는 모두 잰다.
        let stated = |text: &str| -> Vec<String> {
            text.match_indices("KB")
                .map(|(at, _)| {
                    let head = &text[..at];
                    head[head.trim_end_matches(|c: char| c.is_ascii_digit()).len()..].to_string()
                })
                .filter(|digits| !digits.is_empty())
                .collect()
        };
        for (surface, text) in [
            ("AGENTS 블록", agents()),
            ("SKILL.md", skill()),
            ("참고 문서", reference()),
            ("감독 스킬", supervise()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            for said in stated(&text) {
                assert_eq!(
                    said.parse::<usize>().ok(),
                    Some(limit),
                    "{surface}: 적힌 상한 {said}KB 가 실제({limit}KB)와 다르다"
                );
            }
        }
        for (what, text) in [("REVIEW_OVER_LIMIT", REVIEW_OVER_LIMIT), ("REVIEW_STEPS", REVIEW_STEPS)] {
            let said = stated(text);
            assert!(
                !said.is_empty() && said.iter().all(|d| d.parse::<usize>().ok() == Some(limit)),
                "{what}: 글의 상한이 실제와 다르다 — {said:?}"
            );
        }
        assert!(rules().contains(REVIEW_OVER_LIMIT), "규칙 3 이 넘칠 때의 길을 안 댄다");
        assert!(reference().contains(REVIEW_OVER_LIMIT), "참고 문서가 넘칠 때의 길을 안 댄다");
        assert!(worker().contains(&indent(REVIEW_OVER_LIMIT, "    ")), "일꾼 걸음이 넘칠 때의 길을 안 댄다");
        // 상한 자체에서 넘는 글을 짓는다 — 손으로 적은 수는 상한이 그것을 넘어서면 `unwrap_err` 가
        // 엉뚱한 패닉으로 터진다. `가` 는 3바이트다.
        let big = "가".repeat(crate::model::MAX_TEXT_BYTES / 3 + 1);
        let refused = crate::model::check_text_size(|| "t-r".into(), "note", &big).unwrap_err().to_string();
        let said = REVIEW_OVER_LIMIT.replace("<size>", &big.len().div_ceil(1024).to_string()).replace('\n', "\n      ");
        assert!(refused.contains(&said), "거절문이 다른 길을 댄다\n{refused}");
        // 거절문은 잰 수를 그대로 내민다 — 자리 표시가 남으면 받는 쪽이 첫 줄을 손으로 채운다.
        assert!(!refused.contains("<size>"), "거절문이 `<size>` 를 안 채웠다\n{refused}");
    }

    /// 포맷 문자열 안의 `{{`·`}}` 가 제대로 풀렸는가. 참고 문서의 파이썬 한 줄이
    /// 딕셔너리를 쓰므로, 한 번 틀리면 복사해 친 명령이 문법 오류로 죽는다.
    ///
    /// **여러 줄 명령은 들여쓰지 않는다.** 4칸 들여쓴 채 복사하면 파이썬 소스 줄이 공백으로
    /// 시작해 `IndentationError` 로 죽고, 파이프 끝의 `moai note` 는 빈 글을 받아 원문을 못 남긴다.
    #[test]
    fn the_python_one_liner_survives_formatting() {
        let reference = reference();
        assert!(reference.contains(".get('message',{}).get('content')"));
        assert!(reference.contains("\npython3 -c \"\nimport json,sys\n"), "리뷰 원문을 꺼내는 파이썬이 들여써졌다");
    }

    /// **넘겨준 보고를 집는다**(리뷰 moai-4u6b.5hl). 서브에이전트가 `SubagentHandback` 으로 보고를
    /// 넘기면 그 뒤에 "보고를 보냈다" 같은 맺음말을 한 줄 더 적는다 — 마지막 `text` 블록만 집던
    /// 한 줄은 그 맺음말을 원문으로 적고도 조용했다(이 기계의 대화록 487개 중 486개가 그 꼴이고,
    /// 리뷰만한 크기의 24개 중 8개가 보고를 넘겨준 판이었다). 빈 글이 아니라 `moai note` 의
    /// "메모가 비었다" 도 안 서고, 넘는지 재는 것도 그 맺음말로 잰다.
    #[test]
    fn the_one_liner_picks_the_handed_back_report() {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let reference = reference();
        let head = "python3 -c \"";
        let open = reference.find("\npython3 -c \"\n").expect("리뷰 원문을 꺼내는 한 줄이 없다") + 1 + head.len();
        let script = &reference[open..];
        // 파이썬 안에는 큰따옴표가 없다 — 셸이 `-c "…"` 로 싸는 글이라 그것이 곧 닫는 자다.
        let script = &script[..script.find('"').expect("파이썬이 안 닫힌다")];
        let Some(python3) = needed("python3") else { return };
        let s = crate::scratch::Scratch::new("handback");
        let line = |v: serde_json::Value| format!("{}\n", serde_json::json!({"message": {"content": v}}));
        let text = |t: &str| serde_json::json!([{"type": "text", "text": t}]);
        let run = |name: &str, body: &str| -> String {
            let path = s.path().join(name);
            std::fs::write(&path, body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut child = Command::new(&python3)
                .arg("-")
                .arg(&path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("python3 를 실행하지 못했다 — 이 시험에는 python3 가 있어야 한다");
            child.stdin.take().expect("stdin").write_all(script.as_bytes()).expect("스크립트를 못 넘겼다");
            let out = child.wait_with_output().expect("python3 가 안 끝났다");
            assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).trim_end().to_string()
        };
        let report = "리뷰 원문 — 1. src/x.rs:1 어긋났다";
        let handed = format!(
            "{}{}{}",
            line(text("보겠다")),
            line(serde_json::json!([{"type": "tool_use", "name": "SubagentHandback", "input": {"message": report}}])),
            line(text("보고를 넘겼다.")),
        );
        assert_eq!(run("handed.jsonl", &handed), report, "넘겨준 보고 대신 맺음말을 집는다");
        // 넘겨주는 호출이 없는 판은 그대로 마지막 `text` 블록이다 — 그 길을 걷어내지 않는다.
        let plain = format!("{}{}", line(text("보겠다")), line(text(report)));
        assert_eq!(run("plain.jsonl", &plain), report, "넘겨주지 않은 판의 원문을 못 집는다");
    }

    /// 템플릿 문법의 `{{`·`\{{` 도 포맷을 지나 그대로 선다. 한 번 틀려 참고 문서가 `{이름}` 과 `\{` 를
    /// 가르쳤고, 그대로 쓴 템플릿은 변수가 아니라 글자가 됐다.
    #[test]
    fn the_template_syntax_survives_formatting() {
        let reference = reference();
        for want in ["`{{name}}`", "`{{`", "`\\{{`"] {
            assert!(reference.contains(want), "참고 문서에 {want} 가 없다 — 포맷이 중괄호를 깎았다");
        }
        assert!(!reference.contains("`{name}`"), "참고 문서가 `{{{{name}}}}` 을 `{{name}}` 으로 깎았다");
    }

    /// **발동어는 두 말을 함께 싣는다**(moai-54k2 리뷰). 심는 글은 영어지만 이 줄은 산문이 아니라
    /// 짝맞추개다 — 한국어로 묻는 저장소에서 한국어 발동어를 걷으면 스킬이 안 서고, 세션은 이 줄이
    /// 막으려는 TodoWrite 로 돌아간다. 걷혔던 낱말들을 이름째 잰다: 글을 다시 쓸 때 조용히 빠지는
    /// 자리라, 머리만 재던 시험은 발동이 떨어지는 것을 못 봤다.
    #[test]
    fn the_skill_description_keeps_its_korean_triggers() {
        let head =
            |text: &str| text.lines().find(|l| l.starts_with("description: ")).expect("발동어 줄이 없다").to_string();
        assert!(head(&skill()).contains("when a feature request has to be split into several parts"));
        for (whose, said, triggers) in [
            (
                "moai",
                head(&skill()),
                ["뭐부터 할까", "할 일 정리", "이슈 만들어", "진행 상황", "이거 나중에 하자"].as_slice(),
            ),
            (
                "moai-supervise",
                head(&supervise()),
                ["감독해 줘", "backlog 나눠 줘", "놀고 있는 세션에 일 시켜"].as_slice(),
            ),
            // 위키 스킬(moai-bl3x)의 발동어. 사람이 "위키 갱신" 이라고 불러야 훑기가 선다.
            ("moai-wiki", head(&wiki()), ["위키 갱신", "매뉴얼 써", "문서화해 줘", "wiki 정리"].as_slice()),
            // tmux 스킬(moai-u99i)은 감독이 `$TMUX` 안에서 부른다 — 사람이 칸을 이름으로 부를 때도 서야 한다.
            ("moai-tmux", head(&tmux()), ["일꾼 칸", "일꾼 창 열어", "칸 비워"].as_slice()),
            // cmux 스킬(moai-p5sz)은 감독이 cmux 탭 안에서 부른다 — cmux 에서 사람이 보는 것은 탭이다.
            ("moai-cmux", head(&cmux()), ["일꾼 탭", "일꾼 창 열어", "탭 비워"].as_slice()),
            // Saycode 스킬(moai-l244)도 감독이 Saycode 안에서 부르고, 사람이 일꾼 세션을 이름으로 부를 때도 선다.
            ("moai-saycode", head(&saycode()), ["일꾼 세션", "일꾼 열어", "saycode"].as_slice()),
            // 되살리기 스킬(moai-uqf7)은 사람이 부를 때만 선다 — 2026-10-10 에 사람이 쓴 말이 "되살려" 였다.
            ("moai-recover", head(&recover()), ["되살려", "세션 복구", "이어 가게 해"].as_slice()),
        ] {
            for trigger in triggers {
                assert!(said.contains(trigger), "{whose} 의 발동어에서 {trigger} 가 빠졌다 — {said}");
            }
            // 영어 쪽도 함께 선다 — 한쪽만 남기면 다른 말로 묻는 쪽이 못 부른다.
            assert!(said.contains("Use "), "{whose} 의 발동어에 영어가 없다 — {said}");
            // 발동어 줄은 1,024자까지다. 두 말을 실어도 그 안이어야 한다.
            assert!(said.chars().count() <= 1024, "{whose} 의 발동어가 상한을 넘었다 — {}자", said.chars().count());
        }
    }

    /// 스킬의 frontmatter 는 **첫 줄**에서 시작해야 읽힌다.
    #[test]
    fn the_frontmatter_opens_the_skill() {
        let skill = skill();
        // 글자 단위로 자른다 — 바이트로 자르면 한글 한가운데서 끊겨, 실패를 알리려던
        // 자리가 제가 먼저 죽는다.
        let head: String = skill.chars().take(40).collect();
        // 이름은 `skill::NAMES`·`skill::OPTIONAL` 의 것이다 — 위키가 스킬 이름을 id 에서 거르는 `skill::EVER_PLANTED` 는 그
        // 목록을 다 든다(moai-mdzx.3pm, moai-six5.1xz). 머리의 이름이 그 목록과 갈리면 고친 이름이 다시 없는 id 로 선다.
        let [moai, supervisor, wiki_skill, recover_skill, plan_skill] = crate::skill::NAMES;
        let [
            crate::skill::Optional { name: tmux_skill, .. },
            crate::skill::Optional { name: cmux_skill, .. },
            crate::skill::Optional { name: saycode_skill, .. },
            crate::skill::Optional { name: herdr_skill, .. },
        ] = crate::skill::OPTIONAL;
        assert!(skill.starts_with(&format!("---\nname: {moai}\ndescription: ")), "{head}");
        assert!(supervise().starts_with(&format!("---\nname: {supervisor}\ndescription: ")), "감독 스킬의 머리가 없다");
        assert!(plan().starts_with(&format!("---\nname: {plan_skill}\ndescription: ")), "planning skill frontmatter");
        assert!(wiki().starts_with(&format!("---\nname: {wiki_skill}\ndescription: ")), "위키 스킬의 머리가 없다");
        assert!(tmux().starts_with(&format!("---\nname: {tmux_skill}\ndescription: ")), "tmux 스킬의 머리가 없다");
        assert!(cmux().starts_with(&format!("---\nname: {cmux_skill}\ndescription: ")), "cmux 스킬의 머리가 없다");
        assert!(
            saycode().starts_with(&format!("---\nname: {saycode_skill}\ndescription: ")),
            "Saycode 스킬의 머리가 없다"
        );
        assert!(herdr().starts_with(&format!("---\nname: {herdr_skill}\ndescription: ")), "herdr 스킬의 머리가 없다");
        assert!(
            recover().starts_with(&format!("---\nname: {recover_skill}\ndescription: ")),
            "되살리기 스킬의 머리가 없다"
        );
        // 일꾼 글은 스킬이 아니라 감독 스킬의 참고 파일이다(moai-obxm) — 머리가 서면 그 글이 메시지 한가운데 YAML 로 선다.
        assert!(worker().starts_with("# Worker steps\n"), "일꾼 글이 제목으로 안 연다");
    }

    /// **감독이 일꾼에게 가르치는 펼치기는 참고 문서의 그 명령이다.** 길이 둘로
    /// 갈라지면 일꾼마다 다르게 고른다 — 첫 실행에서 `add` 로 새 줄을 세운 일꾼이 있었다.
    /// 리뷰 이슈를 세우는 줄은 규칙 3 의 그 조각이라 빼고 센다 — `moai add` 를 통째로
    /// 막던 판은 그 조각을 못 실어, 관점(`-b`) 없는 줄을 손으로 줄여 적었다.
    #[test]
    fn the_supervisor_teaches_promote_as_the_one_way() {
        let (supervise, reference, brief) = (supervise(), reference(), worker());
        let work = &brief;
        let promote = "moai backlog promote <id> --from -";
        assert!(reference.contains(promote), "참고 문서의 펼치기 줄이 바뀌었다");
        assert!(work.contains(promote), "일꾼 글이 promote 를 안 가르친다");
        assert!(supervise.contains("`moai backlog promote`"), "감독이 일꾼이 무엇으로 펼치는지 모른다");
        let review = make_review("--parent <epic>");
        assert!(brief.contains(&review), "에픽 리뷰를 규칙 3 의 줄로 안 세운다");
        assert!(!supervise.contains("moai add"), "감독이 promote 말고 다른 길을 가르친다");
        assert!(!work.replace(&review, "").contains("moai add '<"), "일꾼이 promote 말고 다른 길로 펼친다");
        // 되짚기(7-1)의 줄도 promote 이고, 루트의 그 에픽을 가리킨다. `brief.contains(RECALL)` 는
        // 글이 그 상수를 끼워 넣는 한 늘 참이라, 줄의 모양은 여기서 따로 맨다 — `moai backlog add` 로
        // 바꿔 7-1 이 거꾸로 backlog 로 내보내라고 가르쳐도 다른 시험은 다 초록이었다.
        assert!(
            RECALL.starts_with("moai -C \"<root>\" backlog promote ") && RECALL.contains(" -e <epic> "),
            "되짚기가 루트의 그 에픽에 promote 로 멤버를 세우지 않는다 — {RECALL}"
        );
        // 되짚기의 자리는 일꾼이 채운다 — 감독이 채우는 목록(3)에 같은 이름이 들면 맡긴 backlog 의 값이
        // 그 줄에 미리 박혀 온다(첫 판의 `<제목>` 이 그랬다). `<root>` 만 감독이 채우라고 둔 자리다.
        let list = slot_list(&supervise);
        let slots = brief[step_at(&brief, "7-1")..step_at(&brief, "8")]
            .split('<')
            .skip(1)
            .filter_map(|s| s.split_once('>'))
            .map(|(s, _)| format!("`<{s}>`"));
        for slot in slots.filter(|s| s != "`<root>`") {
            assert!(!list.contains(&slot), "감독이 되짚기의 자리 {slot} 를 채운다 — {list}");
        }
    }

    /// **일꾼의 걸음(`worker`)에 첫 실행에서 넘어진 자리가 선다.** 감독 스킬에만 적으면 시험은 초록인데
    /// 일꾼은 못 읽는다 — `MERGE_HEAD` 가 실제로 그랬다. 하나라도 빠지면 다음 일꾼이 같은 자리에서 또
    /// 넘어진다. 걸음은 감독 스킬의 `references/worker.md`([`worker`])에 서고, 감독의 메시지([`message`])가 그것을 읽으라고
    /// 이른다(moai-fim6).
    #[test]
    fn the_worker_brief_carries_what_the_first_run_tripped_on() {
        let (brief, supervise) = (worker(), supervise());
        let work = &brief;
        assert!(supervise.contains(&message()), "감독이 보내는 메시지의 머리가 message 가 아니다");
        // 걸음은 감독 SKILL.md 가 아니라 그 참고 파일(`references/worker.md`)에 선다 — 감독은 보낼 때만 읽는다.
        assert!(!supervise.contains(&brief), "감독 SKILL.md 가 일꾼 걸음 전부를 싣는다");
        let review = make_review("--parent <epic>");
        for (piece, why) in [
            // 거절은 돌아가지 않고 거절문의 명령대로 고친다 — 옛 바이너리를 위한 서브에이전트 우회는 걷었다(moai-fim6).
            ("is not worked around: fix it the way the", "훅의 거절을 우회한다"),
            ("only once that merge has really", "병합 전에 done 으로 옮기지 말라는 말이 없다"),
            ("Do not review member by member", "멤버 리뷰를 걷었다는 말이 없어 일꾼이 멤버마다 리뷰한다"),
            ("`low`·`medium`·`high`", "멤버를 잴 난이도의 폭이 없다"),
            ("/code-review <grade> --fix", "에픽 끝의 xhigh·max 리뷰가 없다"),
            ("in one line in the angle (`-b`)", "고른 등급의 까닭을 남기라는 말이 없다"),
            (review.as_str(), "에픽 리뷰 이슈를 관점과 함께 에픽에 매는 줄이 없다"),
            ("The tracker you edit is always the root's", "워크트리의 트래커를 고쳐 병합에서 스냅샷이 충돌한다"),
            ("`MOAI_HERE`", "옮김을 끄는 손잡이를 켜지 말라는 말이 없다"),
            ("review subagent", "서브에이전트가 워크트리의 .moai 를 고친다"),
            ("`ExitWorktree(keep)`", "루트로 돌아오는 걸음이 없다"),
            ("MERGE_HEAD", "남이 열어 둔 병합을 봉인하지 말라는 말이 없다"),
            ("-- .moai/", "트래커 커밋이 열린 병합을 봉인한다"),
            ("Do not use `--no-commit`", "병합을 한 번에 끝내라는 말이 없다"),
            ("git merge --no-ff", "fast-forward 로 끝나 병합 커밋이 안 선다"),
            ("git merge --abort", "루트 병합이 충돌할 때의 길이 없다"),
            ("the unfolded epic's id", "보고에 에픽이 없어 감독이 멤버를 못 본다"),
        ] {
            assert!(brief.contains(piece), "{why} — {piece}");
        }
        // 리뷰는 무엇이 나왔는지를 남기며 닫는다. 워크트리가 남아 있으면 훅이 그 에픽을 옆의
        // 일로 읽어 `-m` 없는 닫기를 못 막으니, 닫기는 워크트리를 지운 뒤다.
        for step in close_steps("<review id>", "moai").lines() {
            assert!(brief.contains(step.trim()), "리뷰 닫기 걸음이 갈라졌다 — {step}");
        }
        let removed = brief.find("git worktree remove").expect("워크트리를 지우는 걸음이 없다");
        let closed = brief.find("moai mv <review id> done").expect("리뷰를 닫는 걸음이 없다");
        assert!(removed < closed, "워크트리를 지우기 전에 리뷰를 닫는다");
        // 에픽 리뷰는 본 가지를 받은 뒤다 — 먼저 보면 충돌을 푼 자리가 리뷰 없이 본 가지에 선다.
        let synced = brief.find("pull <base branch> into the worktree").expect("본 가지를 받는 걸음이 없다");
        let reviewed = brief.find("/code-review <grade> --fix").expect("에픽 리뷰 걸음이 없다");
        assert!(synced < reviewed, "본 가지를 받기 전에 에픽 전체를 리뷰한다");
        // 되짚기는 에픽 리뷰 뒤·병합 앞이다 — 앞에 두면 그 리뷰가 넘긴 것을 못 보고, 뒤에 두면
        // 에픽이 이미 닫혔다. 없으면 에픽이 내건 것이 backlog 로 빠진 채 닫힌다(moai-l288).
        let recalled = brief.find("7-1. Before merging").expect("병합 전에 backlog 를 되짚는 걸음이 없다");
        // 에픽 가지의 병합으로 찾는다 — 마일스톤 가지 절과 7 의 rebase 금지도 `merge --no-ff` 를 이른다(moai-nvju).
        let merged = brief.find("merge --no-ff worktree-<epic>").expect("병합 걸음이 없다");
        assert!(reviewed < recalled && recalled < merged, "되짚기가 에픽 리뷰 뒤·병합 앞이 아니다");
        assert!(brief.contains(RECALL), "되짚은 것을 멤버로 세우는 줄이 없다");
        assert!(brief.contains("already done"), "누가 펼친 backlog 를 또 펼쳐 에픽이 둘 선다");
        for (piece, why) in [
            // promote 는 닫힌 backlog 도 또 펼친다 — 8 에서 돌아와 다시 도는 7-1 이 같은 멤버를 둘 세운다.
            ("If that backlog is already done, do\n   not unfold it", "다시 도는 되짚기가 닫힌 backlog 를 또 펼친다"),
            // 되짚을 것을 창의 기억에만 두면 창을 비우거나 일을 이어받은 창이 아무것도 못 찾는다.
            (
                "Put `-e <epic>` on a backlog item you park mid-epic",
                "도중 담는 backlog 에 에픽을 안 달아 7-1 이 되찾지 못한다",
            ),
            ("show --type backlog -e <epic>", "도중 담은 backlog 를 트래커에서 찾는 길이 없다"),
            // 7-1 이 첫 칸에 남긴 멤버는 아무도 안 했다 — 9-1 이 그 멤버에 모델 줄을 적거나 10 이
            // 그 멤버를 닫으면 통계가 거짓이 되거나 에픽이 목적을 못 이룬 채 닫힌다.
            ("which nobody did", "아무도 안 한 멤버에 일한 모델을 남긴다"),
            (
                "members left in the first column by 7-1 and 4-3 — those members keep the epic open",
                "남긴 멤버를 10 에서 닫아 에픽이 목적을 못 이룬 채 닫힌다",
            ),
        ] {
            assert!(brief.contains(piece), "{why} — {piece}");
        }
        for (piece, why) in [
            ("A worker that refused the work", "맡기기를 거절한 일꾼을 빼라는 말이 없다"),
            ("in this same round against each other", "같은 바퀴에 보낸 둘이 같은 곳을 고친다"),
            ("comes out of the candidates until its report is checked", "보낸 backlog 가 둘째 일꾼에게 또 간다"),
            ("That member is the worker's", "감독이 훅에 떠밀려 일꾼의 멤버를 옮긴다"),
            ("whose sent work has not had its report checked", "맡긴 일을 하던 일꾼에게 또 맡긴다"),
            ("moai show <epic>", "backlog 로 확인하면 멤버가 안 보인다"),
            // 목록의 끝은 `<subdir>` 이 붙어 바뀌었다(리뷰 moai-rgp9.sdj 1번) — 자리 이름만 맨다.
            ("`<root>`", "감독이 루트 자리를 안 채워 일꾼이 제 워크트리를 루트로 읽는다"),
            ("`<subdir>`", "모노레포 하위 자리를 감독이 안 채워 일꾼이 거절되는 꼴로 구한다"),
            // 거둔 일은 일꾼 글의 그 절로 보낸다 — 첫 줄이 그 절을 이름으로 댄다.
            ("from \"Carrying on stalled work\"", "거둔 일의 메시지가 일꾼 글의 어느 절인지 안 댄다"),
            // `gone` 은 20분 조용했다는 것이지 끝났다는 것이 아니다(리뷰 moai-bkn4.c3d) — 사람의 답을 기다리며 프롬프트에 쉬는
            // 다른 기계·Codex 일꾼도 그렇게 읽혀, 그 워크트리를 둘째 일꾼에게 넘기면 산 두 세션이 한 가지에 선다.
            ("only once the person says that window has ended", "20분 조용한 일꾼의 워크트리를 둘째 일꾼에게 넘긴다"),
            // 세션 이름은 프로세스의 것이라 `claude --resume` 으로 되살아난 일꾼은 새 이름으로 선다(moai-ybns.451.ed8) —
            // 옛 이름이 목록에서 빠진 것을 끝난 것으로 읽으면 산 워크트리를 둘째 일꾼에게 넘기고, 이름으로 적어 둔
            // "보낸 일"·"거절" 을 놓쳐 그 창에 일을 또 맡긴다.
            ("with `claude --resume` comes back under a new name", "이름이 바뀐 일꾼의 워크트리를 끝난 것으로 읽는다"),
            ("Look for the worker by its worktree, not its name", "멈춘 워크트리의 일꾼을 이름으로 찾는다"),
            ("may be that worker — ask the person before sending to it", "되살아난 일꾼에게 일을 또 맡긴다"),
            // 7-1 이 첫 칸에 남긴 멤버는 에픽을 연 채 둔다 — 감독의 확인(5)이 그것을 어긋남으로 읽으면
            // 시킨 대로 한 보고마다 그 창이 안 비워지고 다음 backlog 도 못 받는다.
            (
                "A member the report says was left in the first column by the worker's 7-1",
                "감독이 일부러 남긴 멤버를 어긋난 보고로 읽는다",
            ),
        ] {
            assert!(supervise.contains(piece), "{why} — {piece}");
        }
        // 거둔 일의 절은 4-1 부터 끝까지 잇는다 — 그 범위가 4-1 위에서 끊기면 이어받은 일꾼만 워크트리의
        // `.moai` 를 고친다. **끝은 번호로 적지 않는다**: `11 까지` 로 적어 둔 뒤 12 가 붙자 이어받은 일꾼만 12 를
        // 못 받았다.
        let branches = worker_branches();
        let stalled = &branches[branches.find("## Carrying on stalled work").expect("거둔 일의 절이 없다")..];
        assert!(stalled.contains("from 4-1 to the end"), "거둔 일이 4-1 을 빼거나 끝을 자른다");
        // 거둔 일도 새 일과 같은 메시지를 받는다 — 모델 줄은 그 머리의 한 줄이고, 읽는 법은 일꾼 글에 한 번 선다.
        assert!(message().contains(MODEL_SLOT), "메시지에 모델 줄이 없다");
        assert!(work.contains(&indent(&model_rule(), "  ")), "일꾼 글이 모델 줄을 어떻게 읽는지 안 댄다");
        // **일꾼이 하는 일을 바꾸지 않는 내력·측정은 걸음에 안 싣는다**(moai-fim6) — 규칙은 남고 그 까닭의 숫자와 옛 판의
        // 우회만 걷었다. 내력은 주석과 커밋에 선다.
        for (gone, why) in [
            ("714", "git 꼴의 측정 수를 싣는다"),
            ("cases)", "git 꼴의 건수를 싣는다"),
            ("v0.1.1", "7-3 이 옛 릴리스의 내력을 싣는다"),
            ("91 lines", "7-3 이 옛 릴리스의 내력을 싣는다"),
            ("binary from before", "7 이 옛 바이너리를 위한 우회를 싣는다"),
            (".claude/worktrees", "거둔 일이 옛 워크트리 자리를 싣는다"),
            ("that has happened", "걸음이 일어난 일의 내력을 싣는다"),
        ] {
            // 거둔 일은 곁 글로 옮겼다(moai-w25x.mgu) — 그 절을 겨눈 줄도 그 글에서 잰다.
            assert!(!work.contains(gone) && !branches.contains(gone), "{why} — {gone}");
        }
    }

    /// **마일스톤 우선 규칙은 글이 유일한 자리다**(moai-s526, 2026-09-20 사용자 결정).
    ///
    /// 도구는 이것을 **막지 않는다** — `ready` 의 차례와 보드의 알림뿐이라, 규칙을 아는 길은
    /// 세 글(AGENTS 블록·감독 1·일꾼 브리프)밖에 없다. 한 곳에만 적으면 그 글을 안 읽는 쪽이
    /// 규칙을 모르는 채 밖의 일을 집고, 도구는 그것을 그대로 지나 보낸다.
    ///
    /// **"막지 않는다" 를 함께 맨다.** 그 줄이 빠지면 다음 사람이 훅에 규칙을 심어 게이트로
    /// 만든다 — 옛 moai 가 죽은 자리다.
    #[test]
    fn the_milestone_first_rule_stands_in_all_three_teachings() {
        // 블록은 이 약속을 두 줄로 줄여 든다(moai-w0zr) — 온 글은 참고 문서에 선다.
        let block = super::agents();
        for line in [
            "While a milestone is running, work inside it comes first; `p0` is the outside hotfix slot.",
            "The tool does not block outside work; never pull work into a running milestone yourself.",
        ] {
            assert!(block.contains(line), "AGENTS 블록이 마일스톤 먼저의 약속을 잃었다 — {line}");
        }
        let (agents, supervise, brief) = (reference(), supervise(), worker());
        // 감독 스킬은 이제 걸음을 안 품는다(moai-snyk) — 통째로 재도 일꾼의 같은 글이 메우지 않는다.
        assert!(!supervise.contains(&brief), "감독 스킬이 일꾼의 걸음을 품는다");
        let head = supervise.as_str();

        for (piece, why) in [
            ("While a milestone is running, what is inside it comes first", "AGENTS 블록에 규칙이 없다"),
            ("if even one member stands in a started\ncolumn, it is running", "무엇으로 시작을 재는지 안 적었다"),
            ("**`p0` gets picked up whether or not it is in the milestone**", "핫픽스 자리를 안 적었다"),
            (
                "**Nothing is blocked.** A `moai mv` that picks up work from outside goes straight\n  through",
                "막지 않는다는 것을 안 적었다",
            ),
            ("**Work is never pulled into a running milestone.**", "밖의 일을 안으로 끌어오지 않는다는 줄이 없다"),
            ("three doors put work in afterwards — the person opens two of them", "누가 들이는지를 안 적었다"),
            ("they say yes to a plan you", "사람이 예 한 계획이 드는 문으로 안 서 있다"),
            (
                "**A running milestone is the person's to fill.**",
                "계획에 도는 릴리스를 제 손으로 달지 말라는 줄이 없다",
            ),
        ] {
            assert!(agents.contains(piece), "{why} — {piece}");
        }
        for (piece, why) in [
            ("If a milestone is running, what is inside it comes first", "감독이 고르는 자리에 규칙이 없다"),
            ("The tool does not block this", "감독이 도구가 막아 줄 것으로 읽는다"),
        ] {
            assert!(head.contains(piece), "{why} — {piece}");
        }
        // 일꾼 쪽은 배포 기준으로 가르는 걸음이다(moai-589b) — 리뷰가 넘긴 것을 안팎에 둔다.
        for (piece, why) in [
            ("7-2.", "넘긴 것을 가르는 걸음이 없다"),
            ("--milestone none", "밖으로 보내는 길을 안 댄다"),
            ("does a `#bug` tag fit", "버그 수준을 있는 낱말로 안 잰다"),
            ("can a `Regression-of:` line be written", "되돌림을 안 센다"),
        ] {
            assert!(brief.contains(piece), "{why} — {piece}");
        }
    }

    /// **밖의 backlog 는 마일스톤을 달아야 들어온다**(moai-6qgz, 2026-09-21).
    ///
    /// 앞 시험이 매는 "안의 것이 먼저다" 는 감독이 **무엇을 고를지**만 정한다. 고른 것이 밖의
    /// backlog 일 때 그것을 안으로 들이는 길은 아무 데도 없었고, 그래서 감독이 브리프에 "마일스톤은
    /// 달지 마라" 고 적어 일꾼이 도는 판 밖의 일을 집었다. 도구는 그것을 그대로 지나 보낸다.
    ///
    /// **2026-09-25 에 뜻이 뒤집혔다.** 그때까지 이 자리는 "밖의 backlog 는 마일스톤을 달아야
    /// 들어온다" 였고, 감독이 들일지를 정했다. 사용자가 도는 마일스톤에 에이전트가 제 판단으로
    /// 밖의 줄을 달고 일한 판을 보고, 들이는 것은 사람만 하기로 정했다 — 감독은 밖의 일을
    /// **안 보내는** 것으로 답한다. 2026-09-21 의 사고(일꾼이 도는 판 밖의 일을 집었다)는
    /// 그대로 글에 남고, 답만 "달아 준다" 에서 "안 보낸다" 로 바뀐다.
    ///
    /// **두 글이 한 줄에 매인다.** 감독의 1 이 무엇을 보낼지 정하고 일꾼의 1 이 헤더에 실린
    /// 릴리스만 단다 — `MILESTONE_ATTACH` 하나에서 둘 다 나오므로, 한쪽만 고치면 여기서 붉어진다.
    #[test]
    fn an_outside_backlog_is_not_pulled_into_a_running_release() {
        let (supervise, brief) = (supervise(), worker());
        let head = supervise.as_str();

        for (piece, why) in [
            (MILESTONE_ATTACH, "감독이 일꾼이 다는 줄을 안 가리킨다"),
            (
                "**Work is never pulled into a running milestone — the supervisor does not bring an
outside backlog in.**",
                "밖의 backlog 를 안 들인다는 줄이 없다",
            ),
            (
                "a backlog item from
outside waits for the next round",
                "밖의 backlog 가 다음 회차로 미뤄진다는 말이 없다",
            ),
            (
                "The answer is to
stop sending outside work while a release runs",
                "2026-09-21 의 답이 무엇으로 바뀌었는지 안 적었다",
            ),
            ("**The tool refuses none of this**", "감독이 도구가 막아 줄 것으로 읽는다"),
            (
                "**Leave it unfilled** and the worker hangs the placeholder itself",
                "안 채운 자리가 무엇이 되는지 안 적었다",
            ),
        ] {
            assert!(head.contains(piece), "{why} — {piece}");
        }
        // **자리 이름은 목록 줄에서 찾는다** — 바로 아래 풀이 글도 `<milestone>` 를 적어, 감독 쪽
        // 전체에서 찾으면 목록에서 빠져도 초록이다. 줄의 모양이 바뀌어도 `slot_list` 하나만 따른다.
        let list = slot_list(head);
        assert!(list.contains("`<milestone>`"), "3 의 채우는 자리에 마일스톤이 없다 — {list}");

        // 일꾼 쪽은 **1 안에서** 잰다 — 펼치기와 같은 걸음이라야 워크트리가 서기 전에 달린다.
        let (one, two) = (step_at(&brief, "1"), step_at(&brief, "2"));
        assert!(one < two, "일꾼 걸음의 1 이 2 뒤에 섰다");
        for (piece, why) in [
            (MILESTONE_ATTACH, "일꾼이 마일스톤을 다는 줄이 1 에 없다"),
            ("If `<milestone>` is `none`", "아무것도 안 도는 판을 안 적었다"),
            (
                "**Hang only the `<milestone>` in the message, and nothing else**",
                "일꾼이 제 손으로 도는 릴리스를 달지 말라는 줄이 1 에 없다",
            ),
        ] {
            assert!(brief[one..two].contains(piece), "{why} — {piece}");
        }
    }

    /// **난이도 한 낱말이 개발의 역할과 에픽 끝 `max` 를 함께 가른다**(moai-84kd, 2026-09-15 사용자 결정 —
    /// 2026-10-12 에 모델 칸이 역할 칸이 됐다, moai-9tqo).
    ///
    /// 축을 따로 두면 브리프가 판단을 두 벌 들고, 둘이 어긋나는 날 싼 모델이 쓰기 경로를 맡는다.
    /// 그래서 짝은 리뷰 등급과 같은 낱말 위에 선다 — low·medium 은 `develop`, high 는 `complex` 다. 역할의 모델은
    /// 사람의 설정에서 읽는다. **브리프에 실려야 뜻이 있다**: 감독 스킬에만 적힌 규칙은 일꾼이 받는 글에 없다(`worker`).
    #[test]
    fn the_supervisor_picks_a_model_by_difficulty() {
        let (supervise, brief) = (supervise(), worker());
        // 감독 스킬은 걸음을 안 품는다(moai-snyk) — 통째로 재도 브리프의 같은 글이 감독 쪽에서 빠진 자리를
        // 메우지 않는다(표의 잣대가 한때 그렇게 가려졌다).
        assert!(!supervise.contains(&brief), "감독 스킬이 일꾼의 걸음을 품는다");
        let head = supervise.as_str();
        // **잣대는 한 벌이다.** 표도 일꾼의 잣대도 `DIFFICULTY` 에서 나온다 — 한쪽을 손으로
        // 다시 적으면 여기서 붉어진다.
        let table = difficulty_table();
        assert!(head.contains(&table), "2-1 의 표가 DIFFICULTY 에서 안 나온다");
        assert!(brief.contains(&indent(&difficulty_rubric(), "   - ")), "일꾼이 받는 잣대가 DIFFICULTY 에서 안 나온다");
        // **칸째로 맨다** — 머리의 `Role` 칸 자리에 짝이 서는지 본다. 줄 어디에 `` `develop` ``
        // 가 들기만 하면 되던 판은 칸을 바꿔 끼워도 초록이었다.
        let cells = |l: &str| l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>();
        let mut lines = table.lines();
        let header = cells(lines.next().expect("표에 머리가 없다"));
        let col =
            |name: &str| header.iter().position(|c| c == name).unwrap_or_else(|| panic!("표 머리에 {name} 칸이 없다"));
        let (level_col, role_col) = (col("Level"), col("Role"));
        let rows: Vec<Vec<String>> = lines.skip(1).map(cells).collect();
        // haiku 는 개발에 안 간다(2026-10-12 사용자 결정) — `low` 도 `develop` 이다.
        for (level, role) in [("low", "develop"), ("medium", "develop"), ("high", "complex")] {
            let row = rows
                .iter()
                .find(|r| r.get(level_col) == Some(&format!("`{level}`")))
                .unwrap_or_else(|| panic!("난이도 {level} 의 줄이 표에 없다"));
            assert_eq!(row.get(role_col), Some(&format!("`{role}`")), "{level} 의 짝이 {role} 이 아니다 — {row:?}");
        }
        // 에픽 끝은 그 에픽의 유일한 리뷰다. **`review` 역할의 모델로 `review_grade` 에서 보고**, 쓰기 경로·동시성·
        // 저장 형식·훅을 건드린 멤버가 들면 `max` 다(2026-10-12 사용자 결정) — 감독의 2-1 에 서고 **그 리뷰를 부르는
        // 일꾼에게도 같은 글로 선다.** 감독의 2-1 에만 적혀 있던 판은 그 리뷰가 도는 창에 한 번도 안 닿았다.
        let rule = epic_review_rule();
        assert!(
            rule.contains("`review` model at `review_grade`") && rule.contains("`moai models --json`"),
            "에픽 끝 리뷰가 역할의 모델과 등급을 설정에서 안 읽는다 — {rule}"
        );
        assert!(
            rule.contains(EPIC_MAX) && rule.contains("review_raise"),
            "EPIC_MAX 가 review_raise 로 한 칸 올리는 조건이 아니다 — {rule}"
        );
        // 옛 사다리("한 칸 위", `medium` 이면 가운데 모델)가 돌아오면 붉어진다 — 그 아래 칸이 리뷰를 싼 모델에 맡겼다.
        assert!(
            !rule.contains("one step above the heaviest member") && !rule.contains("means `"),
            "옛 리뷰 사다리가 돌아왔다 — {rule}"
        );
        assert!(head.contains(&rule), "감독의 2-1 에 에픽 끝 등급·모델 규칙이 없다");
        let step = &brief[step_at(&brief, "7")..step_at(&brief, "8")];
        assert!(step.contains("/code-review <grade> --fix"), "에픽 리뷰 걸음이 7 에 없다");
        assert!(step.contains(&indent(&rule, "   ")), "브리프 7 에 에픽 끝 등급·모델 규칙이 없다");
        assert!(step.contains("`/model <that model>`"), "에픽 끝 리뷰의 모델을 맞추라는 말이 세션 일꾼에게 없다");
        // 훅에 막힐 때 리뷰 서브에이전트로 돌리던 길은 옛 바이너리의 것이라 걷었다(moai-fim6).
        assert!(!step.contains("`Agent`'s `model`"), "옛 바이너리를 위한 리뷰 서브에이전트 우회가 남았다");
        // 일꾼이 받는 메시지에 그 자리가 있어야 감독이 채운다. **목록 줄에서 찾는다** — 바로 아래
        // 풀이 글도 자리를 적어, 감독 쪽 전체에서 찾으면 목록에서 빠져도 초록이었다.
        for slot in [MODEL_SLOT, EFFORT_SLOT, WORKER_SLOT] {
            assert!(message().contains(slot), "메시지에 {slot} 자리가 없다 — 감독이 골라도 일꾼은 모른다");
        }
        let list = slot_list(head);
        for slot in ["<model>", "<difficulty>", "<why>", "<effort>", "<worker kind>"] {
            assert!(
                list.contains(&format!("`{slot}`")),
                "감독이 채울 자리 목록에 {slot} 가 없다 — 그대로 실려 노트에 자리표시자가 남는다"
            );
        }
        // **감독이 채우는 자리와 일꾼이 고르는 자리는 이름이 다르다.** 7 의 `/code-review <등급>`
        // 는 개발해 본 일꾼이 고르는 자리다 — 목록에 같은 이름이 들면 읽기 전의 제안이 그 명령에
        // 미리 박힌다.
        assert!(brief.contains("/code-review <grade> --fix"), "일꾼이 고르는 리뷰 등급 자리가 없다");
        assert!(!list.contains("`<grade>`"), "감독이 일꾼의 리뷰 등급 자리를 채운다 — {list}");
        // **멤버는 따로 리뷰하지 않는다**(moai-bx6t, 2026-09-18 사용자 결정). 멤버마다
        // `/code-review` 를 부르던 판으로 돌아가면 리뷰가 두 벌 돌아 시간과 토큰이 곱으로 든다 —
        // 브리프에 에픽 끝 말고 다른 `/code-review` 가 서면 붉어진다.
        assert_eq!(
            brief.matches("/code-review").count(),
            1,
            "브리프에 에픽 끝 말고도 리뷰가 선다 — 멤버마다 보던 판이 돌아왔다"
        );
        assert!(brief.contains("Do not review member by member"), "브리프 5 가 멤버 리뷰를 걷었다고 말하지 않는다");
    }

    /// **감독은 일꾼을 서브에이전트로 세우고, 모델은 사람의 표에서 읽는다**(2026-10-12 사용자 결정, moai-9tqo.rsl).
    ///
    /// 값은 스킬 글에 굽지 않는다 — project 범위로 심은 스킬은 커밋되어 남에게 가고, 모델은 사람이 제 돈으로 고르는 값이다.
    /// 그래서 모델 이름은 기본값을 말하는 줄에만 서야 한다: 표를 바퀴 앞에 한 번 읽고(`moai models --json`), `Agent` 의
    /// 모델·effort 는 자리로 싣는다. 손으로 `sonnet` 을 박은 줄이 하나라도 서면 그 사람의 설정을 이긴다.
    #[test]
    fn the_supervisor_bakes_no_model() {
        let supervise = supervise();
        let round = supervise.find("## One round").expect("한 바퀴가 없다");
        assert!(supervise[..round].contains("moai models --json"), "감독이 바퀴 앞에 모델 표를 안 읽는다");
        assert!(supervise.contains(&models_defaults()), "기본값 줄이 MODELS_DEFAULT 에서 안 나온다");
        assert!(supervise.contains(&roles_table()), "역할 표가 ROLES 에서 안 나온다");
        let models: Vec<&str> = crate::user_config::MODELS_DEFAULT
            .iter()
            .filter(|(key, _)| ROLES.iter().any(|(role, _, _)| role == key))
            .map(|(_, model)| *model)
            .collect();
        assert!(models.len() >= 5, "역할의 모델을 못 골랐다 — {models:?}");
        for line in supervise.lines() {
            for model in &models {
                let named = line.contains(&format!("`{model}`")) || line.contains(&format!(" {model} "));
                assert!(!named || line.contains("default"), "기본값 밖에서 모델 {model} 을 박았다 — {line}");
            }
        }
        // `Agent` 줄은 모델과 effort 를 자리로 싣는다 — 감독이 역할의 값을 채운다.
        let raise = supervise.lines().find(|l| l.trim_start().starts_with("Agent(")).expect("일꾼을 띄우는 줄이 없다");
        assert!(
            raise.contains("model: <model>") && raise.contains("effort: <effort>"),
            "Agent 줄에 자리가 없다 — {raise}"
        );
        assert!(!raise.contains("isolation"), "Agent 줄이 워크트리를 따로 세운다 — {raise}");
        assert!(supervise.contains("Do not pass `isolation: \"worktree\"`"), "워크트리 격리를 쓰지 말라는 말이 없다");
        // 세션 길은 걷지 않았다 — 사람이 창을 보고 싶을 때와 Codex 일꾼(moai-uzhx)의 길이다.
        assert!(supervise.contains("## Workers in sessions"), "세션 길의 절이 없다");
        // Codex 일꾼은 C 가 세우는 절 이름을 가리킨다 — 절 이름이 바뀌면 둘이 함께 바뀐다.
        assert!(
            supervise.contains("`moai-cmux` /\n`moai-tmux`/`moai-herdr`, section \"Codex workers\""),
            "Codex 일꾼을 가리키는 문단이 없다"
        );
        // 서브에이전트가 멈추는 두 머리를 감독이 읽는다. 일꾼이 내는 쪽은 일꾼 글의 시험이 본다.
        for head in [RAISE_HEAD, DECISION_HEAD] {
            assert!(supervise.contains(head), "감독이 {head} 를 안 읽는다");
        }
        assert!(worker().contains(RAISE_HEAD), "일꾼이 {RAISE_HEAD} 를 안 낸다");
    }

    #[test]
    fn planning_briefs_share_the_core_and_draft_only_writes_scratch() {
        let core = plan_core();
        assert!(plan_brief().contains(&core));
        let draft = plan_brief_draft();
        assert!(draft.contains(&core));
        // 초안은 moai 를 아예 안 부른다 — `moai -C "<root>" edit` 처럼 감독 쪽 철자로 든 쓰기도 여기서 붉어진다.
        assert!(!draft.contains("moai "), "the draft brief runs a moai command:\n{draft}");
        // 물음을 `gap:` 으로 돌려주는 것은 초안만이다 — 감독의 펼치기는 열린 물음을 멤버 본문에 남기고, 그 보고에는
        // `gap:` 줄을 읽는 자리가 없다.
        assert!(draft.contains("gap: <what>"));
        assert!(!core.contains("gap"), "the shared core sends questions to gaps:\n{core}");
        // 멤버의 머리는 펼치기의 4 와 한 목록이다 — 공통 글이 따로 적은 목록을 시키면 한 브리프 안에서 머리가 갈린다.
        assert!(core.contains(DETAILED_BODY), "the shared core names other member headings:\n{core}");
        for term in ["moai models --json", "effort_plan", "AskUserQuestion", "Agent(", "--milestone", "--due"] {
            assert!(plan().contains(term), "missing {term}");
        }
        assert!(plan().contains("description: "), "the Agent call misses its required description");
        assert!(worker().contains(REVIEW_FOCUS));
        assert!(worker_codex().contains(REVIEW_FOCUS), "a Codex worker drops the planned review focus");
        assert!(supervise().contains("effort: <effort_plan>"));
    }

    #[test]
    fn planning_briefs_keep_decisions_and_contracts_without_prescribing_implementation() {
        let (core, briefs) = (plan_core(), [("draft", plan_brief_draft()), ("backlog", plan_brief())]);
        for contract in [
            "Bodies are markdown: use footnotes, math, Mermaid, snippets or pictures",
            "person's decisions and exclusions",
            "storage, concurrency, path security and output contracts",
            "numbers and budgets",
            "member order and review focus",
            "Give entry-point files and functions as navigation hints",
            "proposed signatures and types are hints, not contracts",
            "failure conditions they must catch",
            "Under `acceptance (which tests)`, write those failure conditions",
            "configured column names",
            "spaces and shell quoting",
            "<first column>",
            "shared files and order in the epic once",
            "do not repeat file lists or explanations",
            // 멤버 머리의 `order and the files it shares`(DETAILED_BODY)와 "에픽에 한 번" 이 한 브리프에서 갈리지 않게.
            "a member's `order and the files it shares` names only its own place and files and points to the epic",
        ] {
            // 공통 글에 선다(moai-i26i.1j6) — 두 브리프에 따로 적으면 한쪽만 고쳐져도 아래 셈은 푸르다.
            assert!(core.contains(contract), "plan contract stands outside plan_core: {contract}");
            for (name, brief) in &briefs {
                assert!(brief.contains(contract), "{name} brief misses plan contract: {contract}");
                assert_eq!(brief.matches(contract).count(), 1, "{name} brief repeats plan contract: {contract}");
            }
        }
        let skill = plan();
        for contract in [
            "same subagent rewrite the plan and bodies",
            "removing superseded designs",
            "history section at the end of the epic body",
            "park removed member drafts in the backlog",
            // 뺀 멤버의 초안을 호스트가 찾을 자리 — 돌려주는 꼴이 없으면 5 의 담기가 짐작이 된다.
            "`removed: <title>; body: <absolute file>`",
            "For each `removed:` line",
            "pass its exact title as one argument",
            "including any single quotes in the title",
            "create it after approval with `moai milestone add`",
        ] {
            assert!(skill.contains(contract), "missing plan step: {contract}");
        }
        assert!(!skill.contains("hook rule 1 refuses a new milestone"));
        assert!(rules().contains("Creating a milestone is also free of this rule"));
    }

    /// **`plan` 역할이 감독의 펼치기를 맡는다**(moai-w25x.jby, 2026-10-26 사용자 결정) — 표에 적어도 아무 데서 안 듣던
    /// 키였다. 감독이 그 모델로 펼치기 서브에이전트를 세우고, 일꾼은 펼친 에픽을 걸음 2 부터 받는다.
    ///
    /// **브리프 자체를 잰다**(리뷰 moai-w25x.54r) — 감독 글 전체에서 찾던 판은 1 의 문단이 `MILESTONE_ATTACH` 를 이미 들어,
    /// 브리프에서 빠져도 푸르렀다. 일꾼은 걸음 1 을 안 지나므로 그 걸음이 하던 것 — 죽은 릴리스 걷기까지 — 이 여기 서야 한다.
    #[test]
    fn the_plan_role_unfolds_before_the_send() {
        let s = supervise();
        let plan = s.find("model: <plan model>").expect("감독이 plan 모델로 펼치기를 안 세운다");
        assert!(plan < s.find("**3. Send.**").unwrap(), "펼치기가 보내기 뒤에 선다");
        let brief = plan_brief();
        for step in [
            "backlog promote <id> --dry-run --from -",
            "backlog promote <id> --from -",
            "moai -C \"<root>\" edit <epic> --milestone <milestone>",
            "moai -C \"<root>\" edit <epic> --due <due>",
            MILESTONE_CLEAR,
            PLAN_SENT,
        ] {
            assert!(brief.contains(step), "펼치기 브리프가 일꾼 걸음 1 의 {step} 를 안 옮겼다");
        }
        // **차례도 잰다**(리뷰 moai-w25x.54r) — 릴리스를 기한보다 먼저 건다(죽은 릴리스의 이른 기한이 사람의 기한을
        // 거절한다), 에픽의 표는 본문까지 다 지은 뒤다(다시 선 감독은 표가 선 에픽을 곧장 보낸다).
        let at = |piece: &str| brief.find(piece).unwrap_or_else(|| panic!("브리프에 {piece} 가 없다"));
        assert!(at(MILESTONE_CLEAR) < at("--due <due>"), "죽은 릴리스를 걷기 전에 기한을 건다");
        assert!(at("<scratchpad>/<epic>/<member>.md") < at(PLAN_SENT), "에픽을 다 짓기 전에 보낸 표를 단다");
        assert!(s.contains(&indent(&brief, "    ")), "감독 글에 펼치기 브리프가 없다");
        assert!(s.contains(PLAN_FIRST), "펼친 에픽을 걸음 2 부터 보내지 않는다");
        let two = &s[s.find("**2-2.").unwrap()..s.find("**3. Send.**").unwrap()];
        // 회사는 한 번 선다 — `Model ran:` 은 이미 `anthropic/<이름>` 이다(리뷰 moai-9tqo.jdi 3번과 같은 덫).
        assert!(two.contains("the name after `anthropic/`"), "펼치기의 모델 줄에 회사가 두 번 선다");
        // 보내기 전에 backlog 에 표를 단다 — 없으면 같은 backlog 가 펼치기 둘에게 간다.
        assert!(two.contains("'Sent: plan <agentId>'"), "펼치기를 세우며 backlog 에 표를 안 단다");
        for line in ["`not hung:`", "`docs` or `bulk`", "'Plan stopped: <its reason>'"] {
            assert!(two.contains(line), "감독이 펼치기의 {line} 를 안 읽는다");
        }
        // **감독이 채우는 자리만 3 의 이름을 쓴다** — 펼치기가 쓸 자리가 3 의 이름이면 감독이 그것까지 채운다.
        let list = slot_list(&s);
        let inputs = ["id", "title", "root", "milestone", "due", "person", "writing"];
        for slot in brief.split('<').skip(1).filter_map(|x| x.split_once('>')).map(|(x, _)| x) {
            if list.contains(&format!("`<{slot}>`")) {
                assert!(inputs.contains(&slot), "펼치기가 쓸 자리 <{slot}> 가 감독이 채우는 3 의 자리다");
            }
        }
        assert_eq!(brief.matches("<title>").count(), 1, "감독이 채울 `<title>` 이 머리 밖에도 선다");
    }

    /// **`model:` 줄을 다 본 뒤에 보고를 확인했다고 적는다**(moai-w25x.qi8, 리뷰 moai-nzmp.nfj 12번). 다시 선 감독은
    /// `Report-checked:` 만 읽고 확인을 다시 안 돈다 — 그 뒤에 두면 놓친 줄이 영영 빈다.
    #[test]
    fn the_model_lines_are_settled_before_the_report_is_marked_checked() {
        let s = supervise();
        let mark = s.find("moai note <epic> 'Report-checked: <merge hash>'").unwrap();
        assert!(s.find(UNWRITTEN).unwrap() < mark, "세션 일꾼의 줄 확인이 확인 표 뒤에 선다");
        assert!(
            s.find("write the `model:` line yourself").unwrap() < mark,
            "서브에이전트 일꾼의 줄이 확인 표 뒤에 선다"
        );
    }

    /// **역할 표의 이름은 설정의 키다**(moai-9tqo.rsl). 감독이 표에서 고른 역할로 `moai models --json` 을 읽으니,
    /// 철자가 하나라도 다르면 그 역할의 모델이 없는 키를 찾는다. 난이도 표의 역할도 그 안에 선다.
    #[test]
    fn the_roles_are_the_models_table() {
        let keys: Vec<&str> = crate::user_config::MODELS_DEFAULT.iter().map(|(key, _)| *key).collect();
        for (role, _, effort) in ROLES {
            assert!(keys.contains(&role), "역할 {role} 이 설정의 키가 아니다 — {keys:?}");
            for key in effort.split('`').skip(1).step_by(2) {
                assert!(keys.contains(&key), "역할 {role} 의 effort 키 {key} 가 설정에 없다");
            }
        }
        let models =
            keys.iter().filter(|k| !k.starts_with("effort") && **k != "review_grade" && **k != "review_raise").count();
        assert_eq!(models, ROLES.len(), "설정의 역할과 표의 역할 수가 다르다");
        for (level, role, _) in DIFFICULTY {
            assert!(ROLES.iter().any(|(r, _, _)| *r == role), "난이도 {level} 의 역할 {role} 이 표에 없다");
        }
    }

    /// **에이전트가 읽는 글 셋이 모두 `moai wiki search` 를 댄다**(moai-g8pt.y1u). 명령이 있어도 글이 안 대면
    /// 에이전트는 모르고, 모르면 안 부른다. 한 글에서 빠지면 그 글만 읽는 창이 위키를 못 찾는다.
    #[test]
    fn the_wiki_search_stands_in_the_block_the_skill_and_the_worker_steps() {
        for (name, text) in [("AGENTS 블록", agents()), ("SKILL.md", skill()), ("worker.md", worker())] {
            assert!(text.contains("moai wiki search"), "{name} 이 moai wiki search 를 안 댄다");
        }
    }

    /// **잣대의 글은 이 저장소 CLAUDE.md 의 리뷰 표와 같다.** 같은 축이라고 적어 두고 high 에서
    /// `동시성` 이 빠져 있었다 — 한 파일 안의 동시성 고침이 medium 으로 읽혀, 이 도구가 못 견디는
    /// 조용한 손실 쪽에 싼 모델과 싼 리뷰가 붙는다. 표를 옮겨 적은 두 자리는 여기서 견준다.
    #[test]
    fn the_rubric_is_the_review_table() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("CLAUDE.md");
        let claude = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (level, _, how) in DIFFICULTY {
            let row = format!("| `{level}` | {how} |");
            assert!(claude.contains(&row), "CLAUDE.md 의 리뷰 표와 {level} 의 잣대가 갈라졌다 — {row}");
        }
        // 에픽 끝을 한 칸 올리는 멤버(`review_raise = "write-path"` 일 때)도 두 자리가 같은 글이다 — 멤버를
        // 따로 안 보니 여기서 `동시성` 이 빠지면 그 설정을 켠 사람의 그 멤버가 한 번도 더 비싼 눈을 안 받는다.
        let brief = worker();
        assert!(claude.contains(EPIC_MAX), "CLAUDE.md 의 에픽 끝 승격 줄이 브리프와 갈라졌다 — {EPIC_MAX}");
        assert!(brief.contains(EPIC_MAX), "브리프 7 이 에픽 끝 승격 줄을 안 쓴다 — {EPIC_MAX}");
        // 에픽 둘에 걸친 묶음도 같은 꼴로 두 자리에 선다(moai-h89f) — 표에만 적으면 일꾼이
        // 받는 것은 브리프뿐이라 그 판을 재는 잣대가 리뷰를 부르는 창에 한 번도 안 닿는다.
        assert!(claude.contains(BUNDLE), "CLAUDE.md 의 리뷰 표에 에픽 둘에 걸친 묶음이 없다 — {BUNDLE}");
        assert!(brief.contains(BUNDLE), "브리프 7 이 묶음의 등급을 안 쓴다 — {BUNDLE}");
    }

    /// **리뷰가 도는 워크트리는 그 리뷰의 것이다**(moai-ww2u·moai-bu9i). 값을 실제로 잃은 두
    /// 판이고, 둘 다 브리프에 줄이 없어서 났다.
    ///
    /// 앞은 2026-09-21 — `--fix` 가 도는 워크트리에서 커밋 제목을 고치려고 친 한 줄이 리뷰가
    /// 이미 고쳐 둔 커밋 안 된 변경을 지웠다. 시킨 것은 감독이었으니 일꾼의 판단 실수가 아니라
    /// 브리프가 낸 사고다. 뒤는 2026-09-20 — 리뷰가 끝나 판단까지 적은 뒤에 그 리뷰가 세운
    /// 마지막 서브에이전트가 같은 워크트리의 파일을 제 판으로 다시 써, 커밋해 둔 되돌림을
    /// 덮었다. 그 뒤 돌린 시험의 초록은 그 에이전트의 파일을 잰 초록이었다.
    ///
    /// **훅으로 막지 않는다**(backlog `moai-uvs9` 의 두 길 가운데 글 쪽). 게이트를 하나 더 세우는
    /// 것은 "막지 않는다" 와 겨루고 그쪽이 더 무겁다 — 그래서 지키는 것은 읽는 사람이고, 이
    /// 시험이 그 줄이 서 있는지만 본다.
    #[test]
    fn a_running_review_owns_the_worktree() {
        let brief = worker();
        // **끝을 못 찾으면 붉어진다.** 여기서 브리프 끝으로 물러서면 7-1 의 이름이 바뀐 판에도
        // 아래 낱말이 한참 뒤의 걸음에서 걸려, 자리를 못 잡는 시험이 초록으로 선다.
        let step = &brief[step_at(&brief, "7")..step_at(&brief, "7-1")];
        for (piece, why) in [
            (
                "do not touch this worktree's branch or its working tree",
                "리뷰가 도는 동안 가지를 고치지 말라는 말이 없다",
            ),
            ("`commit --amend`", "고침을 날리는 명령을 이름으로 안 댄다"),
            ("`TaskStop`", "리뷰가 남긴 서브에이전트를 멈추는 걸음이 없다"),
            ("covers a commit you already made", "남은 에이전트가 무엇을 덮는지 안 적었다"),
        ] {
            assert!(step.contains(piece), "{why} — {piece}");
        }
    }

    /// **에픽 끝 리뷰가 도는 동안 멤버는 `review` 칸에 선다**(사용자 결정 2026-10-03, moai-vxld).
    /// 브리프가 칸을 말하지 않아 한 창은 옮기고 여러 창은 `in_progress` 에 두었다.
    ///
    /// **거절의 글을 도구의 글과 견준다.** 브리프는 `review` 칸이 없는 저장소를 그 거절로 알아보게
    /// 하는데, `refuse.no_column` 의 글이 바뀌고 브리프가 옛 글을 들고 있으면 일꾼은 거절을 "이
    /// 걸음이 없다" 로 못 읽고 멈추거나 우회한다. 다시 돌아온 판의 `mv.stale` 도 같다.
    #[test]
    fn the_brief_stands_members_in_review() {
        let brief = worker();
        let step = &brief[step_at(&brief, "7")..step_at(&brief, "7-1")];
        let issue = step.find(&make_review("--parent <epic>")).expect("7 에 리뷰 이슈를 세우는 줄이 없다");
        let moved = step.find(TO_REVIEW).expect("7 이 멤버를 review 칸에 세우지 않는다");
        assert!(issue < moved, "리뷰 이슈보다 먼저 멤버를 옮긴다");
        // 7 의 `--from` 은 2 가 멤버를 세운 칸이다 — 둘이 갈라지면 모든 멤버가 stale 로 남는다.
        assert!(brief.contains("moai mv <member> in_progress --from todo"), "2 가 멤버를 세우는 칸이 바뀌었다");
        assert!(TO_REVIEW.ends_with("--from in_progress"), "7 이 첫 칸의 멤버까지 옮긴다");

        // `mv` 가 실제로 지나는 길(`require_known` → `view::no_such_column`)로 짓는다 — 키를 직접 부르면
        // `mv` 가 다른 거절(`refuse.no_column_nor_rows`)로 바뀌어도 이 시험은 푸르다.
        let two = crate::config::Config::parse("prefix = \"a\"\nstatuses = \"todo, in_progress, done\"\n").unwrap();
        let why = two.require_known("review").expect_err("review 칸이 없는 설정이 review 를 받았다");
        let refusal = crate::view::no_such_column(crate::i18n::Lang::En, &why);
        assert!(refusal.starts_with(NO_REVIEW_COLUMN), "브리프가 옮겨 적은 거절이 도구의 글과 다르다 — {refusal}");
        // 글은 화면 말을 따른다 — 브리프는 영어 글을 "영어로는" 으로만 싣고 무엇을 읽을지를 말한다.
        assert!(step.contains("screen's language"), "다른 말 화면에서 거절을 못 알아본다");
        assert!(
            step.contains(&format!("\"{NO_REVIEW_COLUMN}\"")),
            "칸이 없는 저장소에서 이 걸음을 건너뛰라는 말이 없다"
        );
        let stale = crate::i18n::fill(
            crate::i18n::say(crate::i18n::Lang::En, "mv.stale"),
            &[("id", "<member>"), ("now", "review")],
        );
        assert!(stale.contains("already stands review"), "다시 돌아온 판의 거절 글이 바뀌었다 — {stale}");
        assert!(step.contains("already stands `review`"), "이미 review 에 선 멤버를 두라는 말이 없다");

        let close = &brief[step_at(&brief, "10")..step_at(&brief, "11")];
        assert!(close.contains("from `review`, where 7 stood it"), "10 이 review 에서 닫는다고 말하지 않는다");
    }

    /// **리뷰가 되풀이해 잡는 다섯 자리를 브리프가 싣는다**(moai-jza6). 그 전에는 감독이
    /// 브리프마다 손으로 실어, 실으면 잡히고 안 실으면 리뷰가 그때그때 운으로 잡았다.
    ///
    /// **다섯이 관점을 대신하지 않는다.** 이것만 적은 `-b` 는 어느 에픽에나 같은 글이라, 다음
    /// 사람이 "왜 이 등급이었나" 를 거기서 읽을 수 없다 — 그 말이 함께 서는지 본다.
    #[test]
    fn the_brief_carries_the_five_places_the_review_keeps_finding() {
        let brief = worker();
        // **7 안에 서는지까지 본다.** 브리프 아무 걸음이나 들여쓰기가 같아, 통째로 찾으면
        // 리뷰를 안 부르는 걸음에 실려도 초록이었다.
        let step = &brief[step_at(&brief, "7")..step_at(&brief, "7-1")];
        assert!(step.contains(&indent(REVIEW_ANGLE, "   ")), "브리프 7 의 다섯 자리가 REVIEW_ANGLE 에서 안 나온다");
        assert!(
            REVIEW_ANGLE.contains("They do not stand in for the angle"),
            "다섯이 관점을 대신하지 않는다는 말이 없다"
        );
        for n in 1..=5 {
            assert!(REVIEW_ANGLE.contains(&format!("\n{n}. ")), "{n} 번째 자리가 없다");
        }
        // **`-b` 에만 적으면 리뷰에 안 닿는다** — 리뷰 명령은 이슈를 안 읽는다.
        assert!(
            REVIEW_ANGLE.contains("They have to reach the review itself"),
            "다섯을 리뷰 쪽으로 보내는 길이 없다 — `-b` 에만 적히고 끝난다"
        );
    }

    /// **에픽을 닫는 창이 CHANGELOG 줄을 본다**(moai-umu2). v0.1.1 은 커밋 327개 뒤에 섰는데
    /// 절이 말하던 에픽은 스물넷 가운데 셋뿐이었고, 빠진 아홉을 절을 닫는 창이 131줄로 다시
    /// 썼다. 그 절은 릴리스 워크플로가 판 이름으로 잘라 그대로 배포 글로 쓴다.
    ///
    /// **막지 않는다.** 검사로 두면 게이트고, 빈 절로 배포가 멈추면 안 된다 — `moai status` 가
    /// 경고로 비영 종료하지 않는 것과 같은 자리다.
    ///
    /// **머지보다 앞에 선다.** 8 뒤에는 워크트리가 없고 남는 것은 세션 예닐곱이 함께 쓰는
    /// 루트뿐이라, 거기서 `CHANGELOG.md` 를 고치는 것은 "집은 일은 모두 워크트리에서" 와
    /// "루트는 트래커 커밋과 머지만" 을 한꺼번에 어긴다 — 게다가 그 뒤에 남은 커밋 줄은
    /// `.moai/` 만 담아, 고친 글이 루트에 커밋 없이 남거나 남의 커밋에 쓸려 든다.
    #[test]
    fn closing_an_epic_looks_at_the_changelog() {
        let brief = worker();
        let (at, end) = (step_at(&brief, "7-3"), step_at(&brief, "8"));
        let step = &brief[at..end];
        for (piece, why) in [
            ("CHANGELOG", "무엇을 보는지 안 적었다"),
            ("**Nothing checks this**", "게이트가 아니라는 말이 없다"),
            ("misses what was removed", "커밋 제목만 읽으면 걷은 판이 안 보인다는 말이 없다"),
            ("worktree, before the merge", "워크트리에서 머지 전에 쓰라는 말이 없다"),
            ("-- CHANGELOG.md", "고친 글을 담을 커밋 줄이 없다"),
        ] {
            assert!(step.contains(piece), "{why} — {piece}");
        }
        // **닫기보다도 앞이다** — 멤버가 닫히면 그 창은 규칙 2 로 저장소를 못 고친다.
        assert!(end < step_at(&brief, "10"), "CHANGELOG 를 닫은 뒤에 본다");
    }

    /// **위키 스킬이 대는 명령과 `--json` 키는 위키 저장 에픽(moai-ihu4)이 정한 것이다.** 이 글은
    /// 모든 저장소에 심겨 에이전트가 그 키로 갈라 읽는다 — 키 하나가 어긋나면 `jq` 가 `null` 을 돌려주고,
    /// 에이전트는 "없다" 로 읽는다. 목록은 그 에픽 본문의 모양과 그쪽이 사람에게 물어 정한 것(2026-10-04)
    /// 그대로다.
    const WIKI_KEYS: &[&str] = &[
        "dir",
        "dir_abs",
        "pages",
        "slug",
        "title",
        "path",
        "error",
        "kind",
        "no_dir",
        "outside",
        "not_a_dir",
        "issues",
        "id",
        "exists",
        "links",
        "text",
        "to",
        "anchor",
        "resolved",
        "anchor_resolved",
        "linked_from",
        "linked_from_partial",
        "conflict",
        "seen_count",
        "seen",
        "at",
        "by",
        "too_large",
        "refused",
        "failed",
        "skipped",
        "dir_link",
        "not_utf8",
        "unreadable",
    ];

    /// 위키 명령이 내는데 스킬이 **일부러 안 대는** 키 — `bytes` 는 고칠 것을 안 말하고, `said` 는 사람이 읽는
    /// 말이라 가르면 안 되며("Branch on `kind`, not on the words beside it"), `body` 는 원문이라 페이지 파일을 읽는
    /// 것과 같다. `by_email` 은 `seen` 의 `by` 곁에 선 메일이다 — 스킬은 사람을 `by` 로 대고, 메일은 이름이 같은 두 사람을
    /// 가를 때만 읽는다. 명령이 새 키를 더하면 [`the_wiki_skill_teaches_the_keys_the_wiki_prints`] 가 붉어지고, 스킬에
    /// 적을지 여기 둘지를 그때 정한다.
    #[cfg(unix)]
    const WIKI_UNTAUGHT: &[&str] = &["bytes", "said", "body", "by_email"];

    /// **`WIKI_KEYS` 를 실제 `moai wiki --json` 에 묶는다**(moai-ihu4.l2e). 손으로 옮긴 목록만 보던 판은 명령이
    /// 키를 바꿔도 초록이라, 심긴 스킬이 `jq` 에서 `null` 이 되는 키를 가르칠 수 있었다(리뷰 moai-bl3x.vbw 4번).
    ///
    /// 명령과 같은 자(`cmd::wiki::listed_json`·`page_json`)로, 모든 갈래가 서는 위키를 지어 견준다 — 읽은 페이지
    /// (id·링크·충돌), 못 읽은 세 까닭(`too_large`·`refused`·`failed`), 디렉터리 거절 넷(`no_dir`·`outside`·
    /// `not_a_dir`·`failed`), 그리고 `show` 의 한 페이지.
    ///
    /// - 스킬이 대는 키와 `kind` 값은 모두 출력에 선다 — 출력에 없는 것을 가르치면 붉어진다
    /// - 출력의 키와 `kind` 값은 모두 스킬이 대거나 [`WIKI_UNTAUGHT`] 에 든다 — 명령이 더한 것을 스킬이 모르면 붉어진다
    /// - 홈 페이지(`wiki::HOMES`)도 스킬이 이름으로 댄다
    #[cfg(unix)]
    #[test]
    fn the_wiki_skill_teaches_the_keys_the_wiki_prints() {
        use crate::wiki::{DirTrouble, HOMES, TOO_LARGE};
        use std::collections::BTreeSet;
        let s = crate::scratch::Scratch::new("guide-wiki-keys");
        let away = crate::scratch::Scratch::new("guide-wiki-keys-away");
        let docs = s.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::write(docs.join("README.md"), "# Home\n\n[a](a.md#a) [gone](gone.md) moai-ab12 moai-zz99\n").unwrap();
        std::fs::write(docs.join("a.md"), "# A\n\n<<<<<<< HEAD\nx\n=======\ny\n>>>>>>> b\n").unwrap();
        std::fs::write(docs.join("big.md"), "x".repeat(TOO_LARGE as usize + 1)).unwrap();
        std::fs::write(docs.join("latin1.md"), b"caf\xe9\n").unwrap();
        std::fs::write(away.path().join("out.md"), "# Out\n").unwrap();
        std::os::unix::fs::symlink(away.path().join("out.md"), docs.join("out.md")).unwrap();
        std::fs::write(s.path().join("file"), "").unwrap();
        // 걷기가 건너뛰는 자리 — 디렉터리 링크와 UTF-8 이 아닌 이름. 못 연 디렉터리는 아래에서 갈래로 짓는다.
        std::os::unix::fs::symlink(away.path(), docs.join("away")).unwrap();
        let latin = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"caf\xe9.md");
        // macOS 의 APFS 는 UTF-8 이 아닌 이름을 만들지 못하게 한다(EILSEQ) — 그 기계에서는 그 갈래를 아래의
        // `failed`·`unreadable` 처럼 지어 넣는다(moai-xpa8.q9x). 다른 까닭의 실패는 그대로 붉힌다.
        let latin_refused = match std::fs::write(docs.join(latin), "# Name\n") {
            Ok(()) => false,
            Err(e) if e.raw_os_error() == Some(libc::EILSEQ) => true,
            Err(e) => panic!("UTF-8 이 아닌 이름을 못 만들었다 — {e}"),
        };

        let lang = crate::i18n::Lang::En;
        let known = |id: &str| id == "moai-ab12";
        let read = crate::wiki::load(s.path(), "docs", "moai", &known);
        let mut printed = crate::cmd::wiki::listed_json(lang, s.path(), "docs", &read, &Default::default()).unwrap();
        let loaded = read.unwrap();
        // 교훈이 선 이슈 하나 — `seen` 안쪽의 `at`·`by` 가 출력에 서야 스킬이 그것을 대도 붉지 않다. 꼴은 바이너리가 내는
        // 그대로다: `at` 은 저널의 도장, 사람은 이름과 메일로 갈라 든다.
        let seen = [crate::wiki::seen::Seen {
            id: "moai-ab12".into(),
            title: "t".into(),
            at: "2026-10-25T12:00:00Z".into(),
            by: "A".into(),
            by_email: Some("a@b.c".into()),
            open: true,
        }];
        printed.extend(crate::cmd::wiki::page_json(lang, &loaded, loaded.find("README").unwrap(), &seen).unwrap());
        for raw in ["missing", "/etc", "file"] {
            let read = crate::wiki::load(s.path(), raw, "moai", &known);
            assert!(read.is_err(), "{raw} 가 디렉터리 거절이 아니다");
            printed.extend(crate::cmd::wiki::listed_json(lang, s.path(), raw, &read, &Default::default()).unwrap());
        }
        // 디렉터리를 못 연 `failed` 는 픽스처로 못 세운다(권한은 root 에서 안 먹는다) — 갈래로 지어 넣는다.
        let failed = Err(DirTrouble::Failed("permission denied".into()));
        printed.extend(crate::cmd::wiki::listed_json(lang, s.path(), "docs", &failed, &Default::default()).unwrap());
        let unreadable = crate::wiki::Skipped {
            path: "docs/locked".into(),
            why: crate::wiki::Skip::Unreadable("permission denied".into()),
        };
        let mut skipped = vec![unreadable];
        if latin_refused {
            skipped.push(crate::wiki::Skipped { path: "docs/caf?.md".into(), why: crate::wiki::Skip::NotUtf8 });
        }
        let walked = crate::wiki::Wiki { pages: Vec::new(), skipped };
        printed
            .extend(crate::cmd::wiki::listed_json(lang, s.path(), "docs", &Ok(walked), &Default::default()).unwrap());

        // 출력에 선 키와 `kind` 값을 모은다.
        fn gather(v: &serde_json::Value, keys: &mut BTreeSet<String>, kinds: &mut BTreeSet<String>) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, v) in m {
                        keys.insert(k.clone());
                        if let ("kind", Some(kind)) = (k.as_str(), v.as_str()) {
                            kinds.insert(kind.to_string());
                        }
                        gather(v, keys, kinds);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|v| gather(v, keys, kinds)),
                _ => {}
            }
        }
        let (mut keys, mut kinds) = (BTreeSet::new(), BTreeSet::new());
        for line in &printed {
            gather(&serde_json::from_str(line).unwrap(), &mut keys, &mut kinds);
        }
        let want_kinds =
            ["too_large", "refused", "failed", "no_dir", "outside", "not_a_dir", "dir_link", "not_utf8", "unreadable"];
        assert_eq!(kinds, want_kinds.iter().map(|k| k.to_string()).collect(), "픽스처가 갈래를 다 안 세웠다");

        for key in WIKI_KEYS {
            assert!(
                keys.contains(*key) || kinds.contains(*key),
                "스킬이 대는 `{key}` 를 `moai wiki --json` 이 안 낸다"
            );
        }
        for key in keys.iter().chain(&kinds) {
            assert!(
                WIKI_KEYS.contains(&key.as_str()) || WIKI_UNTAUGHT.contains(&key.as_str()),
                "`moai wiki --json` 이 내는 `{key}` 를 스킬이 안 댄다 — `guide::wiki` 에 적고 WIKI_KEYS 에 더하거나, \
                 일부러 안 대면 WIKI_UNTAUGHT 에 둔다"
            );
        }
        for home in HOMES {
            assert!(wiki().contains(&format!("`{home}.md`")), "스킬이 홈 페이지 `{home}.md` 를 안 댄다");
        }
        // 사람 화면이 대는 것만 가르친다 — 목록은 슬러그와 제목이고 경로는 `--json` 에만 선다.
        let drawn = crate::view::wiki::list(lang, "docs", &loaded, &Default::default()).join("\n");
        assert!(!drawn.contains("docs/README.md"), "사람 목록에 경로가 섰다 — 스킬의 `moai wiki ls` 줄을 고친다");
        assert!(wiki().contains("moai wiki ls                           the pages: slug and title"));
    }

    #[test]
    fn the_wiki_skill_names_the_wiki_commands() {
        let wiki = wiki();
        for cmd in ["moai wiki ls", "moai wiki ls --json", "moai wiki show <slug>"] {
            assert!(wiki.contains(cmd), "위키 스킬이 `{cmd}` 를 안 가르친다");
        }
        for key in WIKI_KEYS {
            assert!(wiki.contains(&format!("`{key}`")), "위키 스킬이 `{key}` 키를 안 댄다");
        }
        // 브리프 7-4 와 같은 커밋 줄·같은 물음이다 — 따로 적으면 한쪽만 고쳐진다.
        assert!(wiki.contains(&indent(WIKI_COMMIT, "       ")), "위키 스킬의 커밋 줄이 브리프와 갈라졌다");
        assert!(wiki.contains(CHANGED_USE), "위키 스킬의 물음이 브리프와 갈라졌다");
        // **새 페이지를 git 에 먼저 알린다**(리뷰 moai-bl3x.vbw 1번). 경로를 준 `git commit` 은 git 이 모르는
        // 파일을 말없이 빼서, 새 페이지가 머지에 안 실린다 — `add` 를 걷으면 여기서 붉어진다.
        let (add, commit) = WIKI_COMMIT.split_once('\n').expect("커밋 줄이 한 줄로 줄었다");
        assert_eq!(add, "git add -- <wiki dir>", "새 페이지를 담는 `add` 가 커밋 앞에 없다");
        assert!(commit.starts_with("git commit ") && commit.ends_with(" -- <wiki dir>"), "{commit}");
        // 훑기는 이 브랜치가 닿는 태그만 보는 `git describe` 로 지난 릴리스를 찾지 않는다 — 릴리스를 다른
        // 가지(`main`)에 다는 저장소에서 한참 옛 태그를 짚는다(리뷰 moai-bl3x.vbw 2번).
        assert!(wiki.contains("git tag --sort=-creatordate"), "훑기가 지난 릴리스를 태그 날짜로 안 찾는다");
        // 훑기는 에픽 밖에서 닫힌 이슈도 본다 — 에픽만 돌면 이슈 하나로 끝난 쓰임의 변화가 빠진다.
        assert!(wiki.contains("moai show --type issue -e none --done"), "훑기가 에픽 밖 이슈를 안 본다");
        // 모든 저장소에 심긴다 — 에픽이 건드린 명령은 그 저장소의 것이지 moai 의 것이 아니다.
        assert!(!wiki.contains("moai <command> --help"), "위키 스킬이 남의 저장소에 moai 의 도움말을 읽힌다");
        // **생성 페이지를 알아보는 낱말은 이 저장소의 생성 페이지가 실제로 쓰는 낱말이다.** 스킬은 첫
        // 문단의 그 말로 "손대지 말 페이지" 를 가르는데, 생성기의 머리글이 바뀌면 스킬을 따른 창이
        // `docs/cli.md` 를 손으로 고친다 — 다음 생성이 그것을 말없이 덮는다.
        let cli = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/cli.md"))
            .expect("docs/cli.md 를 못 읽는다");
        let lead = cli.split("\n\n").find(|p| !p.starts_with('#')).expect("docs/cli.md 에 첫 문단이 없다");
        for word in ["Generated from", "Do not edit by hand"] {
            assert!(wiki.contains(word), "위키 스킬이 생성 페이지를 `{word}` 로 안 가른다");
            assert!(lead.contains(word), "docs/cli.md 의 첫 문단이 스킬이 찾는 `{word}` 를 잃었다 — {lead}");
        }
        // 아무것도 막지 않는다 — "하지 않는 것" 의 첫 줄이 게이트다.
        let not = &wiki[wiki.find("## What this skill does not do").expect("하지 않는 것 절이 없다")..];
        assert!(not.contains("**No gate.**"), "위키 스킬이 게이트를 안 걷는다");
    }

    /// **교훈을 쓰고 읽는 걸음이 글에 선다**(moai-4s5n.svp). 명령(`moai wiki learn`)이 서도 에이전트가 읽는 글에 없으면
    /// 고리가 안 돈다. 안 쓰는 것의 목록은 에픽 본문(moai-4s5n)의 것이고, 발동어는 늘 켜진 비용이라 셋뿐이다.
    #[test]
    fn the_wiki_skill_teaches_lessons() {
        let wiki = wiki();
        let lessons = &wiki[wiki.find("## Lessons").expect("교훈 절이 없다")
            ..wiki.find("## When a person asks you to sweep").unwrap()];
        for (piece, why) in [
            ("a review finding was one a single rule would have stopped", "언제 쓰는가: 리뷰 지적"),
            ("a person corrected you", "언제 쓰는가: 사람의 고침"),
            ("the same hook refusal caught you twice", "언제 쓰는가: 두 번 걸린 거절"),
            ("a premise that was wrong", "언제 쓰는가: 틀린 전제"),
            ("moai wiki search '<a word of the mistake>'", "먼저 찾는다"),
            ("moai note <id> 'Lesson: lessons/<slug>'", "되풀이는 노트로"),
            ("moai wiki learn", "새로 쓰는 명령"),
            ("## Do this instead", "핵심 절"),
            ("same `docs(wiki):` commit", "에픽 끝 위키 커밋에 태운다"),
            ("**Do not write**", "안 쓰는 것의 목록"),
            ("the machine's", "기계 탓"),
            ("this tool does not work", "부정 단정"),
            ("transient error that a retry cleared", "재시도로 풀린 오류"),
            ("one PR or one error string", "한 PR 에 묶인 서사"),
            ("logs or code pasted whole", "로그·코드 통째"),
            ("CLAUDE.md, AGENTS or the wiki already say", "이미 말하는 것"),
            (crate::wiki::learn::SLUG_RULE, "슬러그의 자"),
        ] {
            assert!(lessons.contains(piece), "교훈 절에 {why} 가 없다 — {piece}");
        }
        // 거두기: 훑기의 한 걸음이 `seen_count` 로 겹침·막힘·세 번 넘게 선 것을 가르고, 올리는 것은 사람이 정한다.
        let sweep =
            &wiki[wiki.find("## When a person asks you to sweep").unwrap()..wiki.find("## A new page").unwrap()];
        for piece in ["`seen_count`", "merge two lessons", "the code now prevents", "over three", "**Ask the person**"]
        {
            assert!(sweep.contains(piece), "훑기가 교훈을 거두지 않는다 — {piece}");
        }
        assert!(sweep.contains("CLAUDE.md, in the AGENTS block, a hook or a test"), "올릴 자리 넷을 안 댄다");
    }

    /// **발동어는 늘어난 셋뿐이다** — 설명은 세션마다 읽히는 비용이라(moai-4s5n.svp) 넷째를 더하려면 이 시험부터 고친다.
    #[test]
    fn the_wiki_skill_adds_exactly_three_lesson_triggers() {
        let head = wiki().lines().find(|l| l.starts_with("description: ")).unwrap().to_string();
        for trigger in ["record a lesson", "교훈 남겨", "실수 기록"] {
            assert!(head.contains(trigger), "위키 스킬의 발동어에서 {trigger} 가 빠졌다");
        }
        let quoted = head.matches('"').count() / 2;
        assert_eq!(quoted, 7 + 3, "발동어가 열 개가 아니다 — 늘리지 않는다\n{head}");
    }

    /// 닫기 안내와 일꾼 브리프, 리뷰를 닫는 걸음이 같은 물음을 한 번씩 싣는다 — 그리고 아무것도 막지 않는다.
    #[test]
    fn the_lesson_question_stands_in_closing_the_brief_and_the_review_close() {
        assert!(agents().contains("moai wiki learn"), "AGENTS 닫기가 교훈을 안 댄다");
        assert!(CLOSING.contains("`moai wiki search"), "닫기가 먼저 찾으라고 안 한다");
        let brief = worker();
        let step = &brief[step_at(&brief, "7-4")..step_at(&brief, "8")];
        assert!(step.contains("a finding of this epic's review is one a single rule would have stopped"), "{step}");
        assert!(step.contains("Lessons in `moai-wiki`") && step.contains("same commit"), "{step}");
        assert!(brief[step_at(&brief, "12")..].contains("`Lessons:`"), "보고가 교훈 토막을 안 싣는다");
        let steps = close_steps("t-r", "moai");
        let lines: Vec<&str> = steps.lines().collect();
        assert!(lines[lines.len() - 2].contains("Could one rule have stopped any finding above?"), "{steps}");
        // 닫는 줄이 마지막이고, 원문 노트와 판단 노트를 가르는 걸음은 그대로다.
        assert!(lines.last().unwrap().trim_start().starts_with("moai mv t-r done -m"), "{steps}");
        assert!(lines[0].contains("moai note t-r -b -"), "{steps}");
    }

    /// **에픽 끝의 위키 걸음(7-4)은 짧게 두고 본문은 스킬로 보낸다**(moai-bl3x, 사용자 결정 2026-10-04).
    /// 브리프는 일꾼이 매 바퀴 통째로 읽는 글이라, 위키 쓰는 법을 여기 펴면 그 값을 일꾼마다 낸다.
    /// 7-3 의 CHANGELOG 와 같은 까닭으로 워크트리에서 머지 전에 커밋하고, 아무것도 막지 않는다.
    #[test]
    fn the_brief_sends_the_wiki_step_to_the_skill() {
        let brief = worker();
        let changelog = step_at(&brief, "7-3");
        let (at, end) = (step_at(&brief, "7-4"), step_at(&brief, "8"));
        assert!(changelog < at, "7-4 가 7-3 앞에 섰다");
        let step = &brief[at..end];
        let wiki = wiki();
        let name = wiki.lines().find_map(|l| l.strip_prefix("name: ")).expect("위키 스킬에 이름이 없다");
        for (piece, why) in [
            (format!("`{name}` skill"), "심는 스킬의 이름으로 안 보낸다"),
            ("`moai wiki ls`".to_string(), "위키가 있는지 무엇으로 아는지 안 적었다"),
            (CHANGED_USE.to_string(), "스킬과 같은 물음을 안 묻는다"),
            (indent(WIKI_COMMIT, "    "), "고친 페이지를 담을 커밋 줄이 없다"),
            ("in the worktree, before the merge".to_string(), "워크트리에서 머지 전에 쓰라는 말이 없다"),
            ("write nothing".to_string(), "쓰임이 안 바뀐 에픽은 안 쓴다는 말이 없다"),
            ("**Nothing checks this**".to_string(), "게이트가 아니라는 말이 없다"),
        ] {
            assert!(step.contains(&piece), "{why} — {piece}");
        }
        // 본문은 스킬에 있다 — 틀·훑기·하지 않는 것이 브리프로 새어 나오면 걸음이 자란다.
        // 빈 줄은 세지 않는다 — 마크다운의 코드 블록과 걸음을 가르는 자리다(moai-bkn4.9no).
        let grown = step.lines().filter(|l| !l.trim().is_empty()).count();
        assert!(grown <= 8, "7-4 가 {grown}줄로 자랐다 — 본문은 스킬에 둔다\n{step}");
        // 닫기보다 앞이다 — 멤버가 닫히면 그 창은 규칙 2 로 저장소를 못 고친다.
        assert!(end < step_at(&brief, "10"), "위키를 닫은 뒤에 본다");
        // 보고(12)가 고친 페이지를 댄다 — 감독은 위키를 따로 안 본다.
        assert!(
            brief[step_at(&brief, "12")..].contains("the wiki pages 7-4 changed — or that it changed none"),
            "보고가 7-4 가 고친 위키 페이지를 안 댄다"
        );
    }

    /// **혼자 펼치는 세션도 마일스톤을 달고 본문을 옮긴다**(moai-fww7).
    ///
    /// 마일스톤 걸음은 감독 길에만 있었다(moai-6qgz) — 감독 없이 혼자 펼치는 세션이 읽는 글에는
    /// 없어, 도는 마일스톤 밖에 에픽이 그대로 서고 그 멤버를 집는 순간 "안의 것이 먼저다" 가
    /// 깨진다. 다는 줄은 일꾼 브리프 1 과 같은 [`MILESTONE_ATTACH`] 에서 나오므로, 한쪽만
    /// 고치면 여기서 붉어진다.
    ///
    /// 본문 걸음은 어느 글에도 없었다. 2026-09-22 에 한 번에 펼친 에픽 셋이 모두 0자로 섰고,
    /// `moai show <에픽>` 이 왜 이것들이 한 묶음인지를 못 냈다.
    ///
    /// **2026-09-23 부터 그 둘은 도구가 데려간다**(moai-07v1) — 손으로 치던 두 걸음이 빠졌으니
    /// 이 글도 무엇이 저절로 서고 무엇이 손에 남는지를 말해야 한다. 그 줄은 여전히
    /// [`MILESTONE_ATTACH`] 하나에서 나온다.
    ///
    /// **손에 남는 자리를 "마일스톤을 안 들었을 때" 로 적어 둔 것은 틀렸다**(리뷰). `promote` 는
    /// 그 생각이 **선 자리**를 그것이 무엇이든 데려가므로, 이미 끝난 릴리스에 담아 둔 생각을
    /// 펼치면 그 id 가 그대로 새 에픽에 서고 `ready` 가 그 에픽을 곧바로 감춘다 — 그런데 글은
    /// "든 것이 있으니 할 일 없다" 로 읽혔다. 가르는 것은 **도는 것과 같은가** 다.
    ///
    /// **데려가는 값은 적힌 필드가 아니다**(2026-09-23 사용자 결정) — `moai show --milestone` 이
    /// 그 생각을 내주는 자리고, 죽은 릴리스면 한 줄 알린다. 글이 "제 필드" 라고 말하면 에픽에
    /// 담긴 생각을 펼친 쪽이 왜 릴리스가 따라왔는지를 못 읽는다.
    ///
    /// **2026-09-25 에 손에 남는 일이 뒤집혔다**(moai-pdlp, 리뷰 moai-pdlp.4ox 1번). 도는 릴리스를
    /// 제 손으로 다는 것이 그때까지 이 절의 답이었는데, 사용자가 들이는 것을 사람만 하기로 정했다.
    /// 그래서 남는 일은 둘로 갈린다 — **딴 릴리스면 그대로 두고 말하고**, 죽은 릴리스는 스스로
    /// 걷는다(아무도 여기서 고른 값이 아니고, 그대로 두면 새 에픽을 감춘다). 이 절이 안 바뀌면
    /// AGENTS 블록 한 파일 안에서 앞 절이 뒤 절을 뒤집고, 읽는 차례상 앞 절이 이긴다.
    #[test]
    fn unfolding_alone_carries_the_body_and_the_release_it_stood_in() {
        let backlog = backlog();
        for (piece, why) in [
            (MILESTONE_ATTACH, "사람이 들일 때 치는 줄이 없다"),
            (MILESTONE_FROM, "헛 id 를 못 가르니 어디서 베끼는지 대야 한다"),
            ("`dangling_milestone`", "틀린 id 가 언제 드러나는지 안 적었다"),
            ("milestone and body go onto the new epic", "도구가 데려간다는 말이 없다"),
            ("When the plan has one member", "단일 멤버 본문을 설명한다"),
            ("`-e <epic>`) carries no milestone or deadline", "선 에픽의 소속과 기한을 설명한다"),
            (
                "not the release that is running, leave it where it stands",
                "든 것이 딴 릴리스일 때 그대로 두라는 말이 없다",
            ),
            ("**A dead one you do clear yourself**", "죽은 릴리스를 스스로 걷는다는 말이 없다"),
            ("`moai show --milestone` stands the backlog", "데려가는 값이 적힌 필드로 읽힌다"),
            ("A dead release is said", "죽은 릴리스를 알린다는 말이 없다"),
        ] {
            assert!(backlog.contains(piece), "{why} — {piece}");
        }
        // **심는 두 표면이 같은 글을 받는다** — 한쪽만 고치면 그 글을 읽은 세션만 걸음을 안다.
        let (agents, reference) = (agents(), reference());
        assert!(agents.contains("Backlog promotion"), "AGENTS block lacks backlog pointer");
        assert!(reference.contains(&backlog), "참고 문서의 backlog 절이 갈라졌다");
    }

    /// **일꾼이 창을 비워도 되는 때를 알린다**(moai-gu5g, 2026-09-15 사용자 결정).
    ///
    /// 맥락은 대화가 아니라 트래커에 산다 — 이슈 본문·노트·리뷰 원문·커밋 메시지. 머지가 들고
    /// 보고가 나간 자리에서는 지워도 잃을 것이 없다. **반대도 함께 말한다**: 리뷰가 도는 중·
    /// 충돌을 푸는 중·사람의 답을 기다리는 중에 지우면 아직 트래커에 안 옮긴 것이 사라진다.
    #[test]
    fn the_brief_says_when_the_pane_can_be_cleared() {
        let brief = worker();
        // **보고 뒤다** — 보고 전에 지우면 보고에 담을 것이 대화에만 있던 채로 사라진다.
        let report = brief.find("`SendMessage(to: <supervisor>, message: …)`").expect("보고 걸음이 없다");
        let at = report + brief[report..].find("(`/clear`)").expect("창을 비워도 되는 때를 안 알린다");
        // **남긴 줄은 담은 뒤에 비운다.** 에픽의 트래커 커밋은 11 의 한 번뿐이라(moai-p8e9) 이어받을
        // 줄도 그 커밋에 함께 든다 — 거기서 빠지면 그 에픽의 트래커가 이력에 안 남는다. 그 줄(11)은 보고 앞이다 —
        // 보고가 마지막이라 감독은 보고를 받으면 노트가 섰다고 읽는다.
        let note = &brief[step_at(&brief, "11")..step_at(&brief, "12")];
        assert!(note.contains("'Next: …'") && note.contains("a commit with a path"), "보고 앞에 남긴 줄을 안 담는다");
        // **까닭과 반대를 갈라 찾는다** — 둘이 서로의 낱말(`트래커`·`리뷰`)을 품어, 한 덩어리로
        // 찾던 판은 어느 한쪽을 지워도 초록이었다.
        let (reason, against) =
            brief[report..at].split_once("Say the opposite").expect("지우지 말 때를 같은 줄에서 안 말한다");
        assert!(reason.contains("lives in the tracker"), "왜 지워도 되는지가 없다");
        for (piece, missing) in [
            ("a review is running", "리뷰가 도는 중에는 지우지 말라는 말이 없다"),
            ("conflict", "머지 충돌을 푸는 중을 안 가린다"),
            ("waiting on a person", "답을 기다리는 중을 안 가린다"),
            // 감독은 보고를 확인하면 다음 메시지를 보낸다 — 그 뒤의 비우기는 그 메시지를 지운다.
            ("next message", "감독의 다음 메시지가 온 뒤에는 지우지 말라는 말이 없다"),
        ] {
            assert!(against.contains(piece), "{missing}");
        }
        // **보고 뒤에는 턴을 끝낸다**(moai-obxm) — 기다리는 고리가 없고, 다음 메시지가 창을 깨운다. 비우기는 사람의
        // 몫이라 감독이 창을 비운다는 말도 없다.
        assert!(brief[at..].contains("Then end the turn"), "보고 뒤에 턴을 끝내라는 말이 없다");
        assert!(!brief.contains("wait again") && !brief.contains("After the report"), "일꾼이 아직 기다림 고리를 돈다");
        assert!(!brief.contains("clear this window itself"), "감독이 창을 비운다고 가르친다");
    }

    /// **tmux 시험은 떼어 낸 서버에서만 가르친다**(2026-09-18 사용자 규칙). 스킬이 맨
    /// `tmux new-session -d` 를 가르치던 날, 그 길을 따른 리뷰 서브에이전트가 맨 `kill-server` 로
    /// 사람의 tmux 서버를 통째로 죽였다 — tmux 안에서는 `$TMUX` 가 `TMUX_TMPDIR` 를 이긴다.
    /// 일꾼이 받는 글에 서야 한다: 시험을 실제로 치는 것은 일꾼과 그 리뷰 서브에이전트다.
    ///
    /// **감독의 tmux 는 사람의 서버다**(2026-10-10 사용자 결정, moai-u99i) — 일꾼의 칸을 비우고 붙이고 여는 것이 일이라
    /// 떼어 낸 서버로는 할 수 없다. 그래서 그 명령은 감독 글이 아니라 `moai-tmux` 에만 서고, 감독 글은 여전히 기본 서버의
    /// tmux 명령을 하나도 안 든다. `moai-tmux` 에는 제 금이 선다 — 아래 `the_tmux_skill_touches_only_named_panes`.
    #[test]
    fn tmux_tests_are_taught_on_a_separate_server() {
        let (supervise, brief) = (supervise(), worker());
        // 감독 스킬은 걸음을 안 품는다(moai-snyk) — 두 글을 따로 잰다. 품던 판은 통째로 재면 브리프의 같은
        // 줄이 감독 쪽에서 빠진 자리를 메웠다.
        assert!(!supervise.contains(&brief), "감독 스킬이 일꾼의 걸음을 품는다");
        // 감독 글은 tmux 명령을 안 든다 — 칸을 만지는 걸음은 `moai-tmux` 에 있다(moai-u99i). 시험하는 것은 일꾼이라 규칙은 일꾼 글에 선다.
        assert!(brief.contains("env -u TMUX tmux -L"), "일꾼 걸음: 떼어 낸 서버로 시험하라는 말이 없다");
        assert!(brief.contains("without `-L`/`-S`"), "일꾼 걸음: 맨 kill-server 를 막는 말이 없다");
        // cmux 의 shim 아래에서는 `-L` 이 버려진다 — 진짜 tmux 의 절대 경로로 부르라는 줄이 선다(moai-e7vm.83t).
        assert!(brief.contains(TMUX_OWN_REAL) && brief.contains("shim"), "일꾼 걸음: cmux shim 아래의 길이 없다");
        let rules = rules();
        assert!(
            rules.contains(TMUX_OWN_REAL) && rules.contains(crate::skill::CMUX_STAND_IN),
            "규칙 4 의 글: cmux shim 아래의 길이 없다"
        );
        assert!(brief.contains("TMUX_TMPDIR"), "일꾼 걸음: TMUX_TMPDIR 로 안 갇힌다는 말이 없다");
        // 속에서 `tmux` 를 부르는 스크립트에는 손으로 `-L` 을 못 준다 — 그것을 시험하는
        // 일꾼에게도 가둘 길이 있어야 하고, 그 감싸개가 PATH 로 제 자신을 부르면 끝나지 않는다.
        assert!(
            brief.contains("wrapper") && brief.contains("absolute path"),
            "일꾼 걸음: 스크립트를 떼어 낸 서버에 돌릴 길이 없다"
        );
        assert!(
            brief.contains("**Give a review subagent these words too**"),
            "리뷰 서브에이전트가 tmux 규칙을 못 받는다"
        );
        // 시험용 판에 닿는 명령은 모두 떼어 낸 서버에 선다 — 셸 줄의 낱말 `tmux` 와 `` `tmux …` ``
        // 로 적은 글을 함께 본다. 줄 머리로 가르지 않는다: 서버를 죽인 한 줄이
        // `TMUX_TMPDIR=… tmux kill-server` 였다. 맨 명령을 **하지 말라고** 적은 줄(`없는`·`맨 `)만
        // 뺀다. 본 기능의 `tmux("send-keys", …)` 는 낱말이 `tmux` 가 아니라 안 걸린다 — 실제 일꾼
        // 판을 비우는 그쪽은 기본 서버가 맞다.
        const SERVER: [&str; 7] = [
            "new-session",
            "kill-server",
            "kill-session",
            "send-keys",
            "capture-pane",
            "display-message",
            "list-clients",
        ];
        let isolated = |cmd: &str| {
            let words: Vec<&str> = cmd.split_whitespace().collect();
            words.iter().enumerate().filter(|(_, w)| **w == "tmux").all(|(t, _)| {
                // `-L`/`-S` 는 하위 명령 **앞**에 서야 서버를 고른다 — 뒤에 서면 그 명령의 깃발이다.
                words[t..]
                    .iter()
                    .position(|w| SERVER.contains(w))
                    .is_none_or(|sub| words[t..t + sub].iter().any(|w| w.starts_with("-L") || w.starts_with("-S")))
            })
        };
        for line in supervise.lines().chain(worker().lines().collect::<Vec<_>>()) {
            let spans = line.split('`').skip(1).step_by(2);
            for cmd in std::iter::once(line).chain(spans) {
                // 맨 명령을 **하지 말라고** 적은 줄만 뺀다 — 영어 글에서 그 자리를 대는 낱말 셋이다.
                let warned = line.contains("Never use") || line.contains("A bare") || line.contains("a bare");
                assert!(isolated(cmd) || warned, "기본 서버를 쓰는 tmux 를 가르친다 — {}", line.trim());
            }
        }
        assert!(!supervise.contains("isolation with `tmux new-session -d`"), "맨 new-session 을 격리라고 가르친다");
    }

    #[test]
    fn reclaimed_work_says_it_lost_the_earlier_share() {
        // **거둔 일의 노트는 앞 세션 몫을 모른다고 말한다**(2026-09-18 사용자 결정). 일한 모델은
        // 닫을 때만 적어(결정 4), 앞 세션이 하다 죽은 멤버를 거둔 창이 닫으면 통째로 제 몫이 된다.
        // 집을 때도 적게 넓히지 않고, 통계가 그 줄을 가를 수 있게 까닭에 표시만 한다. 그 걸음은 일꾼
        // 글의 한 절이고, 감독의 메시지는 첫 줄로 그 절을 이름 짓는다(moai-snyk).
        let (supervise, work) = (supervise(), worker_branches());
        let title = "Carrying on stalled work";
        assert!(supervise.contains(&format!("from \"{title}\"")), "거둔 일의 메시지가 일꾼 글의 그 절을 안 댄다");
        let at = work.find(&format!("## {title}")).expect("거둔 일의 절이 없다");
        let end = work[at + 3..].find("\n## ").map_or(work.len(), |n| at + 3 + n);
        assert!(
            work[at..end].contains("the previous\n  session's share is unknown"),
            "거둔 일의 노트가 앞 세션 몫을 삼킨다"
        );
    }

    /// **일꾼이 마지막 자이고, 일한 모델은 닫을 때 남는다**(moai-lzfq, 2026-09-15 사용자 결정).
    ///
    /// 감독은 코드를 읽기 전에 고르므로 제안일 뿐이다 — 읽어 보니 쓰기 경로면 일꾼이 올린다.
    /// 남기는 자리는 **노트 하나**다: 저널은 상태 계산에 안 읽히고 파생값은 저장하지 않으니
    /// 필드가 아니라 이력으로 남는다(CLAUDE.md 의 되돌리지 않을 결정 둘).
    #[test]
    fn the_worker_may_raise_the_model_and_records_it_when_closing() {
        let brief = worker();
        let work = &brief;
        // **올리는 길이 명령으로 서고, 그 명령을 칠 수 있는 자에게 간다.** "올린다" 만 적으면
        // 일꾼이 무엇을 쳐야 하는지 모른다. 그런데 `/model` 은 사람만 친다 — 에이전트는 붙박이
        // 명령을 못 불러, 제 손으로 치라고 하면 올렸다고 믿고 9-1 에 안 돈 모델을 적는다.
        let raise = work
            .find("the model that pairs with the difficulty you just measured")
            .expect("일꾼이 모델을 올릴 길이 없다");
        // **한 칸씩이 아니다** — 두 칸 어긋난 제안이 가운데 모델에 멈추면 쓰기 경로를 싼 모델이 한다.
        assert!(!work.contains("raise it one step"), "두 칸 어긋난 제안이 한 칸만 오른다");
        // 알리는 글은 **글자로 자른다** — 바이트로 자르면 한글 한가운데서 끊겨, 실패를
        // 알리려던 자리가 제가 먼저 죽는다.
        let shown = work[raise..].chars().take(40).collect::<String>();
        assert!(work[..raise].contains("`/model`"), "무엇으로 올리는지가 없다 — {shown}");
        assert!(
            work[..raise].contains("ask the person watching the window"),
            "`/model` 을 사람에게 청하라는 말이 없다 — {shown}"
        );
        assert!(work.contains(&indent(&model_rule(), "  ")), "메시지의 모델 줄을 읽는 법이 조각에서 안 나온다");
        // **닫는 자리에 선다** — 워크트리를 지운 뒤(맨 `moai` 가 루트를 읽는다), 멤버를 닫기
        // 전. 자리를 바이트 거리로 재던 판은 9-1 이 9 위로 올라가도 초록이었다.
        let removed = brief.find("git worktree remove").expect("워크트리를 지우는 걸음이 없다");
        // 노트의 꼴로 찾는다 — 7 의 `Agent(… model: …)` 도 `model:` 을 든다(moai-9tqo.p1p).
        let note = brief.find("'model: ").expect("일한 모델을 남기는 걸음이 없다");
        let done = brief.find("moai mv <member> done").expect("멤버를 닫는 걸음이 없다");
        assert!(removed < note && note < done, "모델 노트가 워크트리를 지운 뒤·멤버를 닫기 전이 아니다");
        // **남기는 것은 실제로 돈 모델이다.** 메시지의 제안은 감독이 채워 보내 이 줄에도 박혀
        // 오므로, 다르면 고쳐 적으라는 말이 같은 걸음에 서야 한다 — 없으면 제안이 일한 것으로
        // 남는다. 그 까닭이 남을 자리가 이 노트다.
        let step = step_at(&brief, "9-1");
        assert!(brief[step..note].contains("actually ran"), "제안이 아니라 실제로 돈 모델을 남기라는 말이 없다");
        let line = brief[note..].lines().next().unwrap_or_default();
        assert!(line.contains("<why>"), "노트에 까닭 자리가 없다 — {line}");
        // `moai note` 로 남긴다. 9-1 은 8 에서 루트로 돌아오고 9 에서 워크트리를 지운
        // 뒤라 맨 `moai` 가 맞다 — 4-1 의 `-C <root>` 는 워크트리 안에서만 드는 손잡이다.
        let line = brief[..note].lines().last().unwrap_or_default();
        assert!(line.trim().starts_with("moai note "), "노트가 아닌 것으로 남긴다 — {line}");
    }

    /// **가르치는 꼴이 `model::parse_work` 가 읽는 꼴이다**(moai-jo8d). 9-1 이 회사 없는 옛
    /// 꼴을 가르치던 동안 감독 아래의 일은 모두 빈 칸을 적어 `work` 통계가 늘 비었다 — 글과
    /// 파서가 따로 서면 다시 갈린다. 자리를 채워 파서에 넣어, 회사·등급·까닭이 값이 되는지 본다.
    ///
    /// **토큰은 가르치지 않는다**(2026-10-12 사용자 결정, moai-9tqo) — 창이나 에이전트가 보이는 수는 일의 값이
    /// 아니었다. 파서는 옛 줄의 `tokens=` 를 그대로 읽는다(읽기는 관대하게) — 그 줄도 여기서 한 번 잰다.
    #[test]
    fn the_taught_model_line_is_the_one_the_parser_reads() {
        // Codex 는 사람의 결정대로 토큰을 쓰지 않는다(moai-uzhx.65h).
        let codex = worker_codex();
        let line =
            codex.lines().map(str::trim).find(|l| l.starts_with("moai note ") && l.contains("'model: ")).unwrap();
        let said = &line[line.find("'model: ").unwrap() + 1..line.rfind('\'').unwrap()];
        let filled =
            said.replace("<model>", "gpt-6.1-sol").replace("<difficulty>", "high").replace("<why>", "several files");
        let work = crate::model::parse_work(&filled).expect("Codex 의 모델 줄을 못 읽는다");
        assert_eq!(work.provider.as_deref(), Some("openai"));
        assert_eq!(work.tokens, None);
        assert_eq!((work.grade.as_deref(), work.why.as_deref()), (Some("high"), Some("several files")));
        let texts = [("브리프 9-1", worker()), ("AGENTS 블록", agents()), ("스킬 참고 문서", reference())];
        for (whose, text) in &texts {
            let line = text
                .lines()
                .map(str::trim)
                .find(|l| l.starts_with("moai note ") && l.contains("'model: "))
                .unwrap_or_else(|| panic!("{whose} 에 일한 AI 를 남기는 줄이 없다"));
            let said = &line[line.find("'model: ").unwrap() + 1..line.rfind('\'').unwrap()];
            assert!(!said.contains("tokens="), "{whose} 가 아직 토큰을 가르친다 — {said}");
            let filled = said
                .replace("<vendor>", "anthropic")
                .replace("<model>", "opus-5.5")
                .replace("<difficulty>", "high")
                .replace("<grade>", "high")
                .replace("<why>", "write path");
            let w = crate::model::parse_work(&filled)
                .unwrap_or_else(|| panic!("{whose} 의 꼴을 파서가 못 읽는다 — {said}"));
            assert_eq!(w.provider.as_deref(), Some("anthropic"), "{whose} 가 회사를 안 가르친다 — {said}");
            assert_eq!(w.tokens, None, "{whose} 의 꼴에서 토큰이 읽힌다 — {said}");
            assert_eq!((w.grade.as_deref(), w.why.as_deref()), (Some("high"), Some("write path")), "{whose} — {said}");
            // 옛 줄은 그대로 읽힌다 — 토큰을 걷은 것은 가르치는 글이지 이미 적힌 노트가 아니다.
            let old = crate::model::parse_work(&filled.replacen(" (", " tokens=182000 (", 1));
            assert_eq!(old.map(|w| w.tokens), Some(Some(182000)), "{whose} — 옛 줄의 토큰을 못 읽는다");
            assert!(!text.contains("tokens=<count>"), "{whose} 에 토큰 자리가 남았다");
        }
    }

    /// **서브에이전트 일꾼의 길은 한 절과 걸음마다 한 줄이다**(moai-9tqo.p1p, 2026-10-12 사용자 결정).
    ///
    /// 서브에이전트에는 `EnterWorktree`·`ExitWorktree`·`AskUserQuestion`·`/model` 이 없다(moai-9tqo.fxp). 세션 길의
    /// 글만 남으면 서브에이전트 일꾼은 칠 수 없는 도구를 받거나, 사람 없는 자리에서 물음을 기다린다. 그래서 그 넷을
    /// 대신하는 말이 "In a subagent" 절에 한 번 서고, 더 할 말이 있는 걸음마다 **In a subagent** 줄이 선다. 보고는
    /// 노트가 먼저다 — 감독이 다시 섰으면 끝난 알림이 사라지고 노트만 남는다.
    #[test]
    fn a_subagent_worker_has_its_own_line_where_a_session_tool_stands() {
        let brief = worker();
        let at = brief.find("## In a subagent").expect("서브에이전트 절이 없다");
        let section = &brief[at..at + brief[at + 3..].find("\n## ").expect("절의 끝이 없다") + 3];
        for tool in ["`EnterWorktree`", "`ExitWorktree`", "`AskUserQuestion`", "`/model`", "`SubagentHandback`"] {
            assert!(section.contains(tool), "서브에이전트 절이 {tool} 를 다루지 않는다");
        }
        // 워크트리를 겨누는 길은 세션과 함께 쓰는 절에 선다(moai-9js2) — 세션도 이제 들지 않는다.
        assert!(STAY_IN_ROOT.contains("`cd \"<root>/.worktrees/<epic>\" && …`"), "워크트리를 겨누는 길이 없다");
        // 걸음마다 그 줄이 선다 — 걸음이 서브에이전트에서 다르게 돌아가는 자리다.
        let steps = ["1", "2", "3", "4", "4-1", "7", "7-1", "9-1", "10", "11", "12"];
        for pair in steps.windows(2) {
            let (n, next) = (pair[0], pair[1]);
            // 3 은 세션과 서브에이전트가 같은 걸음이 되었다(moai-9js2) — 루트에서 띄우고 들지 않는다.
            if matches!(n, "3" | "4-1" | "7-1" | "11") {
                continue;
            }
            let step = &brief[step_at(&brief, n)..step_at(&brief, next)];
            assert!(step.contains("**In a subagent"), "걸음 {n} 에 서브에이전트의 줄이 없다");
        }
        // 집기 전에 멈춘다 — 집은 줄을 남기고 멈추면 그 줄이 주인 없이 선다. **펼치는 글보다 앞에 선다**(리뷰
        // moai-9tqo.jdi 4번) — 뒤에 서면 펼친 뒤에 멈춰, 다음 일꾼이 이미 펼친 backlog 앞에서 선다.
        let one = &brief[step_at(&brief, "1")..step_at(&brief, "2")];
        assert!(one.contains(RAISE_HEAD) && one.contains("before you unfold"), "1 이 펼치기 전에 재지 않는다");
        let measure = one.find("**In a subagent, measure before you unfold**").unwrap();
        assert!(measure < one.find("If that backlog is already done").unwrap(), "재기가 펼치는 글 뒤에 섰다");
        assert!(
            measure < one.find(MILESTONE_ATTACH).expect("1 에 마일스톤을 다는 줄이 없다"),
            "재기가 펼치는 글 뒤에 섰다"
        );
        // 올리기가 고리를 안 돈다(리뷰 moai-9tqo.jdi 2번) — 같은 `Model:` 을 실어 다시 세우면 새 일꾼도 같은 머리를
        // 돌려준다. 감독은 `Model:`·`Effort:` 를 고쳐 싣는다.
        let wait = &supervise()[supervise().find("**4. Wait.**").unwrap()..supervise().find("**5. Check").unwrap()];
        assert!(wait.contains("`Model:` line naming that model"), "감독이 올린 일꾼에게 옛 `Model:` 을 싣는다");
        let four = &brief[step_at(&brief, "4")..step_at(&brief, "4-1")];
        assert!(four.contains(DECISION_HEAD) && four.contains("`SubagentHandback`"), "4 가 결정을 돌려주지 않는다");
        // 보고 — 노트가 handback 보다 먼저다. 둘째 줄이 실제로 돈 모델이다(감독이 9-1 의 줄을 적는다).
        let twelve = &brief[step_at(&brief, "12")..];
        let sub = &twelve[twelve.find("**In a subagent**").expect("12 에 서브에이전트 줄이 없다")..];
        let note = sub.find("moai note <epic> -b -").expect("서브에이전트의 보고가 노트로 안 남는다");
        let back = sub.find("`SubagentHandback`").expect("서브에이전트가 보고를 돌려주지 않는다");
        assert!(note < back, "노트가 handback 보다 뒤다 — 감독이 다시 서면 보고가 사라진다");
        assert!(sub.contains("`Model ran: anthropic/<your real model name>`"), "보고가 실제로 돈 모델을 안 댄다");
        let check = &supervise()[supervise().find("**5. Check the report").unwrap()..];
        assert!(check.contains("`Model ran:`"), "감독이 보고의 모델 줄로 9-1 을 안 적는다");
        // 9-1 은 서브에이전트가 건너뛴다 — 감독이 적는다.
        let nine = &brief[step_at(&brief, "9-1")..step_at(&brief, "10")];
        assert!(nine.contains("**In a subagent, skip this step**"), "서브에이전트가 제 모델 줄을 적는다");
    }

    #[test]
    fn planning_and_review_scratch_are_scoped_to_the_work() {
        let draft = plan_brief_draft();
        assert!(draft.contains("<plan dir>"));
        let plan = plan();
        assert!(plan.contains("mktemp -d"));
        assert!(plan.contains("<plan dir>/interview.md"));
        let unfold = plan_brief();
        assert!(unfold.contains("<scratchpad>/<backlog id>/"));
        assert!(unfold.contains("<scratchpad>/<epic>/<member>.md"));
        assert!(worker().contains("<scratchpad>/<epic>/angle.md"));
    }

    /// **리뷰는 일꾼의 중첩 서브에이전트로 돈다**(2026-10-12 사용자 결정 5, moai-9tqo.p1p). 일꾼 안에서 부른 리뷰는
    /// 일꾼의 모델을 물려받으니 `review` 역할의 모델로 따로 세운다. 브리프는 fxp 가 잰 꼴을 든다 — `Skill` 은
    /// 백그라운드 포크라 끝난 알림을 기다리고, `--fix` 는 커밋 없이 남기고, 남은 것은 `TaskStop` 으로 멈춘다.
    #[test]
    fn a_subagent_worker_raises_the_review_on_the_review_brief() {
        let (brief, prompt) = (worker(), review_brief());
        let seven = &brief[step_at(&brief, "7")..step_at(&brief, "7-1")];
        let raise = seven.lines().find(|l| l.trim_start().starts_with("Agent(")).expect("7 에 리뷰를 세우는 줄이 없다");
        // 리뷰 이슈를 먼저 집는다(리뷰 moai-9tqo.jdi 1번) — 루트에 선 일꾼이 안 집은 리뷰 줄은 훅에게 옆 워크트리의
        // 것이라, 규칙 3 이 리뷰를 막고 리뷰 줄을 하나 더 세우라고 한다.
        let pick = seven.find("**pick the review issue up**").expect("7 이 리뷰 이슈를 집지 않는다");
        assert!(pick < seven.find(raise).unwrap(), "리뷰 이슈를 집기 전에 리뷰를 세운다");
        assert!(raise.contains("model: <review model>"), "리뷰가 `review` 역할의 모델로 안 선다 — {raise}");
        assert!(
            seven.contains("still this session, not another"),
            "중첩 서브에이전트가 딴 에이전트 프로그램으로 읽힌다"
        );
        let branches = super::worker();
        assert!(branches.contains(&indent(&prompt, "    ")), "일꾼 글에 리뷰 브리프가 없다");
        // 에픽 둘이 같은 scratchpad 에서 돌아도 브리프와 원문이 서로 덮이지 않는다(moai-i26i.p00).
        // 7 의 `Agent(…)` 도 그 파일의 경로를 넘긴다 — 글을 통째로 `prompt` 에 싣던 줄이 남으면 절과 7 이 갈린다.
        assert!(raise.contains(REVIEW_BRIEF_AT), "7 이 에픽별 브리프 파일을 안 넘긴다 — {raise}");
        assert!(!raise.contains("prompt: <the review brief>"), "7 이 브리프를 경로 대신 글로 싣는다 — {raise}");
        let review = section(&branches, "## The review brief");
        for step in [
            "Create `<scratchpad>/<epic>/` first",
            "`<scratchpad>/<epic>/brief.md`",
            "Pass that absolute path to the review subagent",
            "read the whole file before starting",
        ] {
            assert!(review.contains(step), "리뷰 브리프의 에픽별 전달 절차가 없다 — {step}");
        }
        assert!(
            prompt.contains("moai -C \"<root>\" note <review id> -b - < \"<scratchpad>/<epic>/review.md\""),
            "리뷰 원문을 에픽별 파일에서 올리지 않는다"
        );
        for piece in ["Skill(code-review, \"<grade> --fix <root>/.worktrees/<epic>\")", "TaskStop", "background fork"] {
            assert!(prompt.contains(piece), "리뷰 브리프에 {piece} 가 없다");
        }
        assert!(prompt.contains("uncommitted"), "리뷰 브리프가 고침을 커밋하지 말라고 안 한다");
        assert!(prompt.contains("Model ran: anthropic/"), "리뷰 서브에이전트가 제 모델을 안 댄다");
        assert!(prompt.contains(REVIEW_OVER_LIMIT.lines().next().unwrap()), "64KB 를 넘는 원문의 길이 없다");
        assert!(prompt.contains("Five places the review keeps finding"), "다섯 자리를 리뷰에 안 댄다");
        assert!(
            REVIEW_ANGLE.contains("**Five places the review keeps finding.**"),
            "브리프가 가리키는 절 이름이 바뀌었다"
        );
        // 리뷰 이슈의 모델 줄은 일꾼이 적는다 — 리뷰 서브에이전트의 몫은 일꾼의 줄에 안 든다.
        let ten = &brief[step_at(&brief, "10")..step_at(&brief, "11")];
        assert!(ten.contains("moai note <review id> 'model: anthropic/<model it ran>"), "리뷰 이슈에 모델 줄이 없다");
        // 회사는 한 번 선다(리뷰 moai-9tqo.jdi 3번) — `Model ran:` 은 이미 `anthropic/<이름>` 이라, 그대로 옮기면
        // `anthropic/anthropic/…` 가 되어 파서가 못 읽고 통계에서 말없이 빠진다.
        assert!(ten.contains("the name after `anthropic/`"), "리뷰 이슈의 모델 줄에 회사가 두 번 선다");
        let check = supervise();
        let check = &check[check.find("**5. Check the report").unwrap()..];
        assert!(check.contains("the name after `anthropic/`"), "감독의 모델 줄에 회사가 두 번 선다");
        assert!(
            crate::model::parse_work("model: anthropic/anthropic/opus-5.5 (high — x)").is_none(),
            "회사가 두 번 선 줄을 파서가 읽는다 — 위 두 단언이 지키는 것이 사라졌다"
        );
    }

    /// **가르치는 자유 글은 작은따옴표로 싼다**(2026-09-18 사용자 결정). 큰따옴표로 가르친 `-m`·`-b`·
    /// 노트는 채운 글에 백틱이나 `$(…)` 가 들면 bash 가 명령 치환을 해 글이 잘린 채 0 으로 끝난다 —
    /// 이 저장소의 노트는 백틱을 자주 쓴다. 한 표면이라도 큰따옴표로 돌아가면 여기서 붉어진다.
    #[test]
    fn free_text_is_taught_in_single_quotes() {
        let texts = [
            ("AGENTS 블록", agents()),
            ("스킬", skill()),
            ("참고 문서", reference()),
            ("감독", supervise()),
            ("일꾼", worker()),
            ("일꾼 갈래", worker_branches()),
        ];
        for (whose, text) in &texts {
            for line in text.lines().filter(|l| l.contains("moai ")) {
                // 제목 자리도 자유 글이다(moai-1yya) — 이 저장소 제목 1,199개 중 39개에 백틱이 든다.
                for bad in
                    ["-m \"", "-b \"", "moai note <id> \"", "moai note <member> \"", "moai note <epic> \"", "add \""]
                {
                    assert!(!line.contains(bad), "{whose} 가 자유 글을 큰따옴표로 가르친다 — {line}");
                }
            }
        }
        assert!(
            make_review("-e <epic>").contains("-b '<what you are looking for and why>'"),
            "리뷰 줄의 관점이 작은따옴표가 아니다"
        );
        assert!(handoff("t-1").ends_with("'Next: <what comes next>'"), "이어받을 줄이 작은따옴표가 아니다");
    }

    /// **감독 스킬은 모든 저장소에 심긴다.** 이 저장소의 이슈 id 를 적으면 남의 저장소에서는
    /// 아무것도 안 가리키고, 고친 뒤에는 거짓이 된다. 위키 스킬도 모든 저장소에 심긴다.
    ///
    /// 셋째 스킬의 이름 `moai-wiki` 는 id 의 꼴(`moai-` 뒤 네 글자)과 겹친다 — 스킬 이름은 `skill::ever_planted` 로
    /// 거른다. 위키가 거르는 그 자(걷은 `moai-work` 까지 든다, moai-six5.1xz)이고, 스킬 머리의 이름과 갈리면
    /// `the_frontmatter_opens_the_skill` 이 붉어진다.
    #[test]
    fn the_supervisor_names_no_issue_of_this_repo() {
        for (whose, text) in [
            ("감독 스킬", supervise()),
            ("위키 스킬", wiki()),
            ("일꾼 글", worker()),
            ("일꾼 갈래 글", worker_branches()),
        ] {
            let ids: Vec<&str> = text
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .filter(|w| !crate::skill::ever_planted(w))
                .filter(|w| {
                    w.strip_prefix("moai-").is_some_and(|rest| {
                        rest.len() == 4 && rest.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                    })
                })
                .collect();
            assert!(ids.is_empty(), "{whose} 에 이 저장소의 이슈 id 가 섰다 — {ids:?}");
        }
    }
    #[test]
    fn the_supervised_worker_settles_the_three_old_questions() {
        // 2026-09-18 사용자 결정 셋. (1) 보낸 일은 늘 워크트리 (2) 일꾼은 병합 전에 옆 세션을 찾아
        // 알리지 않는다 — 찾을 길이 없는 말은 지킬 수 없다 (3) 펼칠 안을 사람에게 다시 묻지 않는다.
        let (supervise, brief) = (supervise(), worker());
        let head = &supervise[..supervise.find("## One round").expect("한 바퀴가 없다")];
        assert!(head.contains("**Work you send out is always done in a worktree**"), "워크트리 전제가 머리에 없다");
        assert!(!supervise.contains("tell the other worker first"), "일꾼이 찾을 길 없는 옆 세션에 알리라고 한다");
        assert!(!brief.contains("tell the other worker first"), "일꾼이 찾을 길 없는 옆 세션에 알리라고 한다");
        let one = &brief[step_at(&brief, "1")..step_at(&brief, "2")];
        assert!(one.contains("not to show a person"), "맡긴 backlog 를 펼칠 때 사람에게 또 묻는다");
    }

    #[test]
    fn a_file_held_next_door_becomes_a_member_not_an_edit() {
        // **에픽 도중 새로 필요해진 파일을 옆이 쥐었으면 멤버로 남기고 알린다**(2026-09-18 사용자
        // 결정). 감독이 보내기 전에 파일을 재도 도중에 새로 필요해진 파일은 못 잰다 — 그런 일이
        // backlog 로 밖에 나가 에픽이 목적을 못 이룬 채 닫힌 적이 있다. 일정 문제가 범위 결정으로 위장한다.
        let (supervise, brief) = (supervise(), worker());
        assert!(message().contains(BESIDE), "메시지에 옆에서 쥔 파일의 줄이 없다");
        assert!(BESIDE.starts_with("Work running alongside: <other work>"), "옆 일 줄의 머리가 바뀌었다 — {BESIDE}");
        let list = slot_list(&supervise);
        assert!(list.contains("`<other work>`"), "감독이 옆 일을 안 채운다 — {list}");
        let step = &brief[step_at(&brief, "4-3")..step_at(&brief, "5")];
        assert!(step.contains("-e <epic>") && step.contains("Do not defer it"), "옆이 쥔 일이 멤버로 안 남는다");
        let report = step_at(&brief, "12");
        assert!(
            brief[report..].contains("because the work beside you held the file"),
            "보고가 옆이 쥐어 남긴 멤버를 안 댄다"
        );
        assert!(
            supervise.contains("**A member left because the work beside it holds the file**"),
            "감독이 그 멤버를 언제 보낼지 모른다"
        );
        // 4-3 이 남긴 멤버도 아무도 안 했고 에픽을 열어 둔다 — 9-1 이 모델 줄을 적거나 10 이 닫으면
        // 에픽이 목적을 못 이룬 채 닫힌다(7-1 의 멤버와 같은 덫).
        let (noted, closed) = (step_at(&brief, "9-1"), step_at(&brief, "10"));
        assert!(
            brief[noted..closed].contains("first column by 7-1 and 4-3"),
            "9-1 이 4-3 의 멤버에 일한 모델을 남긴다"
        );
        assert!(brief[closed..report].contains("first column by 7-1 and 4-3"), "10 이 4-3 의 멤버를 닫는다");
    }

    #[test]
    fn a_test_claude_on_a_detached_server_is_no_worker() {
        // **떼어 낸 tmux 서버의 시험용 에이전트는 일꾼이 아니다**(2026-09-18 사용자 결정). 루트에서 띄우면
        // `ListAgents` 에 이 저장소의 놀고 있는 세션으로 선다. 감독은 이 저장소의 idle 세션 전부를 일꾼으로 읽으니
        // (moai-obxm) 거르는 것은 이름이다 — 세션 이름은 연 디렉터리에서 오니 시험하는 쪽에 루트 밖에서 띄우라고 하고, 감독은 이름이 저장소의 것이 아닌 줄을 안 센다.
        // 둘 중 하나만 서면 다른 쪽이 샌다.
        let (supervise, brief) = (supervise(), worker());
        // 세션 길에서 찾는다(moai-9tqo.rsl) — 일꾼은 기본이 서브에이전트고, `ListAgents` 로 찾는 것은 세션 길뿐이다.
        let two = supervise.find("**A session.** Call `ListAgents` once").expect("2 의 세션 길이 없다");
        let three = supervise.find("**2-1. ").expect("2-1 이 없다");
        let step = &supervise[two..three];
        assert!(step.contains("Call `ListAgents` once"), "감독이 일꾼을 ListAgents 로 안 찾는다");
        assert!(
            step.contains("belongs to this repository") && step.contains("is not you"),
            "감독이 일꾼을 자리로 안 거른다"
        );
        // `ListAgents` 는 서브에이전트도 늘어놓는다 — 자리만 보면 감독 제 서브에이전트(같은 저장소, idle)가 일꾼으로 서고,
        // 그것에 보낸 메시지는 그 서브에이전트를 되살린다. `ListAgents` 는 자리를 안 보이니(2026-10-07 실제 목록) 이름의 머리로 거른다.
        assert!(step.contains("Not a subagent"), "감독이 서브에이전트를 일꾼으로 센다");
        assert!(
            step.contains("whose name does not start with the root's slug"),
            "이름이 이 저장소의 것이 아닌 줄을 일꾼으로 센다"
        );
        // 이름은 연 디렉터리를 슬러그로 지은 것이다(moai-ybns.451.tf3) — 디렉터리 이름 그대로 견주면 `tvshop_updater`
        // 의 `tvshop-updater-ca` 를 놓친다. 머리가 맞아도 `api` 는 `api-gateway-1c` 를, `moai` 는
        // `moai-web` 이라는 다른 클론의 세션을 잡으니, 머리는 후보일 뿐이고 일꾼이 `Root:` 로 제 저장소인지 확인해 거절한다.
        assert!(step.contains("`tvshop-updater-ca` for `tvshop_updater`"), "감독이 이름을 슬러그로 견주지 않는다");
        assert!(
            step.contains("**A name that does start so is still only a candidate**"),
            "머리가 맞으면 남의 저장소 세션도 일꾼으로 센다"
        );
        assert!(brief.contains("**If `Root:` is not this window's repository**"), "남의 저장소 세션이 받은 일을 한다");
        // 두 거절은 루트로 옮겨 가는 걸음보다 **앞에** 선다(리뷰 moai-iu73.zci) — 뒤에 두면 차례대로 읽은 남의 저장소
        // 세션이 먼저 `cd <Root>` 하고, 그 뒤에는 그 저장소에 서 있어 거절이 영영 안 걸린다.
        let refuse = brief.find("**If this window runs `moai-supervise` itself**").expect("감독의 거절이 없다");
        let go = brief.find("go there first").expect("루트로 옮기는 걸음이 없다");
        assert!(refuse < go, "일꾼이 거절을 묻기 전에 루트로 옮겨 간다");
        assert!(
            brief[..go].contains("**If `Root:` is not this window's repository**"),
            "남의 저장소 세션이 먼저 옮겨 간다"
        );
        // 보고를 기다리는 감독도 idle 이라 일꾼의 자에 다 맞는다(moai-ybns.451.qgx) — 둘째 감독이 그것에 backlog 를
        // 보내고, 둘이 따로 적는 "보낸 일" 이 한 backlog·한 일꾼에 일을 둘 준다. 저장소마다 감독은 하나고, 받은 감독은 거절한다.
        let before = &supervise[..supervise.find("## One round").expect("한 바퀴가 없다")];
        assert!(before.contains("**One supervisor per repository.**"), "감독이 저장소마다 하나라는 말이 없다");
        assert!(step.contains("not a supervisor"), "감독이 다른 감독을 일꾼으로 센다");
        // 받은 감독의 거절은 감독 제 글에도 선다 — 일꾼 걸음에만 두면 그 파일을 안 여는 감독은 그 말을 못 읽는다.
        assert!(before.contains("refuse too:**"), "일을 받은 감독이 제 글에서 거절을 못 읽는다");
        assert!(brief.contains("**If this window runs `moai-supervise` itself**"), "일을 받은 감독이 일꾼 걸음을 탄다");
        // 일꾼은 감독이 이름 대는 걸음 파일의 절대 경로를 읽는다 — 다른 기계의 세션은 그 파일을 못 연다(moai-fim6).
        assert!(step.contains("runs on this machine"), "다른 기계의 세션을 일꾼으로 센다");
        assert!(
            step.contains("`interactive`") && step.contains("not a `bg` session"),
            "사람이 연 세션만 거르지 않는다"
        );
        assert!(step.contains("**A test agent is no worker.**"), "시험용 에이전트를 어떻게 할지 없다");
        assert!(brief.contains("keep its cwd outside the root"), "시험용 에이전트를 루트에서 띄운다");
        // Claude Code 의 속 파일은 문서에 없고 Claude 세션만 든다 — 감독이 다시 그것을 읽으면 다른 벤더의
        // 일꾼이 목록에서 빠진다.
        assert!(
            !supervise.contains(".claude/sessions") && !supervise.contains("sessions/*.json"),
            "감독이 Claude 의 세션 파일을 읽는다"
        );
    }

    #[test]
    fn the_worker_steps_into_the_subproject_of_a_monorepo() {
        // **모노레포의 하위가 루트면 워크트리 안의 같은 하위에서 일한다**(2026-09-18 사용자 결정).
        // 워크트리 꼭대기에 선 일꾼은 `moai` 가 공유 루트의 `.moai` 를 찾아 쓰고, 훅 규칙 2 는
        // `.worktrees/` 아래라 편집을 안 센다(moai-5s9l — 옛 자리 `.claude/` 도 같다).
        let (supervise, brief) = (supervise(), worker());
        assert!(supervise.contains("print(\"subdir\", os.path.relpath(here, top))"), "감독이 하위 경로를 안 낸다");
        assert!(message().contains("Subdir: <subdir>"), "메시지에 하위 경로 자리가 없다");
        let three = &brief[step_at(&brief, "3")..step_at(&brief, "4")];
        // 하위 디렉터리는 드문 갈래라 곁 글에 선다(moai-w25x.mgu) — 3 은 그 절을 이름으로 댄다. **그 절에서 끊는다**
        // (리뷰 moai-w25x.54r) — 끝까지 자르면 뒤의 "Carrying on stalled work" 가 같은 줄을 들어, 이 절에서 줄이 빠져도 푸르다.
        let branches = worker_branches();
        let sub = section(&branches, "## A subdirectory project");
        assert!(
            three.contains("\"A subdirectory project\"") && sub.contains(SUBDIR),
            "일꾼이 워크트리 안의 하위로 안 들어간다"
        );
        // 거둔 일은 3 을 안 지나 4-1 부터 잇는다 — 그 절에도 같은 줄이 서야 이어받은 일꾼이 꼭대기에 안 선다.
        let stalled = &branches[branches.find("## Carrying on stalled work").expect("거둔 일의 절이 없다")..];
        assert!(stalled.contains(SUBDIR), "거둔 일의 일꾼이 워크트리 꼭대기에 선다");
        // 글머리(`- `) 안의 코드 블록이다 — 빈 줄 뒤에 글 칸(2)에서 네 칸 더(moai-bkn4.9no). 빈 줄 없이 들여 쓰면 GitHub 에서
        // 글머리 문단 끝에 `cd` 가 붙는다(리뷰 moai-bkn4.c3d — 브리프만 재는 시험이 이 자리를 못 본다).
        assert!(stalled.contains(&format!("\n\n      {SUBDIR}\n")), "거둔 일의 `cd <subdir>` 가 코드 블록으로 안 선다");
    }

    /// **걸음은 마크다운 목록 규칙을 따른다**(moai-bkn4.9no, 리뷰 moai-snyk.nic). 에이전트는 날 글을 읽어 지장이 없지만,
    /// GitHub 에서는 걸음마다 명령 줄과 잔걸음까지 한 문단으로 뭉쳤다. 다섯을 맨다.
    ///
    /// - 명령 줄은 코드 블록이다 — 빈 줄 뒤에, 그 걸음의 글 칸에서 네 칸 더(`1.`~`9.` 는 7칸, `10.`~`12.` 는 8칸).
    ///   들여 쓴 코드는 문단을 못 끊어, 빈 줄 없이 들여 쓴 줄은 위 문단에 붙는다
    /// - `4-1.` 같은 잔걸음은 빈 줄 뒤에 선다 — 목록 표시가 아니라서 빈 줄이 없으면 위 문단에 붙는다. 목록 밖의 맨 바깥
    ///   문단이라 그 명령 줄은 네 칸이다 — 일곱 칸이면 코드 블록 안에 세 칸이 남는다(리뷰 moai-bkn4.c3d)
    /// - 잔걸음 뒤의 큰 걸음도 빈 줄 뒤다 — `1.` 이 아닌 번호는 문단을 끊고 목록을 열지 못한다
    /// - 이음은 그 걸음의 글 칸에 선다 — `10.` 은 표시가 네 칸이라, 세 칸 이음은 코드 블록 뒤에서 목록 밖으로 떨어진다
    /// - 글 칸 세 칸 더에 서는 것은 걸음 안의 번호 목록(7 의 다섯 자리)의 이음뿐이고, 그 목록 뒤의 문단은 빈 줄 뒤다 —
    ///   빈 줄이 없으면 목록의 마지막 항목에 붙는다. 목록 밖에서 세 칸 더에 선 줄은 명령 줄을 잘못 놓은 것이다
    ///   (`10.`~`12.` 의 일곱 칸은 코드가 아니라 문단이다, 리뷰 moai-bkn4.c3d)
    #[test]
    fn the_worker_steps_follow_the_markdown_list_rules() {
        // 심는 글(`worker`)도 잰다(moai-w0zr 리뷰) — 이 모듈의 `worker()` 는 곁 파일로 덜기 전의 온 글이라, 그것만 재면
        // 곁 파일을 가리키는 줄이 잔걸음 앞뒤의 빈 줄을 먹어도 초록이었다.
        for worker in [super::worker_full(), super::worker()] {
            let brief = numbered_steps(&worker);
            let lead = |l: &str| l.len() - l.trim_start().len();
            let blank = |l: &str| l.trim().is_empty();
            let numbered = |l: &str| {
                l.trim_start()
                    .split_once(". ")
                    .is_some_and(|(m, _)| !m.is_empty() && m.bytes().all(|b| b.is_ascii_digit()))
            };
            // 글 칸과 코드 칸, 바로 앞 걸음이 잔걸음인가, 걸음 안의 번호 목록 속인가, 마지막에 읽은 걸음 표시.
            let (mut text, mut code, mut after_sub, mut nested, mut last) = (3, 7, false, false, "");
            for (before, l) in std::iter::once("").chain(brief.lines()).zip(brief.lines()) {
                if blank(l) {
                    continue;
                }
                let n = lead(l);
                if n == 0 {
                    let mark = l.split_once(". ").map(|(m, _)| m).unwrap_or_default();
                    assert!(
                        !mark.is_empty() && mark.chars().all(|c| c.is_ascii_digit() || c == '-'),
                        "걸음 표시가 아닌 줄이 맨 앞에 서서 위 문단에 붙는다: {l}"
                    );
                    let sub = mark.contains('-');
                    if sub || after_sub {
                        assert!(blank(before), "{mark} 앞에 빈 줄이 없어 위 문단에 붙는다");
                    }
                    (text, code) = if sub { (3, 4) } else { (mark.len() + 2, mark.len() + 6) };
                    (after_sub, nested, last) = (sub, false, mark);
                    continue;
                }
                if n >= code {
                    assert!(blank(before) || lead(before) == code, "명령 줄 앞에 빈 줄이 없어 문단에 붙는다: {l}");
                    assert_eq!(n, code, "명령 줄이 그 걸음의 코드 칸({code})에 안 섰다: {l}");
                    nested = false;
                    continue;
                }
                if n == text + 3 {
                    assert!(nested, "번호 목록 밖에서 글 칸 세 칸 더에 섰다 — 명령 줄이면 코드 칸({code})이다: {l}");
                    continue;
                }
                assert_eq!(n, text, "명령 줄도 이음도 아닌 칸에 섰다: {l}");
                let item = numbered(l);
                if nested && !item {
                    assert!(blank(before), "번호 목록 뒤의 문단 앞에 빈 줄이 없어 목록의 마지막 항목에 붙는다: {l}");
                }
                nested = item;
            }
            assert_eq!(last, "12", "마지막 걸음을 못 읽었다 — `12.` 가 걸음 표시로 안 섰다");
        }
    }

    /// **마일스톤 일은 마일스톤 가지에서 뜨고 거기로 병합한다**(2026-10-08 사용자 결정, moai-nvju). 감독은 루트의
    /// 가지와 일마다의 바탕 가지를 따로 싣고, 병합 확인도 그 바탕 가지를 본다 — 루트의 가지를 보면 릴리스 전의 마일스톤
    /// 병합이 없는 것으로 읽힌다. 일꾼은 그 가지의 워크트리를 세우고, 병합·대조·`branch -d` 를 루트에서 `-C` 로 친다.
    #[test]
    fn milestone_work_merges_on_the_milestone_branch() {
        let (brief, supervise, message) = (worker(), supervise(), message());
        assert!(message.contains("Root branch: <root branch>"), "메시지에 루트의 가지 자리가 없다");
        for piece in [
            "`milestone/<milestone id>`",
            "`.worktrees/milestone-<milestone id>`",
            "`<base branch>` here is the one you sent with that work",
            "even while nothing runs yet and `<milestone>` in 3 says `none`",
        ] {
            assert!(supervise.contains(piece), "감독 글에 마일스톤 가지가 빠졌다 — {piece}");
        }
        assert!(!supervise.contains("Read the base branch once"), "감독이 아직 바탕 가지를 바퀴마다 한 번만 읽는다");
        let section = brief.find("## The milestone branch").expect("일꾼 글에 마일스톤 가지 절이 없다");
        let steps = brief.find("## The steps").expect("일꾼 글에 걸음 절이 없다");
        assert!(section < steps, "마일스톤 가지 절이 걸음 뒤에 섰다");
        for piece in [
            "git worktree add -b milestone/<milestone id> .worktrees/milestone-<milestone id> <root branch>",
            "git worktree add .worktrees/milestone-<milestone id> milestone/<milestone id>",
            "git -C .worktrees/milestone-<milestone id> symbolic-ref -q HEAD",
        ] {
            assert!(brief[section..steps].contains(piece), "마일스톤 가지 절에 빠졌다 — {piece}");
        }
        let merge = step_at(&brief, "8");
        for piece in [
            "git -C .worktrees/milestone-<milestone id> merge --no-ff worktree-<epic>",
            "git -C .worktrees/milestone-<milestone id> branch -d worktree-<epic>",
        ] {
            assert!(brief[merge..].contains(piece), "병합 걸음에 마일스톤 가지가 빠졌다 — {piece}");
        }
        // 루트의 대조는 루트의 가지와 견준다 — 마일스톤 가지는 루트가 설 수 없는 가지다.
        assert!(BRANCH_CHECK.contains("refs/heads/<root branch>"), "루트를 바탕 가지와 견준다");
        assert!(
            brief.contains("**Nor is the branch rebased or squashed when it merges**"),
            "rebase·squash 금지가 없다"
        );
    }

    /// **일꾼에게 싣는 글은 가지 이름을 박지 않는다.** `main` 을 박으면 `develop`·`trunk`
    /// 저장소에서 워크트리 뜨기부터 실패한다. 감독이 읽어 채울 자리와 읽는 한 줄이 선다.
    ///
    /// **낱말로 가른다.** 글자로 찾으면 `master`·`develop` 을 박은 글은 지나가고 `remain` 은
    /// 막힌다. 감독이 제 손으로 치는 병합 확인도 같은 자리를 쓰는지 본다.
    #[test]
    fn the_brief_names_no_branch() {
        let (brief, supervise) = (worker(), supervise());
        let work = &brief;
        for (whose, text) in [("일꾼 글", work.as_str()), ("메시지", message().as_str())] {
            let named: Vec<&str> = text
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .filter(|w| ["main", "master", "develop", "trunk"].contains(w))
                .collect();
            assert!(named.is_empty(), "{whose} 가 가지 이름을 박았다 — {named:?}");
        }
        assert!(brief.contains("<base branch>"), "일꾼 글에 본 가지 자리가 없다");
        assert!(message().contains("Base branch: <base branch>"), "메시지에 본 가지 자리가 없다");
        assert!(
            supervise.contains("git merge-base --is-ancestor <merge hash> <base branch>"),
            "감독의 병합 확인이 본 가지 자리를 안 쓴다"
        );
        // 루트의 가지는 `git worktree list` 의 첫 자리에서 읽는다 — `-C <루트>` 로 읽으면 옮겨
        // 적은 경로가 틀릴 때 조용히 `main` 이 나오고, 워크트리 안에서 짐작한 자리는 제 가지를 낸다.
        assert!(supervise.contains("if w=$(git worktree list --porcelain); then"), "감독이 루트의 가지를 안 읽는다");
        // 포맷 문자열의 `${{b:-main}}` 이 셸의 `${b:-main}` 으로 풀렸는가.
        assert!(supervise.contains("echo \"$b\""), "본 가지 한 줄이 포맷에서 깨졌다");
        // **detached 면 멈춘다**(2026-09-18 사용자 결정). `origin/HEAD` 로 대신 읽던 판은 일꾼의
        // 병합을 가지 없는 HEAD 에 세워 `branch -d` 뒤에 그 일의 참조가 하나도 안 남았다.
        assert!(!supervise.contains("origin/HEAD"), "detached 루트에서 원격의 기본 가지로 대신 읽는다");
        assert!(
            supervise.contains("**If the root is detached, do not send.**"),
            "detached 루트에서 멈추라는 말이 없다"
        );
        // 일꾼은 다시 읽지 않되 **대조한다** — 바퀴 중에 루트의 가지가 바뀌어도 병합이 엉뚱한
        // HEAD 에 서지 않게.
        let merge = brief.find("git merge --no-ff worktree-<epic>").expect("병합 걸음이 없다");
        assert!(
            brief[step_at(&brief, "8")..merge].contains("symbolic-ref -q HEAD"),
            "병합 전에 루트의 가지를 대조하지 않는다"
        );
        // 커밋 전의 대조는 걸음 앞에 한 번 선다 — 새 일과 거둔 일이 같은 글을 읽는다(moai-snyk).
        let steps = work.find("## The steps").expect("일꾼 글에 걸음 절이 없다");
        assert!(work[..steps].contains(BRANCH_CHECK), "걸음 앞에 루트 대조가 없다");
        // **루트에 선다**(moai-9js2) — 세션 일꾼도 워크트리에 안 든다. 격리 가드의 꼴(옛 `GIT_SHAPES`)은 걷었고,
        // 트래커 커밋 앞의 `git status -- .moai/` 만 루트 대조 곁에 남았다.
        assert!(work[..steps].contains(STAY_IN_ROOT), "걸음 앞에 루트에 서라는 절이 없다");
        assert!(BRANCH_CHECK.contains("`git status -- .moai/`"), "남의 트래커 줄을 쓸어 가는 자리를 안 적었다");
        assert!(!work.contains("EnterWorktree(path)"), "일꾼 글이 아직 워크트리에 들라고 한다");
        // **대조를 루트에서 한다**(moai-rgp9) — 워크트리 안에서 `-C <루트>` 로 묻는 꼴은 격리
        // 가드가 거절한다. 그 명령이 다시 글에 서면 일꾼이 필수 검사에서 막힌다.
        for shape in ["git -C <root> symbolic-ref", "git -C \"<root>\" symbolic-ref"] {
            assert!(!work.contains(shape), "거절되는 꼴로 루트의 가지를 묻는다 — {shape}");
        }
        // **심은 글이 거절되는 꼴을 아무 걸음에서도 시키지 않는다**(리뷰 moai-rgp9.sdj 1번) —
        // `SUBDIR` 이 `$(git -C <root> …)` 이던 자리가 그것이었고, 그 걸음은 워크트리 **안으로**
        // 드는 것이라 ExitWorktree 로 피할 수도 없었다.
        for shape in ["$(git -C", "git -C <root> rev-parse", "git -C \"<root>\" rev-parse"] {
            assert!(!work.contains(shape), "일꾼 글이 거절되는 꼴을 시킨다 — {shape}");
            assert!(!supervise.contains(shape), "감독 글이 거절되는 꼴을 시킨다 — {shape}");
        }
        assert!(
            BRANCH_CHECK.contains("run `git symbolic-ref -q HEAD` **in the root**"),
            "대조를 어디서 하는지 안 적었다"
        );
    }

    /// **heredoc 은 들여쓰지 않는다.** 4칸 들여쓴 블록을 그대로 복사하면 닫는 표시도
    /// 들여써져 셸이 끝을 못 찾는다 — `<<-` 는 탭만 벗긴다. 여는 줄도 닫는 줄도 왼쪽 끝이다.
    ///
    /// **종료어는 글을 싸는 데 흔히 쓰는 `MD`·`EOF` 가 아니다.** 가르친 글을 제 heredoc
    /// (`moai note <id> -b - <<'MD'`, 커밋의 `<<'EOF'`)에 옮겨 담으면 셸이 인용된 그 줄에서
    /// 바깥 heredoc 을 끝내, 메모는 잘려 적히고 남은 글은 명령으로 돈다.
    #[test]
    fn heredocs_are_copyable_as_written() {
        // 표면마다 센다 — 합쳐 세면 두 표면에 드는 조각이, 한 표면에만 있는 heredoc 이 빠진
        // 자리를 메운다.
        for (name, text, want) in [
            ("agents", agents(), 0),
            ("skill", skill(), 0),
            ("reference", reference(), 3),
            ("supervise", supervise(), 1),
        ] {
            let lines: Vec<&str> = text.lines().collect();
            let mut seen = 0;
            for (i, line) in lines.iter().enumerate() {
                let Some(tag) = heredoc_tag(line) else { continue };
                assert!(!line.starts_with([' ', '\t']), "{name}: heredoc 여는 줄이 들여써졌다 — {line}");
                assert!(
                    !["MD", "EOF"].contains(&tag.as_str()),
                    "{name}: 종료어 {tag} 가 글을 싸는 heredoc 과 겹친다 — {line}"
                );
                // 닫는 줄은 그 블록 안에서 찾는다 — 펜스나 다음 heredoc 을 넘어가면 뒤의 같은
                // 종료어가, 빠지거나 들여써진 닫는 줄을 가린다.
                let close = lines[i + 1..]
                    .iter()
                    .take_while(|l| !l.trim_start().starts_with("```") && heredoc_tag(l).is_none())
                    .find(|l| l.trim() == tag)
                    .unwrap_or_else(|| panic!("{name}: 닫는 {tag} 가 그 블록 안에 없다 — {line}"));
                assert_eq!(*close, tag, "{name}: 닫는 {tag} 가 왼쪽 끝에 없다 — {line}");
                seen += 1;
            }
            assert!(seen >= want, "{name} 에서 heredoc 을 {seen}개밖에 못 찾았다 — {want}개는 있다");
        }
    }

    /// 줄에서 heredoc 을 여는 `<<` 의 종료어. 셸이 읽는 모양을 따른다 — `<<-`, 띄어 쓴
    /// `<< 'X'`, 따옴표나 역슬래시로 싼 것, 맨 낱말. `<<<` 와 산술(`$((x << 2))`) 속 `<<` 는
    /// heredoc 이 아니다 — 숫자로 여는 맨 낱말도 자리 옮김으로 읽는다.
    fn heredoc_tag(line: &str) -> Option<String> {
        let mut from = 0;
        loop {
            let at = from + line[from..].find("<<")?;
            let rest = &line[at + 2..];
            from = at + 2 + (rest.len() - rest.trim_start_matches('<').len());
            let before = &line[..at];
            if rest.starts_with('<') || before.matches("((").count() > before.matches("))").count() {
                continue;
            }
            let word = rest.strip_prefix('-').unwrap_or(rest).trim_start_matches([' ', '\t']);
            let bare = |s: &str| s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>();
            let tag = match word.chars().next()? {
                q @ ('\'' | '"') => word[1..].split_once(q)?.0.to_string(),
                '\\' => bare(&word[1..]),
                d if d.is_ascii_digit() => continue,
                _ => bare(word),
            };
            return (!tag.is_empty()).then_some(tag);
        }
    }

    /// **Claude 전용 걸음은 다 표의 줄이다**(moai-xs2h.r2d). 에픽이 든 일곱 걸음(과 짝인 `ExitWorktree`)이 Claude
    /// 열에 서고, 다른 두 열은 그 낱말을 하나도 안 쓴다 — Codex 창에 `EnterWorktree` 를 치라고 하면 그 걸음이 그냥
    /// 실패한다. 칸이 빈 글이면 표가 아무것도 안 가르치니 빈 칸은 [`NO_VERB`] 로 적혀야 한다.
    #[test]
    fn the_words_table_splits_every_claude_only_step() {
        let claude_only =
            ["EnterWorktree", "ExitWorktree", "AskUserQuestion", "/code-review", "/model", "/clear", "TaskStop"];
        for word in claude_only {
            let row =
                VERBS.iter().find(|v| v.words[0].contains(word)).unwrap_or_else(|| panic!("{word} 의 줄이 표에 없다"));
            for (vendor, cell) in VENDORS.iter().zip(row.words).skip(1) {
                // `/model` 은 Codex 도, `/clear` 는 Antigravity(2026-10-04 사용자 결정)도 Codex(2026-10-27 사용자 지시,
                // moai-2t9u)도 같은 낱말이다.
                let shared = matches!((word, *vendor), ("/model", "Codex") | ("/clear", "Codex" | "Antigravity"));
                if !shared {
                    assert!(!cell.contains(word), "{vendor} 열에 Claude 의 {word} 가 섰다 — {}", row.step);
                }
            }
        }
        // 위 고리는 세 열이 다 같은 낱말인 `/clear` 줄을 아무것도 안 잰다 — `/new` 로 되돌린 칸을 여기서 잡는다.
        let clear = VERBS.iter().find(|v| v.step.starts_with("Clear the window")).expect("창 비우기 줄이 표에 없다");
        assert_eq!(
            clear.words, ["`/clear`"; 3],
            "Codex 는 `/new` 가 아니라 `/clear` 로 비운다 — `/new` 는 작업 디렉터리 메뉴를 띄운다"
        );
        for v in &VERBS {
            for (vendor, cell) in VENDORS.iter().zip(v.words) {
                assert!(!cell.trim().is_empty(), "{vendor} 의 `{}` 칸이 비었다 — 없으면 {NO_VERB} 로 적는다", v.step);
            }
        }
    }

    #[test]
    fn codex_worker_changes_the_claude_steps_without_repeating_them() {
        let text = worker_codex();
        assert!((60..=100).contains(&text.lines().count()), "차이 글이 짧은 참고 파일의 길이를 벗어났다");
        for word in ["EnterWorktree", "ExitWorktree", "AskUserQuestion", "/code-review", "TaskStop", "SendMessage("] {
            let lines: Vec<_> = text.lines().filter(|l| l.contains(word)).collect();
            assert_eq!(lines.len(), 1, "Claude 낱말이 표 밖에도 섰다 — {word}");
            let columns: Vec<_> = lines[0].split('|').collect();
            assert!(columns[1].contains(word) && !columns[2].contains(word), "대체 동작에 Claude 낱말이 섰다 — {word}");
        }
        for part in [
            "`worker.md`",
            "Review-ready:",
            "report:",
            "moai note <epic> -b -",
            "| `/clear` | The person or supervisor sends `/clear`. |",
            "clear this window with `/clear`",
            "Root:",
            "request_user_input_async",
            "keep the five yourself",
            "review by the supervisor's review subagent",
            TO_REVIEW,
            // 감독은 에픽이 서기 전에 받은 backlog 를 지켜본다 — 펼친 에픽을 거기 적어야 보고를 따라간다.
            "moai -C \"<root>\" note <id> 'Unfolded: <epic>'",
            // 리뷰가 남긴 고침은 커밋되지 않았다 — 8 로 건너뛰면 병합에서 빠지고 7-1~7-4 가 안 돈다.
            "take them in as a separate `fix:` commit",
            "go on with 7-1 to 11",
        ] {
            assert!(text.contains(part), "Codex 차이 글에 없다 — {part}");
        }
        assert!(!text.contains("Resume 8"), "리뷰 뒤에 7 의 끝과 7-1~7-4 를 건너뛴다");
        assert!(text.contains(&make_review("--parent <epic>")));
        assert!(!text.contains("tokens="), "사람이 걷은 토큰 항목이 남았다");
        assert!(!text.contains("gpt-"), "모델 이름을 구웠다");
        assert!(text.contains("`/model` exists") && text.contains("at the assignment's `Root:` absolute path"));
    }

    #[test]
    fn codex_watch_guidance_names_the_resumable_command() {
        assert!(REPORT_WATCH.contains("watch <epic> --since"));
        assert!(REPORT_WATCH.contains("--cursor <cursor>"));
        assert!(REPORT_WATCH.contains("identical notes"));
    }

    /// **Codex 칸 도우미의 시험을 `cargo test` 가 돌린다**(리뷰 moai-p9dh.dz7) — `tests/codex_pane_test.py` 는 아무
    /// 길에도 안 걸려 있어, 도우미를 고쳐도 붉어지는 것이 없었다. tmux 는 모두 가짜라 사람의 서버에 안 닿는다.
    /// 도우미는 유닉스의 tmux·`ps` 위에서만 돈다 — Windows 에는 그 칸이 없어 시험의 `/repo` 도 안 선다.
    #[cfg(unix)]
    #[test]
    fn the_codex_pane_helper_tests_run() {
        let Some(python) = tool("python3") else { return };
        let test = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/codex_pane_test.py");
        let out = std::process::Command::new(python).args(["-I", "-B"]).arg(&test).output().unwrap();
        assert!(
            out.status.success(),
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn codex_empty_box_requires_liveness_and_a_finished_response() {
        for part in [
            "U+203A",
            "U+0020",
            "Ask Codex to do anything",
            "Working",
            "Worked for",
            "draft",
            "approval",
            "unanswered question",
            "work directory menu",
            "cmux_process_pids",
            "pane_pid",
            "-o args=",
            "completed report",
            "do not type",
        ] {
            assert!(CODEX_EMPTY_BOX.contains(part), "Codex 빈 칸 잣대에 없다 — {part}");
        }
        assert!(!CODEX_EMPTY_BOX.contains("--force"));
    }

    /// **표는 두 스킬에 같은 글로 서고, 규칙 3 이 그것을 가리킨다**(사용자 결정 2026-10-04). 규칙 3 은 AGENTS 블록에도
    /// 서는데 그 블록은 세 에이전트가 다 읽는다 — `/code-review` 하나만 대던 판은 Codex 창에 없는 명령을 시켰다. 가리키는
    /// 절 이름과 표의 머리가 갈리면 가리킨 자리가 없다.
    #[test]
    fn the_skills_carry_the_words_table_and_rule_three_points_at_it() {
        let section = verbs_section();
        let title = section.lines().next().unwrap().trim_start_matches("## ");
        assert!(reference().contains(&section), "moai reference lacks the words table");
        // **감독과 일꾼 글은 표 없이 도구를 바로 적는다**(moai-obxm) — 둘 다 Claude Code 에만 가니, 표를 실으면 받는 창이
        // 없는 열을 읽고 *기울인* 걸음 이름은 한 번 더 건너뛰는 길이 된다.
        for (whose, text) in [("감독 스킬", supervise()), ("일꾼 글", worker()), ("일꾼 갈래 글", worker_branches())]
        {
            assert!(!text.contains(title), "{whose} 에 낱말표가 섰다");
            for v in &VERBS {
                let step = v.step.split(" (").next().unwrap_or(v.step);
                assert!(
                    !text.contains(&format!("*{step}*")),
                    "{whose} 가 걸음을 *{step}* 로 가리킨다 — 도구를 바로 적는다"
                );
            }
        }
        let head = section.lines().find(|l| l.starts_with("| Step |")).expect("표 머리가 없다");
        for vendor in VENDORS {
            assert!(head.contains(vendor), "표 머리에 {vendor} 열이 없다 — {head}");
        }
        assert!(section.contains(&format!("A `{NO_VERB}` is")), "빈 칸을 어떻게 읽는지 안 말한다");
        let three = rules();
        let three = &three[three.find("**3.").unwrap()..three.find("**4.").unwrap()];
        assert!(three.contains(&format!("\"{title}\"")), "규칙 3 이 낱말표를 안 가리킨다 — {three}");
        // 세 에이전트의 리뷰 낱말을 다 싣는다 — AGENTS 블록만 읽는 창에는 표가 든 스킬이 없을 수 있다(리뷰 9번).
        for (vendor, word) in VENDORS.iter().zip(REVIEW_VERB.words) {
            assert!(three.contains(word), "규칙 3 에 {vendor} 의 리뷰 낱말이 없다 — {three}");
        }
        assert!(VERBS.iter().any(|v| v.step == REVIEW_VERB.step), "규칙 3 이 대는 리뷰 걸음이 표에 없다");
    }

    /// **메시지 머리의 줄과 일꾼 글이 읽는 줄이 한 벌이다**(moai-snyk, moai-obxm). 머리는 맡길 일만 싣고 읽는 법은
    /// 그 아래 일꾼 글에 있다 — 머리에 줄을 더하고 일꾼 글이 모르면 일꾼은 그 값을 버리고, 없는 줄을 읽으면 빈 값으로
    /// 일한다. 감독이 채우는 목록(3)도 머리의 자리와 한 벌이다 — 목록에서 빠진 자리는 꺾쇠째 일꾼에게 간다.
    #[test]
    fn the_message_carries_every_slot_the_steps_read() {
        let (message, work, supervise) = (message(), worker(), supervise());
        let section = &work[work.find("## The assignment").expect("일꾼 글에 메시지를 읽는 절이 없다")..];
        let section = &section[..section[3..].find("\n## ").map_or(section.len(), |n| n + 3)];
        // 첫 두 줄은 무엇을 맡기는가와 먼저 읽을 것이다 — 나머지 줄이 `<머리>: <값>` 이다.
        let heads: Vec<&str> =
            message.lines().skip(2).map(|l| l.trim().split_once(": ").expect("메시지 줄에 머리가 없다").0).collect();
        assert!(heads.len() >= 7, "메시지의 줄이 모자란다 — {heads:?}");
        // 걷은 두 자리가 돌아오면 붉어진다 — 보고할 곳은 메시지의 `from` 이고, 보고 뒤에는 늘 턴을 끝낸다.
        assert!(!message.contains("<my name>") && !message.contains("After the report"), "걷은 자리가 메시지에 섰다");
        for head in &heads {
            assert!(section.contains(&format!("- `{head}:`")), "일꾼 글이 메시지의 `{head}:` 줄을 안 읽는다");
        }
        let read: Vec<&str> = section
            .lines()
            .filter_map(|l| l.strip_prefix("- `"))
            .filter_map(|l| l.split_once(":`").map(|(h, _)| h))
            .collect();
        assert_eq!(read, heads, "일꾼 글이 메시지에 없는 줄을 읽거나 차례가 다르다");
        // 메시지의 자리는 모두 감독이 채운다 — 목록에 없는 자리는 꺾쇠째 간다.
        let list = slot_list(&supervise);
        let slots = message.split('<').skip(1).filter_map(|s| s.split_once('>')).map(|(s, _)| format!("`<{s}>`"));
        for slot in slots {
            assert!(list.contains(&slot), "감독이 메시지의 {slot} 를 안 채운다 — {list}");
        }
        // 감독이 채우는 자리는 모두 메시지에 선다 — 메시지에 없는 자리를 채우라고 하면 감독은 어디 채울지 모른다.
        for slot in list.split('`').skip(1).step_by(2) {
            assert!(message.contains(slot), "감독이 메시지에 없는 {slot} 를 채우라고 한다");
        }
        // 메시지의 첫 줄은 일꾼 글의 어디서 시작할지를 댄다 — 새 일·거둔 일·펼친 에픽 셋이 다 일꾼 글에 있어야 한다.
        assert!(message.lines().next().unwrap().contains("from step 1"), "메시지가 어디서 시작할지 안 댄다");
        for start in ["from step 1", "from \"Carrying on stalled work\"", "from step 2"] {
            assert!(supervise.contains(start), "감독이 `{start}` 메시지를 안 보낸다");
            assert!(section.contains(start), "일꾼 글이 `{start}` 를 어떻게 읽는지 안 댄다");
        }
    }

    /// **기한은 사람의 것이라 감독이 실어 보내고 일꾼이 에픽에 단다**(moai-7bqy.fvo). 감독은 회차마다 우선순위를
    /// 기한에 맞추고(읽기는 쓰지 않으니 그 동사를 누군가 쳐야 한다), `Person: away` 면 지어내지 않는다. 일꾼의 `none`
    /// 은 `promote` 가 데려온 기한을 지우지 않는다 — 지우면 backlog 에 적어 둔 사람의 답이 펼치는 순간 사라진다.
    #[test]
    fn the_due_travels_from_the_person_to_the_epic() {
        let (supervise, work) = (supervise(), worker());
        let one = &supervise[supervise.find("**1. Pick.**").expect("감독 1 이 없다")..];
        let one = &one[..one.find("**2. ").expect("감독 2 가 없다")];
        assert!(one.contains("moai due apply"), "감독이 회차마다 기한으로 우선순위를 안 올린다");
        let due = &supervise[supervise.find("`<due>` is when").expect("감독이 `<due>` 를 풀지 않는다")..];
        let due = &due[..due.find("\n`<model>`").expect("`<due>` 풀이 뒤의 `<model>` 이 없다")];
        // 앞머리만 매면 뒤 절("지어내지 않는다")을 걷어도 초록이다 — 비운 사람의 길과 그 금지를 같이 맨다(리뷰).
        assert!(
            due.contains("with `Person: away` there is nobody to ask") && due.contains("you never make one\nup"),
            "감독이 비운 사람의 기한을 지어낼 수 있다 — {due}"
        );
        // backlog 가 기한을 들었으면 그것이 이기므로, 묻고서 버리지 않는다(리뷰).
        assert!(due.contains("whose backlog\ncarries none"), "backlog 의 기한이 있어도 묻고 그 답을 버린다 — {due}");
        let step1 = &work[step_at(&work, "1")..step_at(&work, "2")];
        assert!(step1.contains("moai edit <epic> --due <due>"), "일꾼이 기한을 에픽에 안 단다");
        assert!(step1.contains("does not clear a deadline `promote` carried"), "`none` 이 데려온 기한을 지운다");
    }

    /// **기한은 계획과 같은 숨에 묻고, 답이 없으면 비운다**(moai-7bqy.a84). 글이지 게이트가 아니라 이 글이 빠지면
    /// 아무것도 묻지 않는다 — 걷어도 초록이던 자리를 맨다. 혼자 만드는 줄의 `--due` 와, 에픽의 기한이 멤버를
    /// 올린다는 말도 맨다: `--due` 는 계획이 짓는 에픽에만 서고 `moai due apply` 는 멤버가 조상의 기한도 따르게 읽어
    /// (moai-dr8a.7rs), 그 말이 없으면 에픽의 기한이 멤버를 올리는지를 글에서 못 읽는다(리뷰). 감독의 `<due>` 글도 같은
    /// 말을 해야 한다 — 한때 "에픽의 기한은 멤버를 안 올린다" 가 거기 남아 같은 스킬의 1 단계와 엇갈렸다.
    #[test]
    fn the_agents_block_asks_when_it_is_due() {
        let agents = agents();
        assert!(FORKS.contains("**Ask when it is due, in that same breath.**"), "갈림길 3 이 기한을 안 묻는다");
        assert!(FORKS.contains("**No answer, no deadline**"), "답이 없을 때 지어내지 말라는 말이 없다");
        assert!(
            FORKS.contains("`--due` on `moai add` or `moai backlog add`"),
            "혼자 만드는 줄에 기한을 다는 길이 없다"
        );
        assert!(
            agents.contains("Ask about the deadline and any running milestone in the same breath"),
            "기능 요청 2 단계가 기한을 안 묻는다"
        );
        assert!(
            GROUPS.contains("`moai due apply`") && GROUPS.contains("puts on an epic raises its members as it nears"),
            "그룹 글이 에픽의 기한이 멤버를 올린다고 안 댄다"
        );
        assert!(
            GROUPS.contains("**Within one `p` the nearer deadline comes first**, whether"),
            "ready 의 기한 차례가 두 마일스톤 줄에 묶였다"
        );
        assert!(backlog().contains("own deadline\ncomes over onto the epic"), "promote 가 기한을 데려간다는 말이 없다");
        // 감독의 `<due>` 글도 같은 말을 한다(리뷰) — 옛 "안 올린다" 가 남으면 같은 스킬의 1 단계와 엇갈린다.
        let supervise = supervise();
        assert!(supervise.contains("raises the members' priority as it nears"), "감독의 <due> 글이 올린다고 안 댄다");
        assert!(!supervise.contains("without raising"), "감독의 <due> 글에 옛 '안 올린다' 가 남았다");
        // 지난 제 기한은 경고다(`overdue`) — Stop 이 그 수를 센다. 그룹 글이 마일스톤의 것만 댔다(리뷰).
        assert!(GROUPS.contains("own deadline has passed (`overdue`)"), "그룹 글이 overdue 경고를 안 댄다");
    }

    /// **감독과 일꾼은 Claude Code 의 제 수단으로 말한다**(2026-10-06 사용자 결정, moai-obxm). moai 는 통신을 안 든다 —
    /// 우편함·출석을 걷었으니(moai-5uwh) 그 명령이 글에 다시 서면 받는 창이 없는 명령을 친다. 일꾼은 `ListAgents` 의
    /// 이 저장소 idle 세션이고, 일은 `SendMessage` 로 가며 보고도 그렇게 온다. 감독은 `notify_when_idle` 로 기다리고
    /// `ListAgents` 를 되풀이해 훑지 않는다.
    #[test]
    fn the_supervisor_and_the_workers_talk_through_claude_code() {
        let (supervise, brief) = (supervise(), worker());
        for (whose, text) in [
            ("감독 스킬", supervise.as_str()),
            ("일꾼 글", brief.as_str()),
            ("일꾼 갈래 글", &worker_branches()),
            ("AGENTS 블록", &agents()),
        ] {
            for gone in ["moai hello", "moai send", "moai inbox", "moai agents", "any-idle-worker", "moai-work"] {
                assert!(!text.contains(gone), "{whose} 이 걷은 {gone} 를 가르친다");
            }
        }
        let round = supervise.find("## One round").expect("한 바퀴가 없다");
        // 넷의 낱말은 바퀴 앞에 한 번 선다 — 바퀴가 그 낱말로 말한다.
        for tool in ["`ListAgents`", "`SendMessage(to: <name>, message: …)`", "`notify_when_idle: true`"] {
            assert!(supervise[..round].contains(tool), "감독이 바퀴 앞에 {tool} 를 안 댄다");
        }
        assert!(
            supervise[..round]
                .contains("**A worker is every idle session of this\nrepository in `ListAgents`, except you**"),
            "일꾼이 이 저장소의 idle 세션 전부라는 말이 없다"
        );
        assert!(
            supervise[..round].contains("Never poll `ListAgents` in a loop"),
            "ListAgents 를 되풀이해 훑지 말라는 말이 없다"
        );
        assert!(
            supervise[..round].contains("`@path` in a message attaches nothing"),
            "@path 가 아무것도 안 붙인다는 말이 없다"
        );
        assert!(
            supervise[..round].contains("different permission mode"),
            "권한 모드가 다른 창이 메시지를 붙든다는 말이 없다"
        );
        assert!(
            supervise[..round].contains("`notify_when_idle` answers only for a session on this machine"),
            "다른 기계의 일꾼에게서도 idle 알림이 온다고 읽힌다"
        );
        assert!(
            supervise[..round].contains("A subagent sends under its parent"),
            "서브에이전트가 부모의 주소로 보낸다는 말이 없다"
        );
        // 보내기는 SendMessage 이고 idle 알림을 건다.
        let send = &supervise[supervise.find("**3. Send.**").expect("감독의 3 이 없다")
            ..supervise.find("**4. Wait.**").expect("감독의 4 가 없다")];
        assert!(send.contains("SendMessage(to: <worker>, message: "), "감독이 SendMessage 로 안 보낸다");
        assert!(send.contains("notify_when_idle: true"), "감독이 보낼 때 idle 알림을 안 건다");
        // **메시지는 걸음 파일을 읽으라고만 한다**(2026-10-07 사용자 결정, moai-fim6). 32KB 를 손으로 옮겨 붙이던 판은
        // 보낼 때마다 출력 토큰 8~10k 가 들었고 줄이거나 바꿔 옮긴 글을 아무것도 못 잡았다 — 되돌리면 여기서 붉어진다.
        assert!(send.contains("`references/worker.md`"), "감독의 3 이 일꾼 걸음 파일을 이름으로 안 댄다");
        assert!(send.contains("tells the worker to `Read` that file"), "감독의 3 이 일꾼에게 그 파일을 읽히지 않는다");
        assert!(send.contains("**Do not copy the file into the message**"), "감독이 걸음 파일을 메시지에 옮겨 붙인다");
        assert!(
            send.contains("\"Base directory for this skill\""),
            "감독이 걸음 파일의 절대 경로를 어디서 읽는지 모른다"
        );
        assert!(!send.contains(".claude/moai-plugin"), "걸음 파일의 자리를 박았다 — 스킬의 기준 디렉터리에서 읽는다");
        for gone in ["whole text", "paste", "a blank line, references/worker.md"] {
            assert!(!send.contains(gone), "감독의 3 이 걸음 전부를 싣던 말을 들고 있다 — {gone}");
        }
        // 세 메시지의 첫 줄이 모두 그 파일을 읽으라고 한다 — 새 일·거둔 일·펼친 에픽.
        let read = "Read <steps file> and follow its steps from ";
        assert!(
            message().lines().next().unwrap().contains(&format!("{read}step 1.")),
            "메시지 첫 줄이 걸음 파일을 안 읽힌다"
        );
        for start in ["\"Carrying on stalled work\".", "step 2."] {
            assert!(supervise.contains(&format!("{read}{start}")), "감독의 `{start}` 메시지가 걸음 파일을 안 읽힌다");
        }
        assert!(!supervise.contains("worker steps below"), "메시지가 아래에 붙은 걸음을 가리킨다");
        assert!(!brief.contains("The lines above are your assignment"), "일꾼 글이 메시지 아래에 붙은 글로 읽힌다");
        let wait = &supervise[supervise.find("**4. Wait.**").unwrap()
            ..supervise.find("**5. Check the report").expect("감독의 5 가 없다")];
        assert!(wait.contains("cross-session message"), "감독이 보고를 세션 사이 메시지로 안 받는다");
        assert!(wait.contains("**Do not poll `ListAgents`**"), "감독이 기다리며 ListAgents 를 훑는다");
        // 0 의 재회수도 ListAgents 를 읽는다 — 출석부가 없으니 살아 있는 세션은 그것뿐이다.
        let reclaim = &supervise[round..supervise.find("**1. Pick.**").expect("감독의 1 이 없다")];
        assert!(reclaim.contains("`ListAgents` shows a `busy` session"), "재회수가 바쁜 세션을 ListAgents 로 안 본다");
        // 일꾼은 메시지의 `from` 에게 SendMessage 로 보고한다.
        assert!(
            brief.contains("The message's `from` is the supervisor"),
            "일꾼이 보고할 곳을 메시지의 from 으로 안 읽는다"
        );
        assert!(
            brief[step_at(&brief, "12")..].contains("`SendMessage(to: <supervisor>"),
            "일꾼이 SendMessage 로 보고하지 않는다"
        );
        // `from` 은 감독 프로세스의 이름이라 감독이 다시 뜨면 보고가 갈 곳이 없다(moai-ybns.451.3zc). 일꾼은 그 보고를
        // 에픽의 노트로 남기고, 다시 뜬 감독은 기다리기 전에 트래커에서 보낸 일과 받지 못한 보고를 읽는다 — 없으면 감독은
        // 오지 않을 보고를 기다리고, 그 일꾼은 2 에서 늘 빠진다.
        assert!(brief[step_at(&brief, "12")..].contains("**If that send fails**"), "보고가 실패하면 사라진다");
        assert!(brief[step_at(&brief, "12")..].contains("`moai note <epic> -b -`"), "실패한 보고를 트래커에 안 남긴다");
        assert!(wait.contains("    moai show -g 'report:' --all "), "다시 뜬 감독이 트래커의 보고를 안 읽는다");
        assert!(wait.contains("when you start or resume"), "다시 뜬 감독이 기다리기만 한다");
        // 보낸 backlog 와 확인한 보고도 트래커에 줄머리 노트로 남는다(moai-9s9s.ctx) — 없으면 다시 뜬 감독이 아직 안
        // 펼친 backlog 를 둘째 일꾼에게 또 보내고, 이미 확인한 보고를 다시 확인한다.
        assert!(supervise.contains("moai note <id> 'Sent: <worker>'"), "보낸 backlog 를 트래커에 안 남긴다");
        // 펼친 뒤 보낸 에픽도 집히기 전에는 첫 칸이라 `-s in_progress,review` 에 안 선다 — 종류로 거르면 그 에픽을 또 보낸다.
        assert!(wait.contains("    moai show -g 'Sent:' "), "다시 뜬 감독이 보낸 backlog·에픽을 안 읽는다");
        assert!(
            supervise.contains("moai note <epic> 'Report-checked: <merge hash>'"),
            "확인한 보고를 트래커에 안 남긴다"
        );
        assert!(wait.contains("**Only a note that opens with the marker counts**"), "본문의 같은 글까지 보고로 센다");
        // 스킬이 저장소 밖 플러그인 캐시에 있으면 일꾼의 Read 가 권한을 묻는다(moai-9s9s.qmd) — 사람이 비운 일꾼은 그 물음에서 선다.
        assert!(
            supervise.contains("**If that base directory lies outside `<root>`**"),
            "저장소 밖 단계 파일의 권한 물음을 안 알린다"
        );
        assert!(supervise.contains("The settings are theirs — do not write them."), "감독이 사람의 설정을 고친다");
        // **tmux 밖의 감독은 창에 아무것도 안 친다**(moai-obxm) — 5-1 을 걷었다. tmux 안에서는 칸을 만지되(2026-10-10 사용자
        // 결정, moai-u99i) 그 명령은 `moai-tmux` 에만 선다 — 감독 글이 `send-keys` 를 들면 tmux 없는 감독도 그 줄을 친다.
        assert!(!supervise.contains("**5-1."), "감독이 창을 비우는 5-1 이 남았다");
        assert!(
            !supervise.contains("send-keys") && !supervise.contains("tmux_pane"),
            "감독 글이 tmux 칸을 직접 만진다"
        );
        let check = &supervise[supervise.find("**5. Check the report").unwrap()..];
        assert!(
            check.contains("**Outside tmux, cmux and herdr, clearing a window is\nthe person's**"),
            "tmux 밖에서 창을 비우는 것이 사람의 몫이라는 말이 없다"
        );
        assert!(
            check.contains("**Inside tmux, cmux or herdr you may clear it yourself**"),
            "tmux 안의 감독이 칸을 비운다는 갈래가 없다"
        );
        // 비우는 조건 셋 — 보고 확인·idle·빈 입력 칸. 하나라도 빠지면 옛 5-1 처럼 사람의 초안이나 보낸 일을 지운다.
        for gate in ["only after the report is checked", "read `idle`", "its\ninput box is empty"] {
            assert!(check.contains(gate), "감독의 5 가 칸을 비우는 조건 `{gate}` 를 안 댄다");
        }
        let head = &supervise[..round];
        assert!(head.contains("**Inside tmux, load `moai-tmux` too.**"), "감독이 tmux 안에서 moai-tmux 를 안 읽는다");
        assert!(head.contains("**Without `$TMUX` nothing of it applies**"), "tmux 없는 감독의 걸음이 바뀐다고 읽힌다");
        // cmux 안의 감독은 `moai-cmux` 를 읽고, 둘 다 서면 tmux 가 이긴다(moai-p5sz).
        assert!(
            head.contains("**Inside cmux, load `moai-cmux` instead.**"),
            "감독이 cmux 안에서 moai-cmux 를 안 읽는다"
        );
        assert!(head.contains("so it is\n`moai-tmux`"), "tmux 를 cmux 안에서 돌릴 때 tmux 가 이긴다는 말이 없다");
        // herdr 안의 감독은 `moai-herdr` 를 읽는다(moai-hjy0) — 차례는 Saycode, tmux, herdr, cmux 이고 감독 글에는 herdr 명령이 없다.
        assert!(head.contains("**Inside herdr, load `moai-herdr`.**"), "감독이 herdr 안에서 moai-herdr 를 안 읽는다");
        assert!(
            head.contains("**When several stand, Saycode comes first,\nthen tmux, then herdr, then cmux**"),
            "여럿이 설 때의 차례가 Saycode, tmux, herdr, cmux 가 아니다"
        );
        assert!(
            !supervise.lines().any(|l| l.trim_start().starts_with("herdr ") || l.contains("`herdr ")),
            "감독 글이 herdr 명령을 든다 — 명령은 스킬에만 선다"
        );
        // `cmux claude-teams` 의 가짜 `$TMUX` 는 cmux 다(moai-xpa8.1vt).
        assert!(
            head.contains("**A `$TMUX` that starts with `/tmp/cmux-` is cmux's own stand-in**"),
            "감독이 cmux 의 가짜 TMUX 를 tmux 로 읽는다"
        );
    }

    /// **죽은 뒤 `/clear` 된 대화는 되살리지 않는다**(moai-jn8d.vyh). 고리는 `history.jsonl` 의 `/clear` 줄이 든 옛 id 다 —
    /// 대화 기록의 끝을 읽던 첫 규칙은 틀려 걷었다. 비운 뒤 다시 움직인 대화는 남고, 대화 기록이 없는 id 는 비운 것이다.
    /// `/new` 도 비운 것이고, 끊긴 턴이 비운 직후에 적는 줄은 움직인 것이 아니다. `/resume`·`/continue` 로 떠난 대화도
    /// 같이 빠지고(moai-1m21.hxm), 뺀 것은 명령·UTC 때와 함께 나와 표 밑에서 이름이 불린다.
    #[test]
    #[cfg(unix)]
    fn the_recover_skill_drops_a_conversation_left_after_it_died() {
        let text = recover();
        let dead = section(&text, "## 1. Find the dead");
        assert!(
            dead.contains("**Drop it when its conversation was left after it died.**") && dead.contains(CLEARED),
            "되살린 뒤 /clear 한 대화를 후보로 둔다"
        );
        for command in ["/resume", "/continue"] {
            assert!(dead.contains(command));
        }
        let table = section(&text, "## 2. Draw the state each was in");
        for part in [
            "Under the table",
            "not what is\nback already",
            "each `sessionId` and `cwd`",
            "the command",
            "UTC time",
            "older crash",
            "person names it",
        ] {
            assert!(table.contains(part), "제외한 대화의 사유가 안 보인다 — {part}");
        }
        // 고리는 `history.jsonl` 이다 — 첫 규칙은 대화 기록의 끝을 읽어 틀렸다(리뷰 moai-jn8d.d79 1번).
        assert!(!text.contains("<command-name>/clear</command-name>"), "대화 기록의 끝에서 /clear 를 찾는다");
        // 기록을 읽는 것은 짝 하나다.
        assert!(!CLEARED.contains("sessions/"), "비운 대화를 가르는 줄이 둘째 짝이 됐다");
        let s = crate::scratch::Scratch::new("guide-recover-cleared");
        let home = s.path();
        let projects = home.join("projects/-repo");
        std::fs::create_dir_all(&projects).unwrap();
        let line = |t: &str| format!("{{\"type\":\"user\",\"timestamp\":\"{t}\"}}\n");
        // 죽은 뒤 되살아나 10:00 까지 움직이다 11:00 에 비워진 대화 — 끝에는 `timestamp` 없는 `cost-state` 가 붙는다.
        std::fs::write(
            projects.join("s-cleared.jsonl"),
            line("2026-10-26T10:00:00.000Z") + "{\"type\":\"cost-state\",\"sessionId\":\"s-cleared\"}\n",
        )
        .unwrap();
        // 비운 뒤 `/resume` 으로 같은 대화로 돌아와 12:00 까지 움직였다 — 후보로 남는다.
        std::fs::write(
            projects.join("s-back.jsonl"),
            line("2026-10-26T10:00:00.000Z") + &line("2026-10-26T12:00:00.000Z"),
        )
        .unwrap();
        std::fs::write(projects.join("s-plain.jsonl"), line("2026-10-26T10:00:00.000Z")).unwrap();
        // `/new` 로 비운 대화 — `/clear` 의 다른 이름이다.
        std::fs::write(projects.join("s-new.jsonl"), line("2026-10-26T10:00:00.000Z")).unwrap();
        // 도는 턴 위에서 비운 대화 — 끊긴 턴의 두 줄이 `/clear` 보다 0.6초 늦게 선다. 움직인 것이 아니다.
        std::fs::write(
            projects.join("s-busy.jsonl"),
            line("2026-10-26T10:00:00.000Z") + &line("2026-10-26T11:00:00.600Z") + &line("2026-10-26T11:00:00.610Z"),
        )
        .unwrap();
        for sid in ["s-moved", "s-continue", "s-reset"] {
            std::fs::write(projects.join(format!("{sid}.jsonl")), line("2026-10-26T10:00:00.000Z")).unwrap();
        }
        // 고르기 창을 취소한 뒤 계속 쓴 대화는 빠지지 않는다.
        std::fs::write(projects.join("s-looked.jsonl"), line("2026-10-26T12:00:00.000Z")).unwrap();
        let at = |t: &str| chrono_ms(t);
        let typed = |display: &str, sid: &str, t: &str| {
            format!(
                "{{\"display\":\"{display}\",\"pastedContents\":{{}},\"timestamp\":{},\"project\":\"/repo\",\"sessionId\":\"{sid}\"}}\n",
                at(t)
            )
        };
        let clear = |sid: &str, t: &str| typed("/clear", sid, t);
        let history = clear("s-cleared", "2026-10-26T11:00:00.000Z")
            + &clear("s-back", "2026-10-26T11:00:00.000Z")
            + &clear("s-gone", "2026-10-26T11:00:00.000Z")
            + &clear("s-other", "2026-10-26T11:00:00.000Z")
            + &clear("s-busy", "2026-10-26T11:00:00.000Z")
            + &typed("/new", "s-new", "2026-10-26T11:00:00.000Z")
            + &typed("/resume other-id", "s-moved", "2026-10-26T11:00:00.000Z")
            // 뒤에 읽은 과거 줄이 최신 명령을 덮지 않는다.
            + &clear("s-moved", "2026-10-26T09:00:00.000Z")
            + &typed("/continue some term", "s-continue", "2026-10-26T11:00:00.000Z")
            + &typed("/resume", "s-looked", "2026-10-26T11:00:00.000Z")
            + &typed("/reset", "s-reset", "2026-10-26T11:00:00.000Z")
            + "{\"display\":\"/clearly not\",\"timestamp\":1,\"sessionId\":\"s-plain\"}\n"
            + "not json\n";
        std::fs::write(home.join("history.jsonl"), history).unwrap();
        let shell = CLEARED.replace("~/.claude", &home.display().to_string()).replace(
            "<sessionId> …",
            "s-cleared s-back s-plain s-gone s-new s-busy s-moved s-continue s-looked s-reset",
        );
        let out = std::process::Command::new("sh").arg("-c").arg(shell).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        // 대화 기록이 지워진 id 는 되살릴 대화가 없으니 비운 것으로 낸다. 안 물은 id(`s-other`)는 안 낸다.
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "s-busy\t/clear\t2026-10-26T11:00:00Z\ns-cleared\t/clear\t2026-10-26T11:00:00Z\ns-continue\t/continue\t2026-10-26T11:00:00Z\ns-gone\t/clear\t2026-10-26T11:00:00Z\ns-moved\t/resume\t2026-10-26T11:00:00Z\ns-new\t/new\t2026-10-26T11:00:00Z\ns-reset\t/reset\t2026-10-26T11:00:00Z\n",
            "비운 대화를 못 갈랐다"
        );
    }

    /// `2026-10-26T11:00:00.000Z` 꼴을 유닉스 밀리초로 — 시험이 `history.jsonl` 의 `timestamp` 를 짓는 데만 쓴다.
    #[cfg(unix)]
    fn chrono_ms(t: &str) -> i64 {
        let day: i64 = t[8..10].parse().unwrap();
        let hour: i64 = t[11..13].parse().unwrap();
        assert!(t.starts_with("2026-10-") && t.ends_with(":00:00.000Z"), "시험의 때 꼴이 아니다 — {t}");
        // 2026-10-01T00:00:00Z
        (1_790_812_800 + (day - 1) * 86_400 + hour * 3_600) * 1_000
    }

    /// **`ListAgents` 의 이름과 tmux 칸을 잇는 짝은 한 자리에 선다**(moai-u99i.xo8). 감독의 tmux 스킬이 그 상수를 그대로
    /// 싣고, 되살리기 스킬(moai-uqf7)도 같은 것을 싣는다. 실제 기록의 꼴로 돌려, 산 기록과 죽은 기록(pid 가 없거나
    /// 다른 프로세스가 그 pid 를 다시 쓴 것)을 가르는지, 칸 id 를 `%N` 으로 뽑는지 잰다. 다른 tmux 서버에서 도는 산 세션의
    /// 칸은 `-` 다 — `%N` 은 서버마다 따로 세어, 그대로 내면 부르는 쪽 서버의 엉뚱한 칸에 친다. cmux 안에서 부르면 같은
    /// 칸에 surface 의 UUID 가 선다(moai-p5sz.7q3). 한 칸을 둘이 대면 둘 다 `-` 고, 산 줄이 하나도 없으면 아무 줄도 안
    /// 낸다(리뷰 moai-p5sz.tkn). 일곱째 칸 `saycode` 는 기록의 `entrypoint` 가 `remote_mobile` 인 세션의 표고, 그 세션은 칸이
    /// 늘 `-` 다 — 짝은 남의 프로세스 환경을 안 읽는다(moai-l244, develop 머지).
    #[test]
    #[cfg(unix)]
    fn the_session_map_reads_the_records() {
        assert!(tmux().contains(SESSIONS), "tmux 스킬이 짝을 그대로 안 싣는다");
        assert!(cmux().contains(SESSIONS), "cmux 스킬이 짝을 그대로 안 싣는다");
        assert!(recover().contains(SESSIONS), "되살리기 스킬이 짝을 그대로 안 싣는다");
        assert!(saycode().contains(SESSIONS), "Saycode 스킬이 짝을 그대로 안 싣는다");
        // 짝은 남의 프로세스 환경을 안 읽는다 — 자동 모드의 분류기가 그것을 비밀 뒤지기로 막는다(moai-p5sz.7q3). Saycode 의
        // 표도 환경(`APLUS_SESSION_ID`)이 아니라 기록에서 읽는다(moai-l244).
        for needle in ["/environ", "eww", "APLUS_SESSION_ID"] {
            assert!(!SESSIONS.contains(needle), "짝이 남의 프로세스 환경을 읽는다 — {needle}");
        }
        // 글도 그것을 이른다 — 칸을 나눠 쥔 줄은 둘 다 놔두고, Saycode 세션은 칸이 아니라 Saycode 로 몬다(moai-l244).
        let text = tmux();
        assert!(
            text.contains("**A pane two alive rows name belongs to neither**"),
            "tmux 스킬이 나눠 쥔 칸을 안 이른다"
        );
        assert!(
            text.contains("**A session Saycode's daemon started has no pane**"),
            "tmux 스킬이 데몬이 띄운 세션의 칸을 믿는다"
        );
        assert!(
            text.contains("**A row whose `saycode` is not `-` is a Saycode session.**")
                && text.contains("`moai-saycode`"),
            "tmux 스킬이 Saycode 세션을 칸으로 몬다"
        );
        for skill in [tmux(), cmux(), recover(), saycode()] {
            assert!(
                skill.contains("state  name  pane  status  cwd  sessionId  saycode"),
                "짝의 머리가 일곱 칸이 아니다"
            );
        }
        // 이름과 Saycode id 를 잇는 짝은 없다 — 어느 글도 남의 환경에서 id 를 읽으라고 안 가르친다.
        for skill in [tmux(), cmux(), recover(), saycode(), supervise(), worker(), worker_branches()] {
            assert!(
                !skill.contains("APLUS_SESSION_ID") && !skill.contains("ps eww"),
                "글이 남의 프로세스 환경을 읽으라고 가르친다"
            );
        }
        assert!(SESSIONS.contains("procStart") && SESSIONS.contains("/proc/{pid}/stat"), "짝이 pid 재사용을 안 거른다");
        if tool("python3").is_none() {
            return; // python3 가 없는 기계 — 글만 잰다.
        }
        let s = crate::scratch::Scratch::new("tmux-session-map");
        let dir = s.path().join(".claude/sessions");
        std::fs::create_dir_all(&dir).unwrap();
        // 이 시험 프로세스는 살아 있다 — 그 시작 시각이 `procStart` 다. macOS 의 글은 빈칸을 둘로 늘려도 같은 시각이다.
        let me = std::process::id();
        let start = proc_start(me).replace(' ', "  ");
        let record = |pid: u32, start: &str, name: &str, tmux: Option<&str>| {
            let tmux = tmux.map_or(String::new(), |t| format!(r#","tmux":"{t}""#));
            format!(
                r#"{{"pid":{pid},"sessionId":"s-{name}","cwd":"/repo","kind":"interactive","procStart":"{start}","name":"{name}","status":"idle"{tmux}}}"#
            )
        };
        std::fs::write(dir.join("1.json"), record(me, &start, "here", Some("Shop Work:@16.%39"))).unwrap();
        std::fs::write(dir.join("2.json"), record(me, "1", "reused", Some("moai:@0.%4"))).unwrap();
        std::fs::write(dir.join("3.json"), record(me, &start, "plain", None)).unwrap();
        std::fs::write(dir.join("4.json"), "not json").unwrap();
        // Saycode 가 띄운 세션 — 기록의 `entrypoint` 가 `remote_mobile` 이다. 기록은 데몬을 띄운 쪽의 칸을 대지만 그 세션의
        // 표준 입력은 소켓이라, 혼자 그 칸을 대도 칸이 없다(리뷰 moai-l244). 일곱째 칸이 `saycode` 다.
        let remote = |pid: u32, start: &str, name: &str, tmux: Option<&str>| {
            record(pid, start, name, tmux)
                .replace(r#""kind":"interactive""#, r#""kind":"interactive","entrypoint":"remote_mobile""#)
        };
        std::fs::write(dir.join("5.json"), remote(me, &start, "lone", Some("moai:@1.%11"))).unwrap();
        // cmux 를 흉내 내는 `cmux` — 짝이 부르는 꼴 그대로일 때만 `top` 의 JSON 꼴(windows → workspaces → panes →
        // surfaces)을 내고, 이 시험 프로세스와 그 부모를 `CMUX-SURFACE-A` 에 둔다. 부모는 아래에서 한 탭을 둘이 대는 판에 쓴다.
        let parent = std::os::unix::process::parent_id();
        let bin = s.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let top = format!(
            r#"{{"windows":[{{"workspaces":[{{"panes":[{{"surfaces":[{{"id":"CMUX-SURFACE-B","ref":"surface:2","cmux_process_pids":[]}},{{"id":"CMUX-SURFACE-A","ref":"surface:3","cmux_process_pids":[{me},{parent}],"processes":[{{"pid":{me}}}]}}]}}]}}]}}]}}"#
        );
        let fake = format!("#!/bin/sh\n[ \"$*\" = '--json --id-format both top --all' ] || exit 1\necho '{top}'\n");
        std::fs::write(bin.join("cmux"), fake).unwrap();
        std::fs::set_permissions(bin.join("cmux"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let path = path_with(&bin);
        // 시험은 사람의 cmux 안에서 돌 수 있다 — 물려받은 `CMUX_SURFACE_ID` 는 늘 걷고, cmux 를 재는 판만 세운다.
        let map = |records: &std::path::Path, tmux: Option<&str>, cmux: bool| {
            let mut cmd = std::process::Command::new("sh");
            let shell = SESSIONS.replace("~/.claude/sessions", &records.display().to_string()).replace(
                "mine = os.environ.get(\"TMUX\")",
                "real_out = out\ndef out(*cmd, **env):\n    if cmd[0] == 'ps' and '-o' in cmd and 'ppid=' in cmd: return '1 shell'\n    return real_out(*cmd, **env)\nmine = os.environ.get(\"TMUX\")",
            );
            cmd.arg("-c").arg(shell).env_remove("CMUX_SURFACE_ID");
            match tmux {
                Some(t) => cmd.env("TMUX", t),
                None => cmd.env_remove("TMUX"),
            };
            if cmux {
                cmd.env("CMUX_SURFACE_ID", "CMUX-SURFACE-SUPERVISOR").env("PATH", &path);
            }
            cmd.output().unwrap()
        };
        let run_in = |tmux: Option<&str>, cmux: bool| {
            let out = map(&dir, tmux, cmux);
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap()
        };
        let run = |tmux: Option<&str>| run_in(tmux, false);
        assert_eq!(
            run(None),
            "alive\there\t%39\tidle\t/repo\ts-here\t-\n\
             dead\treused\t%4\tidle\t/repo\ts-reused\t-\n\
             alive\tplain\t-\tidle\t/repo\ts-plain\t-\n\
             alive\tlone\t-\tidle\t/repo\ts-lone\tsaycode\n",
            "짝의 줄 꼴이 바뀌었다"
        );
        // 부르는 쪽이 이 시험 프로세스와 다른 tmux 서버에 서 있다 — 산 세션의 칸은 `-`, 죽은 줄은 기록 그대로다.
        assert_eq!(
            run(Some("/nonexistent/moai-other-server,1,0")),
            "alive\there\t-\tidle\t/repo\ts-here\t-\n\
             dead\treused\t%4\tidle\t/repo\ts-reused\t-\n\
             alive\tplain\t-\tidle\t/repo\ts-plain\t-\n\
             alive\tlone\t-\tidle\t/repo\ts-lone\tsaycode\n",
            "다른 tmux 서버의 칸 id 를 그대로 낸다"
        );
        // cmux 안(tmux 밖)에서는 칸 자리에 그 세션이 도는 surface 의 UUID 가 선다. 기록에 `tmux` 가 선 세션은 tmux 안에서
        // 도는 것이라 cmux 로는 못 겨눈다 — `-` 다. 죽은 줄은 기록 그대로다.
        assert_eq!(
            run_in(None, true),
            "alive\there\t-\tidle\t/repo\ts-here\t-\n\
             dead\treused\t%4\tidle\t/repo\ts-reused\t-\n\
             alive\tplain\tCMUX-SURFACE-A\tidle\t/repo\ts-plain\t-\n\
             alive\tlone\t-\tidle\t/repo\ts-lone\tsaycode\n",
            "cmux 안에서 세션의 surface 를 못 찾았다"
        );
        // A single nested session must not claim the surface, even when no other row claims it.
        let nested = s.path().join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("1.json"), record(me, &start, "nested", None)).unwrap();
        // The map with `ps` answering from a made-up ancestry: each link is the pid asked and `<ppid> <comm>`.
        let me_pid = me.to_string();
        let walked = |links: &[(&str, &str)]| {
            let answers: String = links
                .iter()
                .map(|(pid, said)| format!("    if walk and cmd[2] == '{pid}': return '{said}'\n"))
                .collect();
            let override_ps = format!(
                "real_out = out\ndef out(*cmd, **env):\n    walk = cmd[0] == 'ps' and 'ppid=' in cmd\n{answers}    return real_out(*cmd, **env)\n"
            );
            let shell = SESSIONS
                .replace("~/.claude/sessions", &nested.display().to_string())
                .replace("mine = os.environ.get(\"TMUX\")", &(override_ps + "mine = os.environ.get(\"TMUX\")"));
            let out = std::process::Command::new("sh")
                .arg("-c")
                .arg(shell)
                .env_remove("TMUX")
                .env("CMUX_SURFACE_ID", "CMUX-SURFACE-SUPERVISOR")
                .env("PATH", &path)
                .output()
                .unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap()
        };
        for name in ["screen", "tmux", "zellij"] {
            assert_eq!(
                walked(&[(&me_pid, "999998 claude"), ("999998", &format!("999999 {name}")), ("999999", "1 shell")]),
                "alive\tnested\t-\tidle\t/repo\ts-nested\t-\n",
                "{name}"
            );
        }
        // cmux app is the boundary: an outer multiplexer must not hide a normal tab.
        // A multiplexer below the same boundary must still suppress its surface.
        for (outer, app) in [("screen", "cmux"), ("tmux", "cmux DEV")] {
            for inner in [None, Some("screen"), Some("tmux"), Some("zellij")] {
                let below = format!("999997 {}", inner.unwrap_or("zsh"));
                let bundle = format!("999998 /Applications/{app}.app/Contents/MacOS/{app}");
                let surface = if inner.is_some() { "-" } else { "CMUX-SURFACE-A" };
                assert_eq!(
                    walked(&[
                        (&me_pid, "999996 claude"),
                        ("999996", &below),
                        ("999997", &bundle),
                        ("999998", &format!("999999 {outer}")),
                        ("999999", "1 shell"),
                    ]),
                    format!("alive\tnested\t{surface}\tidle\t/repo\ts-nested\t-\n"),
                    "outer={outer}, inner={inner:?}"
                );
            }
        }
        // An ancestor `ps` cannot read leaves the walk unproven, so the surface is withheld.
        assert_eq!(
            walked(&[(&me_pid, "999998 claude"), ("999998", "")]),
            "alive\tnested\t-\tidle\t/repo\ts-nested\t-\n",
            "an unreadable ancestor still gave the surface"
        );
        // tmux 를 cmux 안에서 돌리면 둘 다 선다 — 그 셸에서 친 것은 tmux 로 가니 tmux 의 짝이 이긴다.
        assert_eq!(
            run_in(Some("/nonexistent/moai-other-server,1,0"), true),
            run(Some("/nonexistent/moai-other-server,1,0")),
            "tmux 안의 감독에게 cmux 의 surface 를 냈다"
        );
        // `cmux claude-teams` 가 세우는 가짜 `$TMUX` 는 tmux 가 아니다 — cmux 갈래를 탄다(moai-xpa8.1vt).
        assert_eq!(
            run_in(Some("/tmp/cmux-claude-teams/WS-UUID,WIN-UUID,6958867214691921188"), true),
            run_in(None, true),
            "cmux 의 가짜 TMUX 를 tmux 로 읽었다"
        );
        // `claude-teams` 로 띄운 세션의 기록은 그 shim 이 답한 가짜 `tmux` 를 든다 — 진짜 tmux 꼴이 아니니 없는 것으로
        // 읽고, cmux 갈래에서 제 surface 를 받는다(moai-jn8d.mxb).
        let teams = s.path().join("teams");
        std::fs::create_dir_all(&teams).unwrap();
        let fake = "cmux:@6958867214691921188.%6958867214691921188";
        std::fs::write(teams.join("1.json"), record(me, &start, "plain", Some(fake))).unwrap();
        let out = map(&teams, None, true);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "alive\tplain\tCMUX-SURFACE-A\tidle\t/repo\ts-plain\t-\n",
            "claude-teams 의 가짜 tmux 를 든 세션에 surface 를 못 냈다"
        );
        let out = map(&teams, None, false);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "alive\tplain\t-\tidle\t/repo\ts-plain\t-\n",
            "claude-teams 의 가짜 tmux 를 칸으로 냈다"
        );
        // shim 의 답이 아닌 깨진 `tmux`(`:.`)는 tmux 에 섰을 수 있다 — cmux 갈래가 surface 를 안 댄다(리뷰 moai-jn8d.d79 6번).
        std::fs::write(teams.join("1.json"), record(me, &start, "plain", Some(":."))).unwrap();
        let out = map(&teams, None, true);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "alive\tplain\t-\tidle\t/repo\ts-plain\t-\n",
            "꼴이 깨진 tmux 를 든 세션에 surface 를 냈다"
        );
        // 한 탭을 둘이 대면 둘 다 `-` 다 — 다리는 물려받은 환경뿐이라(cmux 탭 안의 zellij·screen) 그 탭에 친 것은 앞에 선
        // 세션 하나에만 간다. `bg` 기록은 띄운 세션의 탭을 물려받을 뿐 그 입력을 받지 않아 탭을 안 대고, 대는 쪽도 막지 않는다.
        let shared = s.path().join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        let theirs = proc_start(parent);
        std::fs::write(shared.join("1.json"), record(me, &start, "plain", None)).unwrap();
        std::fs::write(shared.join("2.json"), record(parent, &theirs, "job", None).replace("interactive", "bg"))
            .unwrap();
        let out = map(&shared, None, true);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "alive\tplain\tCMUX-SURFACE-A\tidle\t/repo\ts-plain\t-\n\
             alive\tjob\t-\tidle\t/repo\ts-job\t-\n",
            "bg 기록이 탭을 댔거나 대는 세션을 막았다"
        );
        std::fs::write(shared.join("3.json"), record(parent, &theirs, "twin", None)).unwrap();
        let out = map(&shared, None, true);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "alive\tplain\t-\tidle\t/repo\ts-plain\t-\n\
             alive\tjob\t-\tidle\t/repo\ts-job\t-\n\
             alive\ttwin\t-\tidle\t/repo\ts-twin\t-\n",
            "한 탭을 둘이 대는데 한쪽에 그 탭을 냈다"
        );
        // 산 줄이 하나도 없으면 — 부르는 세션 제 기록까지 `dead` 로 읽히면 — 이 셸은 시작 시각을 못 읽는 것이다. 아무 줄도
        // 안 내고 0 아닌 코드로 끝난다: 그 판의 `dead` 를 믿은 되살리기가 산 세션을 한 번 더 띄운다.
        let blind = s.path().join("blind");
        std::fs::create_dir_all(&blind).unwrap();
        std::fs::write(blind.join("1.json"), record(me, "1", "reused", None)).unwrap();
        let out = map(&blind, None, false);
        assert!(!out.status.success() && out.stdout.is_empty(), "산 줄 없이 죽은 줄을 믿으라고 냈다");
        assert!(String::from_utf8_lossy(&out.stderr).contains("act on no row"), "왜 아무 줄도 없는지 안 댔다");
        // 부르는 쪽 서버의 칸에서 실제로 도는 프로세스는 그 칸을 받는다 — 칸의 tty 와 프로세스의 tty 가 같다. 시험 서버는
        // 제 소켓(`-S`)으로 따로 띄운다: 사람의 서버에 붙지 않는다. 소켓은 짧은 자리에 둔다 — macOS 의 소켓 경로는 103
        // 바이트까지라, `TMPDIR`(`/var/folders/…`) 밑의 스크래치 이름에 붙이면 숫자 한 자리에 `new-session` 이 넘친다.
        let short = crate::scratch::Scratch::in_place(std::path::Path::new("/tmp"), "sm");
        let sock = short.path().join("tmux.sock");
        // 사람의 `~/.tmux.conf` 는 안 읽는다(`-f /dev/null`) — 그 설정의 플러그인(tmux-continuum 의 되살리기)과
        // `run-shell`·훅이 시험 서버 안에서 돌아, 저장해 둔 세션을 거기 되살렸다가 `kill-server` 로 함께 죽인다.
        let tmux = |args: &[&str]| {
            std::process::Command::new("tmux")
                .args(["-f", "/dev/null", "-S"])
                .arg(&sock)
                .args(args)
                .env_remove("TMUX")
                .output()
        };
        if !tmux(&["-V"]).is_ok_and(|o| o.status.success()) {
            return; // tmux 가 없는 기계 — 남의 서버를 거르는 것까지만 잰다.
        }
        // **cmux 의 가짜 `$TMUX` 아래에서는 띄우지 않는다**(리뷰 moai-xpa8.yv6) — `cmux claude-teams` 의 `PATH` 에 선 `tmux`
        // 는 cmux 의 shim 이라 `-S`·`-f` 를 버리고 `new-session` 을 사람의 cmux 에 워크스페이스로 세운다. `-V` 에도 "tmux 3.4"
        // 로 답해 위의 문지기를 지난다. 그 판은 남의 서버를 거르는 것까지만 잰다.
        if std::env::var("TMUX").is_ok_and(|t| t.starts_with(crate::skill::CMUX_STAND_IN)) {
            return;
        }
        struct Server<'a>(&'a dyn Fn(&[&str]) -> std::io::Result<std::process::Output>);
        impl Drop for Server<'_> {
            fn drop(&mut self) {
                let _ = (self.0)(&["kill-server"]);
            }
        }
        let started = tmux(&["new-session", "-d", "-s", "map", "sleep 60"]).unwrap();
        assert!(started.status.success(), "{}", String::from_utf8_lossy(&started.stderr));
        let _server = Server(&tmux);
        let shown = tmux(&["display", "-p", "-t", "map", "#{pane_id} #{pane_pid} #{pid}"]).unwrap();
        let shown = String::from_utf8(shown.stdout).unwrap();
        let [pane, pane_pid, server]: [&str; 3] = shown.split_whitespace().collect::<Vec<_>>().try_into().unwrap();
        let pane_pid: u32 = pane_pid.parse().unwrap();
        let pane_start = proc_start(pane_pid);
        let at = format!("map:@0.{pane}");
        std::fs::write(dir.join("6.json"), record(pane_pid, &pane_start, "worker", Some(&at))).unwrap();
        // 죽은 줄은 칸을 나눠 쥔 것으로 안 센다. 데몬이 띄운 세션은 tty 가 그 칸과 같아도 칸이 없고(그 칸은 데몬을 띄운
        // 쪽의 것이다), 그래서 칸을 나눠 쥔 것으로도 안 센다 — `worker` 의 칸은 그대로다(moai-l244).
        std::fs::write(dir.join("7.json"), record(pane_pid, "1", "ghost", Some(&at))).unwrap();
        std::fs::write(dir.join("8.json"), remote(pane_pid, &pane_start, "daemon", Some(&at))).unwrap();
        let sock_tmux = format!("{},{server},0", sock.display());
        let rows = |tail: &str| {
            format!(
                "alive\there\t-\tidle\t/repo\ts-here\t-\n\
                 dead\treused\t%4\tidle\t/repo\ts-reused\t-\n\
                 alive\tplain\t-\tidle\t/repo\ts-plain\t-\n\
                 alive\tlone\t-\tidle\t/repo\ts-lone\tsaycode\n{tail}"
            )
        };
        assert_eq!(
            run(Some(&sock_tmux)),
            rows(&format!(
                "alive\tworker\t{pane}\tidle\t/repo\ts-worker\t-\n\
                 dead\tghost\t{pane}\tidle\t/repo\ts-ghost\t-\n\
                 alive\tdaemon\t-\tidle\t/repo\ts-daemon\tsaycode\n"
            )),
            "부르는 쪽 서버의 칸에서 도는 세션의 칸을 못 찾았다"
        );
        // 두 산 줄이 한 칸을 대면 어느 쪽 것도 아니다 — 둘 다 `-` 다. 제 `TMUX_PANE` 을 물려주는 감싸개가 띄운 세션이다.
        std::fs::write(dir.join("9.json"), record(pane_pid, &pane_start, "twin", Some(&at))).unwrap();
        assert_eq!(
            run(Some(&sock_tmux)),
            rows(&format!(
                "alive\tworker\t-\tidle\t/repo\ts-worker\t-\n\
                 dead\tghost\t{pane}\tidle\t/repo\ts-ghost\t-\n\
                 alive\tdaemon\t-\tidle\t/repo\ts-daemon\tsaycode\n\
                 alive\ttwin\t-\tidle\t/repo\ts-twin\t-\n"
            )),
            "두 산 줄이 대는 칸을 한쪽에 냈다"
        );
    }

    /// 프로세스 `pid` 의 시작 시각을 Claude Code 가 기록의 `procStart` 에 적는 꼴로 — 리눅스는 `/proc/<pid>/stat` 의
    /// 22번째 칸, `/proc` 가 없는 macOS 는 `LC_ALL=C TZ=UTC ps -o lstart=` 의 글(2026-10-11 실제 기록과 견줘 잼).
    #[cfg(unix)]
    fn proc_start(pid: u32) -> String {
        match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => stat[stat.rfind(')').unwrap() + 2..].split_whitespace().nth(19).unwrap().to_string(),
            Err(_) => {
                let out = std::process::Command::new("ps")
                    .args(["-p", &pid.to_string(), "-o", "lstart="])
                    .env("LC_ALL", "C")
                    .env("TZ", "UTC")
                    .output()
                    .unwrap();
                String::from_utf8(out.stdout).unwrap().trim().to_string()
            }
        }
    }

    /// 글이 가르치는 `tmux` 줄을 세며 하나하나 잰다 — 칸을 `-t` 로 겨누거나, 칸을 안 건드리는 읽기(`show`·`list-panes`)·
    /// 테두리 둘을 쓰는 `set -g`·버퍼에 싣는 `load-buffer` 중 하나이고, `kill-*` 이 아니고, 하위 명령 앞에 서버를 고르는
    /// 깃발이 없다. `moai-tmux` 와 `moai-recover` 가 같은 잣대로 잰다 — 둘 다 사람의 tmux 서버에 친다.
    fn tmux_calls(text: &str) -> usize {
        let mut calls = 0;
        // 짝의 파이썬은 `tmux = r.get(…)` 처럼 낱말 `tmux` 로 여는 줄을 든다 — 명령이 아니라 빼고 센다.
        for line in text.replace(SESSIONS, "").lines() {
            let spans: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
            let commands = std::iter::once(line.trim()).chain(spans.iter().copied());
            for cmd in commands.filter(|c| c.starts_with("tmux ")) {
                calls += 1;
                let words: Vec<&str> = cmd.split_whitespace().collect();
                assert!(!words[1].starts_with("kill"), "tmux 스킬이 kill 을 가르친다 — {cmd}");
                let free = matches!(words[1], "show" | "load-buffer" | "list-panes")
                    || (words[1] == "set" && words.get(3).is_some_and(|w| w.starts_with("pane-border-")));
                assert!(free || words.contains(&"-t"), "칸을 안 겨눈 tmux 줄 — {cmd}");
                // 하위 명령 앞의 깃발(`-L`·`-S`)이 서버를 고른다 — 뒤의 `-S` 는 `capture-pane` 의 시작 줄이다.
                assert!(!words[1].starts_with('-'), "하위 명령 앞에 깃발이 섰다 — {cmd}");
            }
        }
        calls
    }

    /// "하지 않는 것" 절이 죽이는 명령 넷과 헤드리스로 만드는 깃발 셋을 이름째 댄다.
    fn never_kills_nor_runs_headless(text: &str) {
        let never = &text[text.find("## What never happens").expect("하지 않는 것 절이 없다")..];
        let never = &never[..3 + never[3..].find("\n## ").unwrap()];
        for kill in ["`kill-server`", "`kill-session`", "`kill-pane`", "`pkill`"] {
            assert!(never.contains(kill), "하지 않는 것에 {kill} 가 없다");
        }
        for flag in ["`claude -p`", "`--dangerously-*`", "`--permission-mode`"] {
            assert!(never.contains(flag), "하지 않는 것에 {flag} 가 없다");
        }
    }

    /// **셸 하나를 터미널 스킬 셋 가운데 하나만 집는다**(moai-0gl4) — `cmux claude-teams` 감독이 herdr 안에서 돌면
    /// `HERDR_ENV=1` 이고 `$TMUX` 는 cmux 의 가짜(`/tmp/cmux-…`)인데, moai-cmux 가 herdr 앞에서 물러서자 아무 description 도 그것을
    /// 안 집었다(moai-fvy8.11g 4번). 셋의 description 에서 조건을 읽어 셸 — 맨 herdr, cmux 탭 안의 herdr, herdr 안의
    /// `claude-teams`, herdr 안의 진짜 tmux, 그리고 herdr 없는 셋 — 이 각각 정확히 하나에 닿는지 잰다. 조건 낱말을 모르면 붉다 —
    /// 새 말은 아래 `clauses` 표에 먼저 든다.
    #[test]
    fn exactly_one_terminal_skill_claims_each_shell() {
        struct Shell {
            name: &'static str,
            herdr_env: bool,
            cmux_surface: bool,
            tmux: Option<&'static str>,
            owner: &'static str,
        }
        let stand_in = "/tmp/cmux-claude-teams/WS,WIN,PANE";
        let real = "/tmp/tmux-1000/default,1234,0";
        let sh = |name, herdr_env, cmux_surface, tmux, owner| Shell { name, herdr_env, cmux_surface, tmux, owner };
        let shells = [
            sh("plain herdr", true, false, None, "moai-herdr"),
            sh("herdr in a cmux tab", true, true, None, "moai-herdr"),
            sh("cmux claude-teams inside herdr", true, true, Some(stand_in), "moai-herdr"),
            sh("real tmux inside herdr", true, false, Some(real), "moai-tmux"),
            sh("real tmux in a cmux tab", false, true, Some(real), "moai-tmux"),
            sh("plain cmux", false, true, None, "moai-cmux"),
            sh("cmux claude-teams", false, true, Some(stand_in), "moai-cmux"),
        ];
        // description 의 `(…)` 안 조건을 낱말 표로 읽는다 — 표에 없는 말이 서면 붉다.
        fn claims(skill: &str, text: &str, shell: &Shell) -> bool {
            let line = text.lines().find(|l| l.starts_with("description: ")).expect("description 이 없다");
            let at = line.find(" runs inside ").expect("description 에 `runs inside` 가 없다");
            let open = at + line[at..].find('(').expect("조건의 괄호가 없다");
            let cond = &line[open + 1..open + line[open..].find(')').expect("조건의 괄호가 닫히지 않는다")];
            let cond = cond.replace(" that cmux claude-teams sets", "");
            let real_tmux = shell.tmux.is_some_and(|t| !t.starts_with("/tmp/cmux-"));
            let clauses = [
                ("$TMUX is set and is not the /tmp/cmux- stand-in", real_tmux),
                ("$TMUX is not set or is the /tmp/cmux- stand-in", !real_tmux),
                ("CMUX_SURFACE_ID is set", shell.cmux_surface),
                ("HERDR_ENV is not 1", !shell.herdr_env),
                ("HERDR_ENV is 1", shell.herdr_env),
            ];
            let mut rest = cond.trim();
            let mut all = true;
            while !rest.is_empty() {
                rest = rest.trim_start_matches([',', ' ']);
                rest = rest.strip_prefix("and ").unwrap_or(rest);
                let Some((clause, value)) = clauses.iter().find(|(c, _)| rest.starts_with(c)) else {
                    panic!("{skill} 의 description 조건 `{rest}` 을 모른다");
                };
                all &= *value;
                rest = &rest[clause.len()..];
            }
            all
        }
        let (tmux, herdr, cmux) = (tmux(), herdr(), cmux());
        for shell in &shells {
            let claimed: Vec<&str> = [("moai-tmux", &tmux), ("moai-herdr", &herdr), ("moai-cmux", &cmux)]
                .into_iter()
                .filter(|(skill, text)| claims(skill, text, shell))
                .map(|(skill, _)| skill)
                .collect();
            assert_eq!(claimed, [shell.owner], "{} 를 집는 스킬이 {} 하나가 아니다", shell.name, shell.owner);
        }
        // 감독의 길잡이 글도 같은 말을 한다 — `HERDR_ENV` 가 `1` 이면 cmux 의 가짜 `$TMUX` 도 herdr 의 몫이다.
        let supervise = supervise();
        let head = &supervise[..supervise.find("## Before the round").unwrap()];
        for part in [
            "`HERDR_ENV` is not `1` and `$TMUX` is not, `moai-cmux`",
            "unless `HERDR_ENV` is `1`, and then it\nis `moai-herdr`",
            "`HERDR_ENV` is `1` and `$TMUX` is not set or is that stand-in, you run in herdr",
            "`$TMUX` is not set or is cmux's stand-in\n(`/tmp/cmux-…`), `moai-herdr`",
        ] {
            assert!(head.contains(part), "감독의 길잡이가 herdr 안의 claude-teams 를 herdr 몫으로 안 읽는다: {part}");
        }
        assert!(
            herdr.contains("a `cmux claude-teams`\nsupervisor inside herdr is yours"),
            "moai-herdr 가 claude-teams 를 안 집는다"
        );
        assert!(
            tmux.contains("or `moai-herdr`'s when `HERDR_ENV` is `1`"),
            "moai-tmux 가 가짜 TMUX 의 herdr 갈래를 안 댄다"
        );
        assert!(
            tmux.contains("or, inside cmux or herdr, through `moai-cmux` or `moai-herdr`"),
            "moai-tmux 의 `$TMUX` 없는 문장이 herdr 를 안 댄다"
        );
        assert!(
            cmux.contains("is not set or is that stand-in, a herdr\nrun in a cmux tab included"),
            "moai-cmux 의 herdr 문장이 가짜 TMUX 까지 herdr 로 읽지 않는다"
        );
        assert!(
            cmux.contains("A real tmux inside herdr (any other `$TMUX`) is `moai-tmux`'s."),
            "moai-cmux 의 herdr 문장이 herdr 안의 진짜 tmux 를 tmux 몫으로 안 가른다"
        );
    }

    /// **`moai-herdr` 는 이름 댄 칸만 만지고, 읽기 전용 목록 말고는 칸 없이 부르지 않는다**(2026-12-01 사용자 결정,
    /// moai-hjy0) — herdr 는 칸을 안 대는 명령이 사람 앞의 칸(UI 포커스 칸)에 가고, 맨 `herdr` 는 TUI 를 띄운다. 그래서 글의
    /// `herdr` 줄은 칸 id(`<pane>`·`"$HERDR_PANE_ID"`·`--current`)를 대거나 읽기 전용 목록(`agent list`·`--version`)이어야 한다.
    /// 닫기·멈추기·포커스·통합·설정은 "What never happens" 에만 서고 `send-text`·`send-keys` 는 Codex 절에만 선다.
    #[test]
    fn the_herdr_skill_touches_only_named_panes() {
        let text = herdr();
        let never = section(&text, "## What never happens");
        // Codex 절은 `send-text`·`send-keys` 를 한 자리(비우기)에 든다 — 그 두 낱말은 그 절 밖에 안 선다. 절은 아래
        // `the_herdr_skill_runs_codex_workers_with_the_shared_checks` 가 따로 잰다.
        let codex_part = section(&text, "## Codex workers");
        let rest = text.replace(SESSIONS, "").replace(never, "");
        let rest_without_codex = rest.replace(codex_part, "");
        // **허용 목록이다**(리뷰 moai-hjy0.yey.bi0) — 쓰는 낱말 쌍은 이 열이다. 글의 어디서든 `herdr` 다음에
        // 하위 명령 낱말이 오면 그 쌍을 잰다 — 들여 쓴 줄·울타리·목록 안·백틱 안·이어진 줄(`\` 로 끝나는 줄은 다음 줄과 한 줄로
        // 잰다)·경로(`/…/herdr`, `\herdr`)·`{herdr` 를 가리지 않는다. 칸을 대는 줄은 `<pane>`·`<new-pane>`·`"$HERDR_PANE_ID"`·
        // `--current` 를 든다. 열기(`split`·`agent start`)는 멤버 2(moai-hjy0.f4t)가 넓혔고, 그 줄의 깃발은 아래 "새 칸" 단락이
        // 따로 잰다. 이름표(`pane rename`)와 치기(`agent prompt`)는 멤버 3(moai-hjy0.hyp)이 넓혔고 그 줄은 "일꾼 칸에 치는 절" 단락이
        // 잰다. `run` 은 여전히 안 서고, `send-text`·`send-keys` 는 Codex 절(w00)에만 선다.
        let allowed: [&[&str]; 16] = [
            &["--version"],
            &["pane", "layout"],
            &["pane", "list"],
            &["pane", "send-text"],
            &["pane", "send-keys"],
            &["pane", "split"],
            &["agent", "start"],
            &["agent", "list"],
            &["agent", "get"],
            &["pane", "get"],
            &["pane", "read"],
            &["pane", "process-info"],
            &["pane", "current"],
            &["pane", "rename"],
            &["agent", "prompt"],
            &["agent", "wait"],
        ];
        let mut calls = 0;
        let verbs = HERDR_VERBS;
        // 줄 끝의 `\` 는 다음 줄과 한 줄이다 — 이어 쓰면 뒤 줄의 `herdr` 줄이 첫 줄의 깃발 검사를 피하지 못한다.
        let joined = format!("{HERDR_EMPTY_BOX}\n{rest}").replace("\\\n", " ");
        for line in joined.lines() {
            // 쉘 구분자(`&&`·`||`·`;`·`|`·`$(`·백틱)로 토막 내고, 낱말 `herdr` 가 어디 서든 그 뒤 토막 끝까지를 잰다.
            // 글 가운데의 "herdr's pane" 은 낱말이 `herdr` 가 아니라 명령이 아니다. 낱말 앞의 경로(`/usr/bin/herdr`·`\herdr`)와
            // 여는 괄호·중괄호(`{herdr`)는 떼고 센다.
            let cut = line
                .replace("&&", " ; ")
                .replace("||", " ; ")
                .replace(['|', ';', '`', ')'], " ; ")
                .replace("$(", " ; ");
            let words: Vec<&str> = cut.split_whitespace().collect();
            let is_herdr =
                |w: &str| w.trim_matches(|c| "\"'(*{".contains(c)).rsplit(['/', '\\']).next() == Some("herdr");
            for at in (0..words.len()).filter(|&at| is_herdr(words[at])) {
                let sub: Vec<&str> = words[at + 1..].iter().copied().take_while(|w| *w != ";").collect();
                // `herdr answers …` 같은 글은 낱말 둘째가 하위 명령이 아니라 거른다.
                let head = sub.first().copied().unwrap_or("");
                if !(verbs.contains(&head) || head.starts_with("--")) {
                    continue;
                }
                calls += 1;
                assert!(allowed.iter().any(|a| sub.starts_with(a)), "허용 목록에 없는 herdr 줄 — {line}");
                let list = sub == ["agent", "list"] || sub == ["pane", "list"];
                let named =
                    sub.iter().any(|w| matches!(*w, "<pane>" | "<new-pane>" | "\"$HERDR_PANE_ID\"" | "--current"));
                assert!(list || sub == ["--version"] || named, "칸을 안 겨눈 herdr 줄 — {line}");
                // 이름표·치기는 일꾼 칸(`<pane>`)에만 간다 — 감독 칸(`"$HERDR_PANE_ID"`)은 읽고 쪼개는 데만 쓴다. `--current` 는
                // 사람 앞의 칸이라 여기서는 칸을 댄 것으로 안 센다(리뷰 moai-hjy0.hyp.g5h).
                let types = sub.starts_with(&["pane", "send-text"]) || sub.starts_with(&["pane", "send-keys"]);
                if sub.starts_with(&["pane", "rename"]) || sub.starts_with(&["agent", "prompt"]) || types {
                    assert!(!sub.contains(&"\"$HERDR_PANE_ID\""), "감독 제 칸에 이름표를 달거나 친다 — {line}");
                    assert!(sub.contains(&"<pane>"), "일꾼 칸(`<pane>`)을 안 대고 이름표를 달거나 친다 — {line}");
                }
            }
        }
        assert!(calls >= 7, "herdr 스킬의 명령을 못 셌다 — {calls}");
        for gone in ["--focus", "herdr integration", "herdr config", "herdr update"] {
            assert!(!rest.contains(gone), "하지 말라는 절 밖에 {gone} 가 선다");
        }
        for gone in ["send-keys", "send-text"] {
            assert!(!rest_without_codex.contains(gone), "하지 말라는 절과 Codex 절 밖에 {gone} 가 선다");
        }
        for gone in [
            "`claude -p`",
            "`--dangerously-*`",
            "`--permission-mode`",
            "`pane close`",
            "`tab close`",
            "`workspace close`",
            "`server stop`",
            "`session stop`",
            "`session delete`",
            "`herdr update`",
            "`--focus`",
            "`move`",
            "`swap`",
            "`zoom`",
            "`resize`",
            "`herdr integration install`",
            "`herdr config`",
            "`server reload-config`",
            "`channel`",
            "`send-keys`",
            "`tab rename`",
            "`workspace rename`",
            "`agent rename`",
        ] {
            assert!(never.contains(gone), "하지 않는 것에 {gone} 가 없다");
        }
        assert!(never.contains("`worker-<n>` of an agent you start"), "에이전트 이름을 지을 길이 막혀 있다");
        assert!(never.contains("Never your own pane (`$HERDR_PANE_ID`)"), "제 칸에 친다는 말이 안 막혀 있다");
        assert!(never.contains("never a pane of another\n  repository"), "다른 저장소의 칸을 막지 않는다");
        // 판은 처음에 한 번 잰다 — 판을 재는 줄의 오류는 판에 대해 아무것도 말하지 않는다.
        let version = section(&text, "## First, the version");
        assert!(
            version.contains("    herdr --version\n    herdr pane current --current") && version.contains("0.8.0"),
            "판을 안 잰다"
        );
        assert!(version.contains("that says nothing about the version"), "판을 재는 줄의 오류를 옛 판으로 읽는다");
        // 짝은 세션 id 하나로만 잇는다 — 제목·cwd·이름으로 잇지 않고, 겹치거나 없는 칸은 칸이 없다.
        let pair = section(&text, "## Which pane is which worker");
        for part in [
            "`agent_session.value` equals that row's `sessionId`",
            "Never by title, by `cwd`",
            "two panes both claim has no pane",
            "A pane with no `agent_session` has no pair",
            "**Ignore the `pane` column**",
            "in **every** workspace",
        ] {
            assert!(pair.contains(part), "칸 찾기에 `{part}` 가 없다");
        }
        assert!(
            super::herdr().contains("Read `../moai-supervise/references/session-map.md`"),
            "짝을 세션 지도 곁 파일로 안 보낸다"
        );
        // 빈 입력 칸의 잣대 — 넷이 다 서야 하고, 지도를 다시 돌려 짝을 새로 본다.
        assert!(text.contains(HERDR_EMPTY_BOX), "빈 입력 칸의 잣대를 그대로 안 싣는다");
        for part in [
            "`scroll.offset_from_bottom` is `0`",
            "`agent` is `claude`",
            "`idle` or `done`",
            "`blocked`",
            "`unknown`",
            "`working`",
            "`agent_session.value` is that row's `sessionId`",
            "`foreground_processes[0].name`",
            "A shell there means Claude Code ended",
            "`❯`",
            "SGR `2`",
            "still\nreads that session `alive`",
            "if you cannot tell the placeholder from their draft, it is theirs",
        ] {
            assert!(HERDR_EMPTY_BOX.contains(part), "빈 입력 칸의 잣대에 `{part}` 가 없다");
        }
        assert!(text.contains("**Then do not type. Tell the person"), "빈 입력 칸이 아닐 때 안 멈춘다");
        // 표식과 차례 — tmux 가 이기고, cmux 는 herdr 안에서 물러선다.
        assert!(
            text.contains("`HERDR_ENV` is `1` in its shell and `$TMUX` is not set or is cmux's stand-in"),
            "표식이 글에 없다"
        );
        assert!(text.contains("that is `moai-tmux`, and none of this applies"), "tmux 가 이긴다는 말이 없다");
        assert!(cmux().contains("`HERDR_ENV` is `1` in its shell"), "moai-cmux 가 herdr 안에서 물러서지 않는다");
        // 머리의 description 도 몸과 같은 말을 한다 — `cmux claude-teams` 의 가짜 `$TMUX` 라도 `HERDR_ENV` 가 `1` 이면 herdr 의 몫이다.
        let head = cmux();
        let description =
            head.lines().find(|l| l.starts_with("description: ")).expect("moai-cmux 의 description 이 없다");
        assert!(
            description.contains("HERDR_ENV is not 1, and $TMUX is not set or is the /tmp/cmux- stand-in"),
            "moai-cmux 의 description 이 herdr 안의 claude-teams 를 cmux 의 몫으로 읽는다"
        );
        assert!(!description.contains("neither $TMUX nor HERDR_ENV=1 is, or"), "옛 description 의 조건이 남았다");
        assert!(
            cmux().contains("that is `moai-herdr`, and none of this applies either"),
            "cmux 스킬이 herdr 를 안 가린다"
        );
        assert!(tmux().contains("starts with `/tmp/cmux-`"), "tmux 스킬의 cmux 가짜 TMUX 가 사라졌다");
        // 일꾼의 칸에 치는 곳은 둘이고(비우기·못 간 메시지), 이름표는 한 곳이다 — 아래 `the_herdr_skill_types_only_into_checked_panes`
        // 가 각 절을 잰다.
        assert!(
            text.contains("**This skill types into a worker's pane in two places only**"),
            "치는 곳이 둘뿐이라는 말이 없다"
        );
        assert!(!text.contains("types into no worker's pane"), "옛 말(아무것도 안 친다)이 남았다");
    }

    /// **새 일꾼 칸은 물은 뒤에만, 한 번 묻고, 감독 칸을 쪼개되 포커스를 안 뺏는다**(2026-12-01 사용자 결정, moai-hjy0).
    /// `pane split` 에 `--pane` 이 없으면 UI 가 포커스한 칸 — 사람의 칸일 수 있다 — 이 쪼개진다. `claude` 를 띄우는 줄은 하나고
    /// `--` 뒤에는 `--model <model>` 뿐이다. 거절되면 더 열지 않고 연 칸을 닫지 않는다. 감독 글이 대는 절 이름은 이 스킬에 서 있다.
    #[test]
    fn the_herdr_skill_opens_worker_panes_only_after_asking() {
        let text = herdr();
        let open = section(&text, "## No idle worker left");
        assert!(open.contains("ask the person **once**") && open.contains("only on their yes"), "묻지 않고 칸을 연다");
        assert!(open.contains("how many — one question covers several"), "몇 칸인지를 한 번에 안 묻는다");
        // 쪼개는 줄은 하나고 셋이 다 선다 — 감독 칸을 겨누고, 포커스를 안 뺏고, 뿌리에서 연다.
        let splits: Vec<&str> = text.lines().filter(|l| l.contains("herdr pane split")).collect();
        assert_eq!(splits.len(), 1, "쪼개는 줄이 하나가 아니다 — {splits:?}");
        assert_eq!(
            splits[0].trim(),
            "herdr pane split --pane \"$HERDR_PANE_ID\" --direction <direction> --cwd \"<root>\" --no-focus",
            "쪼개는 줄이 감독 칸·방향·뿌리·포커스 안 뺏기를 다 안 든다"
        );
        // `--focus` 는 서지 않는다 — `--no-focus` 를 빼고도 남으면 붉다(`focus` 하위 명령은 허용 목록이 막는다).
        let rest = text.replace(section(&text, "## What never happens"), "");
        assert!(!rest.replace("--no-focus", "").contains("--focus"), "열기 절에 `--focus` 가 선다");
        // 방향은 감독 칸의 크기로 고른다 — 읽기 전용 줄 하나.
        // 방향을 읽는 줄은 글자째 고정한다 — `.result.layout.area`(탭 전체)로 돌아가면 첫 쪼갬만 맞고 이어지는 칸은 다 `right` 가 된다
        // (멤버 2 의 첫 검증 FAIL, moai-hjy0.f4t.mhm).
        assert!(
            open.contains(
                "    herdr pane layout --pane \"$HERDR_PANE_ID\" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'"
            ),
            "방향을 감독 칸의 rect 로 안 고른다"
        );
        assert!(!open.contains("jq '.result.layout.area"), "방향을 탭 전체의 area 로 고른다");
        // 줄이 아무것도 안 찍으면 짐작하지 않고 `down` 으로 가며 사람에게 말한다.
        assert!(
            open.contains("If it prints\n   nothing")
                && open.contains("use `down`")
                && open.contains("that you could not read your pane's size"),
            "방향 줄이 빈손일 때의 길이 없다"
        );
        // `$HERDR_PANE_ID` 가 비면 칸을 안 댄 쪼갬이 사람 앞의 칸에 가니, 아무것도 안 열고 사람에게 말한다(리뷰 moai-hjy0.hyp.gkv).
        assert!(
            open.contains("**If `$HERDR_PANE_ID` is unset, open nothing**")
                && open.contains("there is no pane of yours to split"),
            "`$HERDR_PANE_ID` 가 비었을 때 칸을 안 열고 말하는 길이 없다"
        );
        assert!(
            open.contains("`rect` is your pane's size") && open.contains("not `result.layout.area`"),
            "탭 전체의 area 로 고른다"
        );
        assert!(open.contains("`right` when `width` is at least twice `height`"), "방향의 잣대가 없다");
        assert!(open.contains("`.result.pane.pane_id`"), "새 칸의 id 를 어디서 읽는지 없다");
        // `claude` 를 띄우는 줄은 하나고, `--` 뒤의 깃발은 모델 하나다.
        let starts: Vec<&str> = open.lines().filter(|l| l.contains("herdr agent start")).collect();
        assert_eq!(starts.len(), 1, "claude 를 띄우는 줄이 하나가 아니다 — {starts:?}");
        assert_eq!(
            starts[0].trim(),
            "herdr agent start <name> --kind claude --pane <new-pane> -- --model <model>",
            "띄우는 줄에 다른 깃발이 섰다"
        );
        assert!(!text.lines().any(|l| l.trim_start().starts_with("claude ")), "claude 를 맨 줄로도 띄운다");
        assert!(open.contains("**Nothing else after `--`:**"), "`--` 뒤에 모델 말고 못 둔다는 말이 없다");
        // 이름은 herdr 의 에이전트 이름이다 — ListAgents 의 이름과 갈리고, 산 에이전트와 겹치지 않는다.
        assert!(open.contains("`worker-<n>`") && open.contains("not its\n   `ListAgents` name"), "이름의 꼴이 없다");
        assert!(open.contains(".result.agents[].name // empty"), "겹치지 않는 이름을 어디서 보는지 없다");
        // 기다림을 늘리지 않고, 거절되면 더 안 열고, 연 칸을 안 닫는다.
        assert!(open.contains("**never lengthen it with `--timeout`**"), "시간을 늘려 기다린다");
        assert!(!open.contains("--timeout 3") && !open.contains("sleep"), "기다림 루프가 선다");
        assert!(open.contains("**If herdr refuses**") && open.contains("open no more"), "거절된 뒤에도 연다");
        assert!(open.contains("do not\ntry the same pane again"), "거절된 칸에 또 시도한다");
        assert!(open.contains("Close nothing:") && open.contains("is theirs to close"), "연 칸을 닫는다");
        assert!(
            open.contains("is theirs to answer: tell them which pane it is"),
            "새 칸에 선 물음을 사람에게 안 넘긴다"
        );
        // 새 줄은 다른 일꾼과 같다.
        assert!(open.contains("a worker like any other (the\nsupervisor's 2)"), "새 일꾼을 보통 일꾼으로 안 본다");
        // **감독 글이 대는 절은 이 스킬에 서 있다**, 그리고 감독 글에 herdr 명령은 없다.
        let supervise = supervise();
        let mut named = 0;
        for piece in supervise.split("`moai-herdr`, ").skip(1) {
            // `"절"` 하나, 또는 `"절" and "절"` — 그 뒤의 따옴표는 다른 글이다. 줄바꿈이 낀 이름은 한 칸으로 읽는다.
            let mut rest = piece;
            while let Some(after) = rest.strip_prefix('"') {
                let (heading, tail) = after.split_once('"').expect("닫는 따옴표가 없다");
                let heading = heading.replace('\n', " ");
                named += 1;
                assert!(
                    text.contains(&format!("\n## {heading}\n")),
                    "감독 글이 herdr 스킬에 없는 절 \"{heading}\" 을 댄다"
                );
                rest = tail.strip_prefix(" and ").unwrap_or("");
            }
        }
        // 감독의 2·3(둘)·4·5 가 이 스킬의 절을 댄다 — 다섯 자리다(tmux·cmux 와 같은 수).
        assert!(named >= 5, "감독 글이 herdr 스킬의 절을 다 안 댄다 — {named}");
        assert!(
            supervise
                .contains("inside herdr, whether to open new worker panes\n  (`moai-herdr`, \"No idle worker left\")"),
            "감독 글의 2 에 herdr 갈래가 없다"
        );
        assert!(
            supervise.contains("Outside tmux, cmux, herdr and\nSaycode the supervisor launches no session"),
            "감독 글이 herdr 밖에서도 세션을 연다는 말이다"
        );
        // 감독 글에는 herdr 명령이 한 줄도 없다 — 낱말 `herdr` 뒤에 하위 명령이나 깃발이 오면 붉다(줄바꿈은 한 칸으로 읽는다).
        // 감독 글이 `herdr pane rename` 같은 줄을 들면 herdr 없는 감독도 그 줄을 친다. SKILL.md 와 세션 곁 파일(herdr 문단이 선
        // 곳)을 다 훑는다 — `supervise_full()` 이 둘을 같이 든다. 경로(`/usr/bin/herdr`)는 뗀다.
        herdr_text_holds_no_command(&supervise_full());
        // 일꾼 회차가 실제로 읽는 줄여 쓴 감독 글과 Codex 곁 파일도 같다(리뷰 moai-hjy0.hyp.g5h 9).
        herdr_text_holds_no_command(&super::supervise());
        herdr_text_holds_no_command(&super::codex_worker_reference());
        herdr_text_holds_no_command(&super::worker());
        // 일꾼 글·`moai` 참고 글(CHEATSHEET 포함)도 같다 — 이 글들은 herdr 가 없는 에이전트(Codex·Antigravity)에도 심긴다.
        herdr_text_holds_no_command(&worker());
        herdr_text_holds_no_command(&reference());
    }

    /// 감독 글처럼 herdr 명령이 없어야 하는 글을 훑는다 — 낱말 `herdr` 뒤에 `herdr` 의 하위 명령이 오면 붉다. `pane`·`agent`·`tab`·
    /// `workspace` 는 글에서도 낱말이라("herdr pane from its session") 그 다음에 칸 id·깃발·하위 명령 낱말이 와야 명령이고, 나머지
    /// 하위 명령(`server`·`session`·`integration`·`config`·`channel`·`update`…)은 낱말 하나로 명령이다.
    fn herdr_text_holds_no_command(text: &str) {
        let flat = text.replace('\n', " ");
        let words: Vec<&str> = flat.split_whitespace().collect();
        let strip = |w: &str| w.trim_matches(|c: char| "`\"'(*{.,;:)".contains(c)).to_string();
        let subs = [
            "rename",
            "get",
            "read",
            "split",
            "layout",
            "process-info",
            "current",
            "list",
            "start",
            "prompt",
            "close",
            "send-keys",
            "send-text",
            "run",
            "focus",
            "stop",
            "delete",
            "create",
            "move",
            "swap",
            "zoom",
            "resize",
            "wait",
            "attach",
            "explain",
            "neighbor",
            "edges",
            "wait-output",
            "report-agent",
            "report-agent-session",
            "release-agent",
            "report-metadata",
            "install",
            "uninstall",
            "reload-config",
        ];
        for (at, word) in words.iter().enumerate() {
            let w = strip(word);
            // 경로(`/usr/bin/herdr`)와 `x=$(herdr …)` 의 앞머리를 뗀다.
            if w.rsplit(['/', '\\', '=', '$', '(']).next() != Some("herdr") {
                continue;
            }
            let next = words.get(at + 1).map_or(String::new(), |w| strip(w));
            let after = words.get(at + 2).map_or(String::new(), |w| strip(w));
            let wordy = ["pane", "agent", "tab", "workspace"].contains(&next.as_str());
            let command = next.starts_with("--")
                || (HERDR_VERBS.contains(&next.as_str())
                    && (!wordy || after.starts_with('<') || after.starts_with("--") || subs.contains(&after.as_str())));
            assert!(!command, "글이 herdr 명령을 든다 — herdr {next} {after}");
        }
    }

    /// **herdr 칸에 치는 글은 셋이고, 셋 다 사람의 것을 안 건드린다**(2026-12-01 사용자 결정, moai-hjy0). 이름표는 사람이 준
    /// 이름(`label` 은 herdr 가 누가 붙였는지 안 가린다)을 안 덮고 이름표 꼴일 때만 걷고, 바퀴에 한 번 묻는다. 비우기는 보고 확인·
    /// `idle`·빈 입력 칸 셋이 다 선 뒤에 한 번 치고 한 번 보며, 비운 뒤 짝이 새 세션 id 로 이어졌는지 본다. 못 간 메시지는
    /// `SendMessage` 가 실패했을 때만, 허락을 기다리는 메시지가 아니고, `from:` 줄을 마지막에 달아 `--wait`·`--` 없이 한 덩이로
    /// 넣는다(0.8.0 실기: `agent prompt` 는 `--` 를 모르는 깃발로 읽고, `-` 로 여는 글은 그대로 글이다).
    #[test]
    fn the_herdr_skill_types_only_into_checked_panes() {
        let text = herdr();
        // 이름표 — 바퀴마다 묻고, 사람이 붙인 이름은 안 덮고, 이름표 꼴이 아니면 안 걷는다. 탭·워크스페이스·에이전트 이름은 안 바꾼다.
        let label = section(&text, "## Label the pane");
        assert!(label.contains("**Ask the person once per round**"), "묻지 않고 이름표를 단다");
        assert!(label.contains("    herdr pane rename <pane> '<worker> <id>'\n"), "이름표 줄이 없다");
        assert!(label.contains("    herdr pane rename <pane> --clear\n"), "이름표를 안 걷는다");
        assert!(label.contains("**A label the person gave stays theirs.**"), "사람이 붙인 이름을 덮는다");
        assert!(
            label.contains("    herdr pane get <pane> | jq -r '.result.pane.label // empty'"),
            "달기·걷기 전에 `label` 을 안 읽는다"
        );
        assert!(
            label.contains("Set it only when `pane get` answered and that prints nothing"),
            "이름이 선 칸에 달거나 `pane get` 이 실패한 것을 빈 칸으로 읽는다"
        );
        assert!(
            label.contains("that is no answer:\nset no label and take none off"),
            "`pane get` 가 실패한 것을 빈 칸으로 읽는다"
        );
        assert!(
            label.contains("a label of an earlier send, which you\nreplace"),
            "앞 일의 낡은 이름표가 새 이름표를 막는다"
        );
        assert!(label.contains("Take it off only\nwhile it still reads a label"), "이름표 꼴이 아닌 `label` 도 걷는다");
        assert!(label.contains("`--clear`\nwould erase it"), "걷기가 지울 사람의 이름을 안 알린다");
        assert!(
            !text.contains("herdr tab rename")
                && !text.contains("herdr workspace rename")
                && !text.contains("herdr agent rename")
        );
        // 비우기 — 셋이 다 서야 하고, 한 번 치고 한 번 본다. 짝이 새 id 로 이어졌는지 본다.
        let clear = section(&text, "## Clear a worker's window");
        assert!(clear.contains("**Its input box is empty**"), "비우기 전에 입력 칸을 안 본다");
        assert!(clear.contains("**It reads `idle`**"), "비우기 전에 idle 을 안 본다");
        assert!(
            clear.contains("**Its report is checked**") && clear.contains("`Report-checked:`"),
            "보고 확인 전에 비운다"
        );
        assert_eq!(clear.matches("herdr agent prompt").count(), 1, "비우는 줄이 하나가 아니다");
        assert!(clear.contains("    herdr agent prompt <pane> /clear\n"), "/clear 를 한 번에 치지 않는다");
        assert!(clear.contains("Do not add `--wait`"), "비우기에 --wait 가 선다");
        assert!(clear.contains("**new**\n`sessionId`"), "비운 뒤 새 세션 id 를 안 본다");
        assert!(clear.contains("reads `idle` for that process"), "비운 뒤 지도의 idle 을 안 본다");
        assert!(clear.contains("Then send with `SendMessage`"), "비운 뒤의 길(SendMessage)이 없다");
        // 짝만 잃은 칸은 비우기가 된 것이다 — `SendMessage` 로만 닿는다. 되풀이해 치라는 말과 안 부딪친다.
        assert!(clear.contains("reach that worker with `SendMessage` alone"), "짝을 잃은 일꾼에게 닿는 길이 없다");
        assert!(
            clear.contains("    herdr agent get <pane>\n") && clear.contains("`agent_session.value`"),
            "짝이 이어졌는지 안 본다"
        );
        assert!(clear.contains("lost to this skill"), "짝을 잃은 칸을 사람에게 안 말한다");
        assert!(clear.contains("do not type again"), "안 보이면 또 친다");
        assert!(clear.contains("`/clear` may stand typed in that pane's box"), "남았을지 모를 `/clear` 를 안 알린다");
        // 못 간 메시지 — `SendMessage` 실패에만, 허락을 기다리는 것은 아니고, `from:` 줄을 마지막에, 한 덩이로.
        let paste = section(&text, "## When a message does not arrive");
        assert!(paste.contains("When `SendMessage` to a worker fails"), "실패가 아닌 때도 붙인다");
        assert!(paste.contains("input box is empty"), "붙이기 전에 입력 칸을 안 본다");
        assert!(
            paste.contains("**A message held for the\nperson's approval is not one that failed:**")
                || paste.contains("**A message held for the person's approval is not one that failed:**"),
            "허락을 기다리는 메시지를 붙인다"
        );
        assert!(
            paste.contains("`from: <your ListAgents name>`") && paste.contains("**last** line"),
            "붙인 메시지가 보낸 이를 안 댄다"
        );
        assert!(paste.contains("    herdr agent prompt <pane> \"$(cat <file>)\"\n"), "한 덩이로 안 넣는다");
        assert_eq!(paste.matches("herdr agent prompt").count(), 1, "넣는 줄이 하나가 아니다");
        // 치기 직전에 입력 칸을 다시 본다 — `agent prompt` 는 초안이 선 칸을 거절하지 않는다(리뷰 moai-hjy0.hyp.tsp).
        assert!(paste.contains("(above, read just before)"), "붙이기 직전에 입력 칸을 다시 안 본다");
        assert!(text.contains("once more just before you type into one"), "칸을 짚기 직전에 짝을 다시 안 본다");
        assert!(paste.contains("`blocked` is a worker that took it"), "붙인 뒤 허락을 기다리는 칸을 안 간다");
        assert!(paste.contains("tell the person what herdr said"), "거절·오류를 사람에게 안 말한다");
        assert!(label.contains("before you clear its window"), "이름표를 비우기 앞에서 안 걷는다");
        assert!(label.contains("or the worker refused the work"), "일이 거절되어도 이름표가 남는다");
        assert!(clear.contains("**take the label off first**"), "비우기가 이름표를 먼저 걷으라 안 한다");
        // 이름표 걷기는 입력 칸을 읽기 앞에 서야 한다 — 둘 사이에 herdr 호출이 끼면 읽은 뒤에 사람이 칠 틈이 생긴다(리뷰 moai-hjy0.iv2.w6s 4).
        assert!(
            clear.find("**take the label off first**").unwrap() < clear.find("1. **Its report is checked**").unwrap(),
            "이름표를 입력 칸 읽기 뒤에 걷는다"
        );
        assert!(
            paste.contains("Read the box once more (above)") && paste.contains("only if it is still empty, submit it"),
            "치기 바로 앞에서 입력 칸을 다시 안 본다"
        );
        assert!(
            paste.contains("herdr pane read <pane> --source visible --format ansi --lines 30"),
            "붙인 뒤의 화면을 자리글을 가르는 꼴로 안 읽는다"
        );
        assert!(
            paste.contains("holds your call open until the pane reads idle, done or blocked"),
            "--wait 를 안 쓰는 까닭이 틀렸다"
        );
        assert!(clear.contains("--format ansi"), "비운 뒤 화면을 자리글을 가르는 꼴로 안 읽는다");
        assert!(clear.contains("look once more after your next step"), "늦게 오는 새 세션 id 를 안 기다린다");
        assert!(paste.contains("**Put no `--` before it**"), "`--` 를 글 앞에 둔다(0.8.0 은 그것을 깃발로 읽는다)");
        assert!(paste.contains("**do not add `--wait`**"), "붙이기에 --wait 가 선다");
        assert!(paste.contains("If herdr refuses or errors, do not try again"), "거절·오류에 또 친다");
        assert!(paste.contains("may stand in that pane's box unsent"), "남았을지 모를 글을 안 알린다");
        // 알림은 들어간 것이 보이든 안 보이든 선다 — 따로 선 걸음이다(리뷰 moai-hjy0.hyp.gkv).
        assert!(
            paste.contains("\n4. **Tell the person** you did, and into which pane"),
            "붙인 것을 늘 사람에게 안 알린다"
        );
        // 한 번 본다 — 짧은 일은 벌써 `done` 이라 `working` 만 기다리면 들어간 것을 못 본다(0.8.0 실기, haiku).
        assert!(
            paste.contains("reads `working`") && paste.contains("already reads `done` or `idle`"),
            "들어간 것을 어떻게 보는지 없다"
        );
        // 어느 줄에도 `agent prompt` 의 글 앞에 `--` 가 서거나 `--wait` 가 붙지 않는다.
        for line in text.lines().filter(|l| l.contains("herdr agent prompt")) {
            assert!(
                !line.contains("--wait") && !line.contains(" -- "),
                "agent prompt 줄에 --wait 나 -- 가 선다 — {line}"
            );
        }
        // 이 스킬의 `agent prompt` 는 이 셋뿐이다 — 칸을 안 본 채 치는 줄이 따로 서면 붉다. 셋째는 Codex 일꾼에게 과제를 붙이는
        // 줄이고, 그 절이 칸을 다시 본다(`the_herdr_skill_runs_codex_workers_with_the_shared_checks`).
        assert_eq!(
            text.matches("herdr agent prompt").count(),
            3,
            "agent prompt 가 비우기·못 간 메시지·Codex 붙이기 밖에도 선다"
        );
        // 앞 절이 입력 칸 잣대를 먼저 댄다 — 그 잣대가 없으면 치는 절이 선다.
        assert!(text.contains(HERDR_EMPTY_BOX), "빈 입력 칸의 잣대가 없다");
        let at = |h: &str| text.find(h).unwrap_or_else(|| panic!("{h} 절이 없다"));
        assert!(
            at("## Is the input box empty") < at("## Label the pane")
                && at("## Label the pane") < at("## Clear a worker's window")
                && at("## Clear a worker's window") < at("## When a message does not arrive")
                && at("## When a message does not arrive") < at("## When a worker stalls")
                && at("## When a worker stalls") < at("## No idle worker left"),
            "절의 차례가 어긋났다 — 빈 칸 잣대가 치는 절보다 먼저 서야 한다"
        );
        // 다른 표면이 이 스킬을 안다 — 일꾼 글은 herdr 로 붙은 메시지에 `from` 이 없다는 것을, 참고 글은 herdr 의 손을, 감독 글은 이름표 걷기를.
        assert!(
            worker().contains("(`moai-tmux`, `moai-cmux` or `moai-herdr`)"),
            "일꾼 글이 herdr 로 붙은 메시지를 모른다"
        );
        let reference = reference();
        let team = &reference[reference.find("## The supervisor and its workers").expect("감독 절이 없다")..];
        assert!(
            team.contains("`moai-herdr`") && team.contains("`--with moai-herdr`"),
            "참고 글이 herdr 의 손을 안 말한다"
        );
        assert!(
            reference.contains("tmux, cmux or herdr, may clear a worker's pane"),
            "참고 글의 한 문장이 herdr 를 빼고 말한다"
        );
        let supervise = supervise();
        for line in [
            "Inside herdr, do the same with the worker's pane (the label only on the person's yes this round) —",
            "Take off a label once the report is checked",
            "`moai-herdr`, \"Clear a worker's window\")",
            "`moai-tmux`, `moai-herdr` or `moai-cmux` for the pane labels",
        ] {
            assert!(supervise.contains(line), "감독 글이 herdr 를 안 댄다 — {line}");
        }
    }

    /// **멈춘 herdr 일꾼은 한 번 읽고 사람에게 말하고, 대신 답하지 않는다. 기다림은 배경에서 하나**(2026-12-01 사용자 결정,
    /// moai-hjy0). 허락 창 앞에 선 일꾼은 차례가 안 끝나 `notify_when_idle` 이 안 오니, herdr 의 `blocked` 가 그 빈자리를 채운다.
    /// 기다림은 `working` 을 본 뒤에만, `--until blocked` 만, `--timeout` 과 함께, 배경으로 건다 — 루프도 `sleep` 도 아니다.
    #[test]
    fn the_herdr_skill_reads_a_stalled_worker_and_waits_in_the_background() {
        let text = herdr();
        let stall = section(&text, "## When a worker stalls");
        let flat = stall.replace('\n', " ");
        // 한 번 보기 — 칸의 상태와 화면, 그리고 사람에게 어느 칸이 무엇에 섰는지.
        assert!(
            stall.contains("    herdr agent get <pane>\n    herdr pane read <pane> --source visible --lines 40\n"),
            "멈춘 칸을 안 읽는다"
        );
        assert!(
            flat.contains("**Tell the person**") && flat.contains("which pane it is"),
            "멈춘 칸을 사람에게 안 말한다"
        );
        assert!(flat.contains("Do not answer the prompt, do not press a key"), "멈춘 칸에 대신 답한다");
        assert!(flat.contains("do not look again in a loop"), "멈춘 칸을 되풀이해 본다");
        assert!(stall.contains("`moai-recover`"), "죽은 세션을 되살리기로 안 보낸다");
        // 기다림 — 줄 하나, 시간 한도, 배경, `working` 을 먼저 본다.
        let waits: Vec<&str> = text.lines().filter(|l| l.contains("herdr agent wait")).collect();
        assert_eq!(
            waits,
            ["    herdr agent wait <pane> --until blocked --timeout 3600000"],
            "기다리는 줄이 하나가 아니다"
        );
        assert!(
            flat.contains("`run_in_background`") && flat.contains("`timeout` of 3660000"),
            "기다림이 배경이 아니거나 Bash 시간 한도가 없다"
        );
        assert!(flat.contains("Only when it reads `working`"), "`working` 을 안 보고 기다림을 건다");
        // 보낸 직후의 첫 `agent get` 은 일이 들기 전의 상태(`idle`·`done`)를 읽을 수 있다 — 0.8.0 실기(haiku): 첫 줄 `idle`, 다음 줄 `working`.
        assert!(
            flat.contains("If it reads `blocked`, the worker already waits on the person")
                && flat.contains("start no wait"),
            "보낸 뒤의 look 이 `blocked` 일 때 갈 길이 없다 — 보고도 idle 알림도 안 온다"
        );
        assert!(flat.contains("or under its last box"), "죽은 프로세스가 마지막 입력 칸 밑에 남은 꼴을 못 읽는다");
        assert!(
            flat.contains("can still read the state from before herdr noticed the work"),
            "보낸 직후의 낡은 상태를 `working` 으로 착각하거나 기다림을 못 걸고 지나친다"
        );
        assert!(flat.contains("`--timeout` is always there"), "시간 한도 없는 기다림이 설 수 있다");
        assert!(flat.contains("Only `--until blocked`"), "차례가 끝난 것까지 기다린다");
        assert!(
            flat.contains("Never on a pane that reads `idle`, `done` or `blocked`"),
            "이미 끝난·허락을 기다리는 칸에 기다림을 건다"
        );
        assert!(!flat.contains("and that is the notice"), "이미 `blocked` 인 칸의 기다림을 알림으로 읽는다");
        // 사람이 답한 뒤 같은 줄로 다시 건다 — 같은 일의 둘째 물음도 알아채야 한다(리뷰 moai-hjy0.iv2.w6s 1). 하나씩, 앞의 것이 끝난 뒤에만.
        assert!(
            flat.contains("A `blocked` return ends that wait, and the person's answer does not start another")
                && flat.contains("a second prompt in the same work must be noticed too")
                && flat.contains("only if the pane then reads `working`, start the wait again with the same line")
                && flat.contains("started only after the earlier one ended, and never a loop"),
            "사람이 답한 뒤 기다림을 다시 거는 길이 없거나 루프다"
        );
        assert!(
            flat.contains("One wait per worker") && flat.contains("`TaskStop`"),
            "기다림이 쌓이거나 보고 뒤에도 돈다"
        );
        assert!(flat.contains("never a loop or a `sleep`"), "기다림이 루프나 sleep 이다");
        // 이 절은 칸에 아무것도 안 친다.
        for gone in ["herdr agent prompt", "send-keys", "send-text"] {
            assert!(!stall.contains(gone), "멈춘 일꾼 절이 {gone} 를 든다");
        }
    }

    /// **herdr 칸의 Codex 일꾼은 cmux·tmux 의 Codex 일꾼과 같은 공용 검사를 싣고, herdr 의 사실로 칸을 찾는다**(2026-12-01 사용자
    /// 결정, moai-hjy0). 찾기는 `pane process-info` 가 낸 앞 프로세스의 실행 파일 basename 과 `cwd` 로 하고 herdr 의 `agent`
    /// 값만으로 정하지 않는다. 띄우는 줄은 `--model <codex>` 뿐이다. 비우기는 `/clear` 를 치고, 읽고, Enter 를 따로 치고, 다시
    /// 읽는다 — `/clear\n` 한 번이 아니다. 붙이기는 치기 직전에 프로세스·cwd·빈 칸을 다시 보고, 실패에 또 붙이지 않는다.
    #[test]
    fn the_herdr_skill_runs_codex_workers_with_the_shared_checks() {
        let text = herdr();
        let codex = section(&text, "## Codex workers");
        // 공용 글 — 셋이 한 상수를 싣는다.
        assert!(
            codex.contains(CODEX_EMPTY_BOX) && codex.contains(REPORT_WATCH),
            "공용 입력 칸 잣대·보고 기다리기와 다르다"
        );
        assert!(codex.contains(CODEX_WORKER_RULES), "Codex 모델·리뷰 규약이 공용 글과 다르다");
        assert!(CODEX_EMPTY_BOX.contains("herdr's `pane process-info`"), "공용 프로세스 문장이 herdr 를 안 댄다");
        for part in [
            "references/codex-workers.md",
            "references/worker-codex.md",
            "Worker: codex",
            "from: <supervisor name>",
            "moai models --json",
            "`moai-recover`",
            "Report-checked:",
        ] {
            assert!(
                codex.contains(part) || crate::guide::herdr().contains(part) || CODEX_WORKER_RULES.contains(part),
                "Codex herdr 걸음에 없다 — {part}"
            );
        }
        assert!(
            crate::guide::herdr().contains("codex-workers.md"),
            "심기는 herdr 스킬이 공용 Codex 규약 파일을 안 댄다"
        );
        assert!(super::codex_worker_reference().contains("`moai-herdr`"), "Codex 곁 파일의 머리가 herdr 를 안 댄다");
        assert!(!codex.contains(SESSIONS), "Codex 를 Claude 세션 짝에 넣었다");
        assert!(!codex.contains("/new"));
        // 찾기 — 후보는 칸 목록, 판정은 `process-info` 의 실행 파일 basename 과 cwd. herdr 의 `agent` 는 힌트일 뿐이다.
        assert!(
            codex.contains("herdr pane list |") && codex.contains("git -C \"<root>\" worktree list --porcelain"),
            "후보를 못 거른다"
        );
        assert!(codex.contains("herdr pane process-info --pane <pane> |"), "앞 프로세스를 안 잰다");
        assert!(
            codex.contains("**exactly one** foreground process") && codex.contains("basename is `codex`"),
            "basename 을 안 잰다"
        );
        assert!(codex.contains("`cwd` is the root or\na worktree"), "프로세스의 cwd 를 안 잰다");
        assert!(
            codex.contains("`codex-code-mode-host`") && codex.contains("`node …/bin/codex`"),
            "자식·npm 띄우개를 가리지 않는다"
        );
        assert!(codex.contains("it never makes a pane a Codex pane"), "herdr 의 `agent` 값만으로 Codex 칸을 정한다");
        assert!(codex.contains("never trust a tab title or an earlier pid"), "낡은 pid·제목을 믿는다");
        // 치는 걸음마다 프로세스·cwd·빈 칸을 다시 읽는다 — 찾을 때 읽은 것을 믿고 치지 않는다.
        assert!(
            codex
                .replace('\n', " ")
                .contains("Before each input the step that types reads the pane's process, its cwd and its box again"),
            "치는 걸음이 칸의 프로세스·cwd·빈 칸을 다시 안 읽는다"
        );
        assert!(codex.contains("your own pane is never one"), "감독 제 칸이 후보다");
        // 열기 — 묻고, 줄 하나, `--model <codex>` 밖의 깃발이 없다.
        let starts: Vec<&str> = codex.lines().filter(|l| l.contains("herdr agent start")).collect();
        assert_eq!(
            starts,
            ["    herdr agent start <name> --kind codex --pane <new-pane> -- --model <codex>"],
            "Codex 띄우는 줄이 다르다"
        );
        assert_eq!(text.matches("herdr agent start").count(), 2, "agent start 줄이 Claude·Codex 둘 밖에도 선다");
        assert!(
            codex.contains("Ask once before opening a pane") && codex.contains("only on\ntheir yes"),
            "묻지 않고 연다"
        );
        assert!(codex.contains("**Nothing else after\n`--`.**"), "`--` 뒤에 다른 깃발을 허락한다");
        assert!(codex.contains("open no more, close nothing and tell the person"), "거절된 뒤에도 연다");
        assert!(codex.contains("are the person's to answer"), "신뢰·허락 창을 사람에게 안 넘긴다");
        // 빈 칸 — 화면 읽기 다음에 공용 잣대, herdr 의 상태는 Codex 의 빈 칸 판정이 아니다.
        assert!(codex.contains("    herdr pane read <pane> --source visible --lines 40\n"), "화면을 안 읽는다");
        assert!(
            codex.contains("herdr's `agent_status` is not the Codex idle test"),
            "herdr 상태를 Codex 빈 칸 판정으로 쓴다"
        );
        assert!(codex.contains("`scroll.offset_from_bottom` `0`"), "스크롤한 칸을 안 가린다");
        // 비우기 — 치기·읽기·Enter 따로·읽기, 네 줄이 이 차례로.
        let clear = [
            "    herdr pane send-text <pane> '/clear'",
            "    herdr pane read <pane> --source visible --lines 40",
            "    herdr pane send-keys <pane> enter",
            "    herdr pane read <pane> --source visible --lines 40",
        ]
        .join("\n");
        assert!(codex.contains(&clear), "비우기가 치기·읽기·Enter·읽기의 차례가 아니다");
        assert!(!codex.contains("/clear\\n") && !codex.contains("'/clear\n'"), "`/clear` 와 Enter 를 한 번에 친다");
        assert_eq!(codex.matches("send-keys").count(), 1, "Enter 한 자리 밖에 키를 누른다");
        assert!(
            codex.contains("**Only after `Report-checked:`") || codex.contains("Only after `Report-checked:`"),
            "보고 확인 전에 비운다"
        );
        assert!(
            codex
                .replace('\n', " ")
                .contains("the composer holds `/clear` and nothing else — if it does not, stop and tell the person"),
            "Enter 앞의 검사가 없다"
        );
        assert!(codex.contains("Never guess an Enter count"), "Enter 를 셈한다");
        // 두 번째 읽기에도 `/clear` 가 안 보이면 더 읽지 않고 멈춘다 — 끝없이 읽지도, Enter 를 누르지도 않는다.
        assert!(
            codex.replace('\n', " ").contains("if a second read does not show it either, stop and tell the person"),
            "`/clear` 가 두 번째 읽기에도 안 보이면 멈추지 않는다"
        );
        assert!(
            codex.contains("A read right after the typing can still show the screen from before it"),
            "친 직후의 낡은 화면을 `/clear` 가 안 들어간 것으로 읽고 또 친다"
        );
        assert!(codex.contains("Do not resend the command or paste the work over it"), "남은 명령 위에 또 친다");
        assert!(
            codex.contains("take the label off first,\nbefore you read anything below"),
            "이름표를 입력 칸 읽기 앞에서 안 걷는다"
        );
        assert!(
            codex.find("take the label off first").unwrap()
                < codex.find("read the live Codex process and an empty box").unwrap(),
            "이름표를 입력 칸 읽기 뒤에 걷는다 — 읽은 뒤에 사람이 칠 틈이 생긴다"
        );
        assert_eq!(codex.matches("herdr pane send-text").count(), 1, "send-text 가 비우기 밖에도 선다");
        // 붙이기 — 한 줄, `--`·`--wait` 없이, 치기 바로 전에 프로세스·cwd·빈 칸을 다시 본다. 실패에 또 붙이지 않는다.
        assert!(codex.contains("    herdr agent prompt <pane> \"$(cat <file>)\"\n"), "한 덩이로 안 붙인다");
        assert_eq!(codex.matches("herdr agent prompt").count(), 1, "붙이는 줄이 하나가 아니다");
        assert!(
            codex.contains("Paste only after you read the live process,\nits cwd and the empty box again, just before"),
            "붙이기 앞에 프로세스·cwd·빈 칸을 다시 안 본다"
        );
        assert!(codex.contains("with no `--` before it and no `--wait`"), "붙이기에 `--` 나 --wait 가 선다");
        assert!(codex.contains("If herdr\nrefuses or errors, do not try again"), "실패에 또 붙인다");
        assert!(codex.contains("do not\npaste again"), "들어간 글 위에 또 붙인다");
        assert!(
            codex.contains("Label the pane") && codex.contains("agent name in herdr as `<worker>`"),
            "이름표 규칙을 안 잇는다"
        );
        // 순서 — Codex 절은 치기 잣대가 선 뒤, 열기 절 뒤에 선다.
        let at = |h: &str| text.find(h).unwrap_or_else(|| panic!("{h} 절이 없다"));
        assert!(at("## No idle worker left") < at("## Codex workers"), "Codex 절이 새 칸 열기보다 앞에 선다");
        assert!(
            at("## Codex workers") < at("### Find the Codex pane")
                && at("### Find the Codex pane") < at("### Paste the assignment")
        );
        // 감독 글은 Codex 일꾼의 자리로 herdr 를 댄다, 명령은 안 든다.
        let supervise = supervise_full();
        assert!(
            supervise.contains(
                "a cmux, tmux or herdr pane: `moai-cmux` /\n`moai-tmux`/`moai-herdr`, section \"Codex workers\""
            ),
            "감독 글이 Codex 일꾼의 자리로 herdr 를 안 댄다"
        );
        assert!(supervise.contains("(`moai-tmux`, `moai-cmux`, `moai-herdr`)"), "extra_lines 문장이 herdr 를 안 댄다");
        assert!(
            super::supervise().contains("`moai-tmux`/`moai-herdr`, section \"Codex workers\""),
            "줄여 쓴 감독 글이 Codex 일꾼의 자리로 herdr 를 안 댄다"
        );
        // 심어 두는 세 스킬이 한 상수를 싣는다 — herdr 문장이 tmux·cmux 사본에도 선다.
        for text in [tmux(), cmux()] {
            assert!(text.contains(CODEX_EMPTY_BOX) || text.contains("codex-workers.md"));
        }
        assert!(
            cmux().contains("or herdr's `pane process-info`") && tmux().contains("or herdr's `pane process-info`"),
            "tmux·cmux 사본의 문장이 안 바뀌었다"
        );
    }

    /// 글이 가르치는 `cmux` 줄을 세며 하나하나 잰다 — 셋 중 하나다: surface 를 `--surface` 로 겨누거나, `rpc` 의 JSON 이
    /// `surface_id`·`workspace_id` 를 대거나, 아무것도 안 건드리는 읽기(`capabilities`·`top`·`tree`)다. 하위 명령 앞의
    /// 깃발은 `--json`·`--id-format <꼴>` 둘만 선다 — `--socket`·`--password` 는 다른 cmux 에 붙는다. 닫기·`--force`·포커스
    /// 옮기기는 서지 않는다. `moai-cmux` 와 `moai-recover` 가 같은 잣대로 잰다 — 둘 다 사람의 cmux 에 친다. v0.65.0 의 덫
    /// 둘도 여기서 잰다(리뷰 moai-p5sz.tkn): `paste` 는 `--` 뒤의 `-` 를 글자로 치고, `rename-tab`·`tab-action` 은 부르는
    /// 쪽의 워크스페이스를 실어 다른 워크스페이스의 탭을 못 찾는다.
    fn cmux_calls(text: &str) -> usize {
        let mut calls = 0;
        // 짝의 파이썬은 `cmux = not mine …` 처럼 낱말 `cmux` 로 여는 줄을 든다 — 명령이 아니라 빼고 센다.
        for line in text.replace(SESSIONS, "").lines() {
            let spans: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
            // 줄째 명령은 들여 쓴 줄뿐이다 — 글은 `cmux reads …` 처럼 낱말 cmux 로 연다.
            let block = line.strip_prefix("    ").map(str::trim);
            let commands = block.into_iter().chain(spans.iter().copied());
            for cmd in commands.filter(|c| c.starts_with("cmux ")) {
                calls += 1;
                let words: Vec<&str> = cmd.split_whitespace().collect();
                let mut at = 1;
                while let Some(flag) = words.get(at).filter(|w| w.starts_with('-')) {
                    assert!(
                        matches!(*flag, "--json" | "--id-format"),
                        "하위 명령 앞에 다른 cmux 를 고르는 깃발 — {cmd}"
                    );
                    at += if *flag == "--id-format" { 2 } else { 1 };
                }
                let sub = words[at];
                assert!(
                    !sub.starts_with("close-")
                        && !sub.starts_with("focus")
                        && sub != "select-workspace"
                        && sub != "respawn-pane",
                    "cmux 스킬이 닫거나 포커스를 옮긴다 — {cmd}"
                );
                assert!(!words.contains(&"--force"), "초안 가드를 건너뛴다 — {cmd}");
                assert!(!cmd.contains("--focus true"), "새 칸이 포커스를 뺏는다 — {cmd}");
                assert!(!(sub == "paste" && cmd.contains(" -- -")), "paste 가 파일 대신 `-` 한 자를 친다 — {cmd}");
                assert!(sub != "rename-tab" && sub != "tab-action", "부르는 쪽 워크스페이스에 매인 탭 명령 — {cmd}");
                let named = match sub {
                    "capabilities" | "top" | "tree" => true,
                    "rpc" => cmd.contains("\"surface_id\"") || cmd.contains("\"workspace_id\""),
                    _ => words.contains(&"--surface"),
                };
                assert!(named, "surface 를 안 겨눈 cmux 줄 — {cmd}");
            }
        }
        calls
    }

    /// **`moai-cmux` 는 이름 댄 surface 만 만진다**(2026-10-10 사용자 결정, moai-p5sz) — `moai-tmux` 의 금을 cmux 로 옮긴
    /// 것이다. 사람의 cmux 라 `--surface` 를 빼면 감독 제 탭에 치고, `close-*` 하나가 사람의 탭을 닫는다. 판은 처음에 한
    /// 번 잰다 — 사람이 고른 길이 모두 cmux 0.65.0 에서 섰다(2026-10-11 사용자 결정). 빈 입력 칸은 cmux 가 읽은
    /// `surface.input_state` 로 가른다.
    #[test]
    fn the_cmux_skill_touches_only_named_surfaces() {
        let text = cmux();
        let calls = cmux_calls(&text);
        assert!(calls >= 12, "cmux 스킬의 명령을 못 셌다 — {calls}");
        let never = section(&text, "## What never happens");
        for gone in ["`close-surface`", "`close-workspace`", "`close-window`", "`--force`", "`pkill`", "`focus-*`"] {
            assert!(never.contains(gone), "하지 않는 것에 {gone} 가 없다");
        }
        for flag in ["`claude -p`", "`--dangerously-*`", "`--permission-mode`"] {
            assert!(never.contains(flag), "하지 않는 것에 {flag} 가 없다");
        }
        let version = section(&text, "## First, the version");
        assert!(
            version.contains("    cmux capabilities")
                && version.contains("`surface.input_state`")
                && version.contains("0.65.0"),
            "판을 안 잰다"
        );
        // 판을 못 잰 것은 옛 판이 아니다 — 닿지 않는 소켓을 "올려라" 로 읽으면 사람이 cmux 와 그 안의 세션을 다 다시 세운다.
        assert!(version.contains("that says\nnothing about the version"), "판을 재는 줄의 오류를 옛 판으로 읽는다");
        assert!(text.contains(CMUX_EMPTY_BOX), "빈 입력 칸의 잣대를 그대로 안 싣는다");
        // 잣대는 값으로 적는다 — `cmux rpc` 의 pretty JSON 은 `"state" : "empty"` 라 JSON 글자로 찾으면 늘 빗나간다.
        assert!(
            CMUX_EMPTY_BOX.contains("`state` is `empty`") && CMUX_EMPTY_BOX.contains("`waiting_on_human` is `false`"),
            "빈 입력 칸의 잣대가 값을 안 댄다"
        );
        assert!(!CMUX_EMPTY_BOX.contains(r#""state": "#), "빈 입력 칸의 잣대가 JSON 글자를 댄다");
        // `state` 는 화면만 읽는다 — 죽은 Claude Code 의 마지막 칸 밑에 셸이 선 탭도 `empty` 라, 짝이 그 세션을 그 탭에서
        // 살아 있다고 읽어야 친다. 아니면 붙인 메시지가 셸의 명령으로 돈다.
        assert!(
            CMUX_EMPTY_BOX
                .contains("the session map, run\nagain just before, still reads that session `alive` in that tab"),
            "빈 입력 칸의 잣대가 그 탭의 세션이 살아 있는지 안 본다"
        );
        assert!(text.contains("**Then do not type. Tell the person"), "빈 입력 칸이 아닐 때 안 멈춘다");
        // tmux 안이면 이 글이 안 선다 — 친 것이 tmux 로 간다. cmux 의 가짜 `$TMUX` 는 안 선 것으로 친다(moai-xpa8.1vt).
        assert!(text.contains("CMUX_SURFACE_ID` is set in its shell and `$TMUX` is not"), "tmux 가 이긴다는 말이 없다");
        assert!(
            text.contains("A `$TMUX` that starts with\n`/tmp/cmux-` counts as not set"),
            "cmux 의 가짜 TMUX 를 tmux 로 읽는다"
        );
        assert!(tmux().contains("starts with `/tmp/cmux-`"), "tmux 스킬이 cmux 의 가짜 TMUX 를 제 것으로 읽는다");
        // 이름표는 탭 제목이라 사람이 보는 자리를 바꾼다 — 바퀴마다 묻고, 사람이 붙인 이름은 안 덮는다. 걷는 길은
        // `clear_name` 이다(빈 제목은 cmux 가 거절한다). 둘 다 `rpc tab.action` 이다 — CLI 낱말은 제 워크스페이스에 매인다.
        let label = section(&text, "## Label the tab");
        assert!(
            label.contains(
                r#"    cmux rpc tab.action '{"surface_id":"<surface>","action":"rename","title":"<worker> <id>"}'"#
            ),
            "탭 이름표 줄이 없다"
        );
        assert!(
            label.contains(r#"    cmux rpc tab.action '{"surface_id":"<surface>","action":"clear_name"}'"#),
            "탭 이름표를 안 걷는다"
        );
        assert!(label.contains("**Ask the person once per round**"), "묻지 않고 탭 제목을 바꾼다");
        assert!(label.contains("**A tab the person named stays theirs.**"), "사람이 붙인 탭 이름을 덮는다");
        // 이름표와 사람의 이름은 한 자리(cmux 의 custom title)다 — 걷기 전에도 제목을 다시 읽는다.
        // 걷기 직전 제목을 다시 읽어 이름표 꼴일 때만 걷는다. cmux 는 사람이 준 이름을 따로 대지 않고 Claude 의 제목은
        // 한 꼴이 아니라(`Claude Code`·글리프 없는 화제, 2026-10-11 실기), 제목 글자로 사람의 이름을 가리지 않는다.
        assert!(
            label.contains("Before you take a label off, read the title once more"),
            "이름표를 단 뒤 사람이 바꾼 이름을 걷는다"
        );
        assert!(label.contains("take it off only while it still reads a label"), "이름표가 아닌 제목도 걷는다");
        assert!(label.contains("`Claude Code`\non a fresh session"), "갓 뜬 Claude 의 제목을 사람의 이름으로 읽는다");
        assert!(!label.contains("open with a status glyph"), "Claude 의 제목이 늘 글리프로 연다는 옛 규칙이 남았다");
        assert!(!text.contains("rename-workspace"), "사람의 워크스페이스 이름을 바꾼다");
        // 비우기는 보고 확인·`idle`·빈 입력 칸 셋이 다 선 뒤에, 한 번 보고, 안 보이면 다시 안 친다.
        let clear = section(&text, "## Clear a worker's window");
        assert!(clear.contains("**Its input box is empty**"), "비우기 전에 입력 칸을 안 본다");
        assert!(
            clear.contains("**Its report is checked**") && clear.contains("`Report-checked:`"),
            "보고 확인 전에 비운다"
        );
        assert!(clear.contains("    cmux send --surface <surface> -- '/clear\\n'"), "/clear 를 한 번에 치지 않는다");
        assert!(clear.contains("do not type again"), "안 보이면 또 친다");
        assert!(clear.contains("`/clear` may stand typed in that tab's box"), "남았을지 모를 `/clear` 를 안 알린다");
        // 붙이기는 한 덩이로, 사람의 허락을 기다리는 메시지는 안 붙이고, 거절에 `--force` 로 밀지 않는다.
        let paste = section(&text, "## When a message does not arrive");
        assert!(paste.contains("input box is empty"), "붙이기 전에 입력 칸을 안 본다");
        assert!(paste.contains("    cmux paste --surface <surface> --submit - < <file>"), "한 덩이로 안 붙인다");
        // 누르는 키를 못 보낸 붙이기는 칸에 선 채다 — 다시 붙이면 같은 글이 두 벌 선다.
        assert!(paste.contains("do not paste again either"), "못 누른 붙이기를 또 붙인다");
        assert!(
            paste.contains("**A message\nheld for the person's approval is not one that failed:**"),
            "허락을 기다리는 메시지를 붙인다"
        );
        assert!(paste.contains("`from: <your ListAgents name>`"), "붙인 메시지가 보낸 이를 안 댄다");
        assert!(
            paste.contains("**Tell the person**") && paste.contains("do not try again"),
            "붙인 것을 안 알리거나 거절에 또 친다"
        );
        // 멈춘 일꾼은 한 번 읽고 사람에게 말한다 — 대신 답하지 않는다.
        let stall = section(&text, "## When a worker stalls");
        assert!(stall.contains("    cmux read-screen --surface <surface> --lines 40"), "멈춘 탭을 안 읽는다");
        assert!(stall.contains("**Tell the person**") && stall.contains("do not press a key"), "멈춘 탭에 대신 답한다");
        // 새 칸은 물은 뒤에만, `claude` 의 깃발은 모델 하나다. 포커스는 안 뺏는다.
        let open = section(&text, "## No idle worker left");
        assert!(open.contains("ask the person **once**") && open.contains("only on their yes"), "묻지 않고 탭을 연다");
        assert!(open.contains("**If cmux refuses the split**"), "자리가 다해 거절된 칸을 안 다룬다");
        let launches: Vec<&str> = text.lines().filter(|l| l.contains("claude ") && l.contains("--command")).collect();
        assert_eq!(launches.len(), 1, "claude 를 띄우는 줄이 하나가 아니다 — {launches:?}");
        assert!(
            launches[0].ends_with("--command 'cd \"<root>\" && claude --model <model>'"),
            "띄우는 줄에 다른 깃발이 섰다"
        );
        assert!(launches[0].contains("--surface \"$CMUX_SURFACE_ID\""), "새 칸이 감독 곁에 안 선다");
        // **감독 글이 대는 절은 이 스킬에 서 있다.** 절 이름을 바꾸면 감독 글이 없는 절을 가리킨다.
        let supervise = supervise();
        let mut named = 0;
        for piece in supervise.split("`moai-cmux`, ").skip(1) {
            let mut rest = piece;
            while let Some(after) = rest.strip_prefix('"') {
                let (heading, tail) = after.split_once('"').expect("닫는 따옴표가 없다");
                let heading = heading.replace('\n', " ");
                named += 1;
                assert!(
                    text.contains(&format!("\n## {heading}\n")),
                    "감독 글이 cmux 스킬에 없는 절 \"{heading}\" 을 댄다"
                );
                rest = tail.strip_prefix(" and ").unwrap_or("");
            }
        }
        // 감독 글은 다섯 자리에서 이 스킬의 절을 댄다(2·3 둘·4·5) — tmux 쪽과 같은 수다.
        assert!(named >= 5, "감독 글이 cmux 스킬의 절을 다 안 댄다 — {named}");
    }

    #[test]
    fn cmux_codex_workers_carry_the_shared_checks_and_actual_delivery_steps() {
        let text = cmux();
        let codex = section(&text, "## Codex workers");
        assert!(codex.contains(CODEX_EMPTY_BOX) && codex.contains(REPORT_WATCH));
        assert!(codex.contains(CODEX_WORKER_RULES), "Codex 모델·리뷰 규약이 공용 글과 다르다");
        assert!(super::worker().contains("## The review brief\n"), "Codex가 가리키는 리뷰 브리프가 없다");
        for part in [
            "--command 'cd \"<root>\" && codex --model <codex>'",
            "moai models --json",
            "WebSearch",
            "-o args=",
            "\"cmux_process_pids\"",
            "\"lsof\"",
            "Worker: codex",
            "references/worker-codex.md",
            "from: <supervisor name>",
            "cmux paste --surface <surface> --submit - < <file>",
            "cmux send --surface <surface> -- '/clear'",
            "cmux send-key --surface <surface> enter",
            "An unexpected menu, question or permission prompt belongs to the person: tell them which\ntab shows it",
            "the composer holds `/clear` and nothing else",
            "Never guess an Enter count",
            "The review brief",
            "Report-checked:",
        ] {
            assert!(codex.contains(part), "Codex cmux 걸음에 없다 — {part}");
        }
        for line in codex.lines().filter(|l| l.contains("gpt-")) {
            assert_eq!(line, "the person under `[models] codex`. Default example: `gpt-6.1-sol`.");
        }
        assert!(!codex.contains("/new"));
        assert!(!codex.contains(SESSIONS), "Codex 를 Claude 세션 짝에 넣었다");
        assert!(cmux_calls(codex) >= 8, "Codex 절의 cmux 명령을 못 셌다");
        let script = codex.split("```sh\n").nth(1).unwrap().split("```").next().unwrap();
        if let Some(bash) = needed("bash") {
            let out = std::process::Command::new(bash).args(["-n", "-c", script]).output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        }
        // `bash -n` 은 heredoc 안을 안 읽는다 — `format!` 의 `{{`·`}}` 하나가 어긋나면 파이썬만 깨진다.
        let python =
            script.split_once("<<'MOAI_CODEX_SURFACES'\n").unwrap().1.split("MOAI_CODEX_SURFACES").next().unwrap();
        assert!(python.contains("\"git\", \"-C\", root"), "워크트리 목록을 부른 자리에서 읽는다");
        if let Some(python3) = tool("python3") {
            let out = std::process::Command::new(python3)
                .args(["-c", "import ast, sys; ast.parse(sys.argv[1])", python])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "Codex 탭 찾기의 파이썬이 안 읽힌다: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    /// herdr 0.8.0 의 맨 위 하위 명령 전부(`herdr --help`) — 하나라도 빠지면 그 명령이 허용 목록 검사를 지나친다. 칸을
    /// 만지는 글의 검사(`the_herdr_skill_touches_only_named_panes`)와 감독 글에 herdr 명령이 없다는 검사
    /// (`the_herdr_skill_opens_worker_panes_only_after_asking`)가 같은 목록을 쓴다.
    const HERDR_VERBS: [&str; 15] = [
        "agent",
        "pane",
        "tab",
        "workspace",
        "server",
        "session",
        "integration",
        "config",
        "channel",
        "worktree",
        "api",
        "notification",
        "status",
        "completion",
        "update",
    ];

    /// `text` 에서 `heading` 줄부터 다음 `## ` 절 앞까지 — 없으면 붉다.
    fn section<'a>(text: &'a str, heading: &str) -> &'a str {
        let at = text.find(&format!("{heading}\n")).unwrap_or_else(|| panic!("{heading} 절이 없다"));
        let rest = &text[at + heading.len()..];
        &text[at..at + heading.len() + rest.find("\n## ").map_or(rest.len(), |end| end + 1)]
    }

    #[test]
    fn the_three_open_pane_lines_are_one_recipe() {
        let tmux = tmux();
        let recover = recover();
        for program in ["claude --model <model>", "codex --model <codex>"] {
            assert!(tmux.contains(&open_pane("<root>", program)));
        }
        assert!(recover.contains(&open_pane("<cwd>", "claude --resume <sessionId>")));
        assert_eq!(tmux.matches("tmux split-window").count(), 2);
        assert_eq!(recover.matches("tmux split-window").count(), 1);
        assert_eq!(tmux.matches(KEPT_PANE).count(), 2);
        assert!(recover.contains(KEPT_PANE));
        for part in ["#{pane_dead}", "send-keys", "never kill"] {
            assert!(KEPT_PANE.contains(part));
        }
    }

    /// **`moai-tmux` 는 이름 댄 칸만 만진다**(2026-10-10 사용자 결정, moai-u99i). 사람의 tmux 서버라 맨 `kill-server` 하나가
    /// 그 사람의 세션을 다 죽인다(2026-09-18). 그래서 `tmux` 를 부르는 줄은 모두 칸을 `-t` 로 겨누거나, 칸을 안 건드리는
    /// 읽기(`show`·`list-panes`)·테두리 둘을 쓰는 `set -g`·버퍼에 싣는 `load-buffer` 중 하나다. `kill-*` 은 하지 말라는 줄에만
    /// 선다. 칸을 열 때 `claude` 에 붙는 깃발은 `--model` 하나다 — `-p`·`--dangerously-*`·권한 모드가 서면 헤드리스가 된다.
    /// 치기 전의 잣대(빈 입력 칸)와 열기 전에 묻기도 글로 선다.
    #[test]
    fn the_tmux_skill_touches_only_named_panes() {
        let text = tmux();
        let calls = tmux_calls(&text);
        assert!(calls >= 8, "tmux 스킬의 명령을 못 셌다 — {calls}");
        never_kills_nor_runs_headless(&text);
        // 띄우는 줄은 하나고, 깃발은 모델 하나다.
        let launches: Vec<&str> = text.lines().filter(|l| l.contains("'claude ")).collect();
        assert_eq!(launches.len(), 1, "claude 를 띄우는 줄이 하나가 아니다 — {launches:?}");
        assert!(
            launches[0].ends_with("-c \"<root>\" 'claude --model <model>' \\; set-option -p remain-on-exit on"),
            "띄우는 줄에 다른 깃발이 섰다"
        );
        // 스킬이 연 칸은 셸 대신 remain-on-exit 다 — 죽은 칸에 붙이는 것을 tmux 가 거절한다(moai-jn8d.ni8). 그 옵션은
        // 칸을 여는 같은 tmux 부름에 선다 — 따로 부르면 그 사이에 끝난 프로세스가 칸과 제 말을 함께 가져간다.
        assert!(!text.contains("exec bash"), "칸이 죽은 Claude 밑에 셸을 남긴다");
        assert_eq!(
            text.matches("' \\; set-option -p remain-on-exit on\n").count(),
            2,
            "여는 칸마다 remain-on-exit 가 같은 부름에 안 선다"
        );
        assert!(!text.contains("set-option -p -t <pane> remain-on-exit"), "remain-on-exit 를 칸을 연 뒤에 따로 건다");
        assert!(
            text.contains(EMPTY_BOX) && EMPTY_BOX.contains("#{pane_dead}"),
            "빈 입력 칸의 잣대가 죽은 칸을 안 읽는다"
        );
        // 입력 칸이 비어야 친다 — 옛 5-1 이 사람의 초안을 건지느라 480줄이었다.
        assert!(text.contains("**Then do not type. Tell the person"), "빈 입력 칸의 잣대가 없다");
        let clear = &text[text.find("## Clear a worker's window").unwrap()..text.find("## When a message").unwrap()];
        assert!(clear.contains("**Its input box is empty**"), "비우기 전에 입력 칸을 안 본다");
        assert!(
            clear.contains("**Its report is checked**") && clear.contains("`Report-checked:`"),
            "보고 확인 전에 비운다"
        );
        let paste = &text[text.find("## When a message").unwrap()..text.find("## When a worker stalls").unwrap()];
        assert!(paste.contains("input box is empty"), "붙이기 전에 입력 칸을 안 본다");
        assert!(paste.contains("paste-buffer -p"), "여러 줄을 붙이기(bracketed paste)로 안 싣는다");
        assert!(paste.contains("**Tell the person**"), "붙인 것을 사람에게 안 알린다");
        let stall = &text[text.find("## When a worker stalls").unwrap()..text.find("## No idle worker").unwrap()];
        let stall = stall.replace('\n', " ");
        assert!(stall.contains("**Tell the person**") && stall.contains("do not press a key"), "멈춘 칸에 대신 답한다");
        let open = &text[text.find("## No idle worker").unwrap()..];
        assert!(open.contains("ask the person **once**") && open.contains("only on their yes"), "묻지 않고 칸을 연다");
        // 이름표는 칸 옵션이고, 보이기는 도는 서버에만 — 사람의 설정 파일은 안 고친다.
        assert!(text.contains("tmux set-option -p -t <pane> @moai '<worker> <id>'"), "칸 이름표 줄이 없다");
        assert!(text.contains("tmux set-option -p -u -t <pane> @moai"), "칸 이름표를 안 지운다");
        assert!(text.contains("#{?@moai,#{@moai} ,}<the value you read>"), "테두리 꼴에 이름표를 안 붙인다");
        assert!(!text.contains("tmux.conf") && !text.contains("source-file"), "사람의 tmux 설정 파일을 고친다");
        // 사람이 칸을 훑는 중(copy mode)이면 친 키가 tmux 에 간다 — 입력 칸을 보기 전에 그것부터 본다.
        let empty = &text[text.find("## Is the input box empty").unwrap()..text.find("## Label the pane").unwrap()];
        assert!(empty.contains("#{pane_in_mode}") && empty.contains("copy mode"), "칸이 copy mode 인지 안 본다");
        assert!(empty.contains("capture-pane -p -e"), "자리글을 사람의 초안과 가를 색을 안 본다");
        // 죽은 칸의 남은 화면을 빈 칸으로 읽지 않는다 — 짝을 새로 봐 그 칸에 산 세션일 때만(moai-xpa8.p56).
        assert!(
            EMPTY_BOX.contains("session map, run again just before, still reads that session\n`alive` in that pane"),
            "죽은 칸의 남은 화면을 빈 칸으로 읽는다"
        );
        // 사람의 허락을 기다리는 메시지는 붙이지 않는다 — 그 문을 건너뛰고, 허락하면 같은 일이 두 번 간다.
        assert!(
            paste.contains("**A message\nheld for the person's approval is not one that failed:**"),
            "허락을 기다리는 메시지를 칸에 붙인다"
        );
        assert!(!paste.contains("is held for\napproval, and"), "허락을 기다리는 메시지를 붙이던 옛 말이 남았다");
        assert!(paste.contains("one line at the end naming you"), "붙인 메시지의 첫 줄을 `from:` 이 빼앗는다");
        assert!(
            worker().contains("its last line,\n`from: <name>`, names the supervisor"),
            "일꾼이 붙여 넣은 메시지의 보낸 이를 못 읽는다"
        );
        // 비운 것이 안 보이면 `/clear` 가 칸에 쳐진 채 남았을 수 있다 — 사람이 나중에 누르면 다음 메시지를 지운다.
        assert!(clear.contains("`/clear` may\nstand typed in that pane's box"), "남았을지 모를 `/clear` 를 안 알린다");
        // **감독 글이 대는 절은 이 스킬에 서 있다.** 절 이름을 바꾸면 감독 글이 없는 절을 가리킨다.
        let supervise = supervise();
        let mut named = 0;
        for piece in supervise.split("`moai-tmux`, ").skip(1) {
            // `"절"` 하나, 또는 `"절" and "절"` — 그 뒤의 따옴표는 다른 글이다.
            let mut rest = piece;
            while let Some(after) = rest.strip_prefix('"') {
                let (heading, tail) = after.split_once('"').expect("닫는 따옴표가 없다");
                let heading = heading.replace('\n', " ");
                named += 1;
                assert!(text.contains(&format!("\n## {heading}\n")), "감독 글이 없는 절 \"{heading}\" 을 댄다");
                rest = tail.strip_prefix(" and ").unwrap_or("");
            }
        }
        assert!(named >= 5, "감독 글이 tmux 스킬의 절을 안 댄다 — {named}");
        for (step, line) in [
            ("2", "inside\n  tmux, ask the person first whether to open new worker"),
            ("3", "Inside tmux, label the worker's pane as you send"),
            ("4", "Inside tmux, an\nidle notice with no report"),
            ("2", "inside cmux, whether to open new worker tabs"),
            // cmux 의 이름표는 사람이 보는 탭 제목을 바꾼다 — 감독의 3 도 `moai-cmux` 처럼 물은 뒤에만 단다.
            ("3", "Inside cmux, label the worker's tab as you send, once the person said yes to labels"),
            ("4", "inside cmux, its tab (`moai-cmux`"),
        ] {
            assert!(supervise.contains(line), "감독의 {step} 에 tmux 갈래가 없다");
        }
    }

    #[test]
    fn the_tmux_codex_workers_use_panes_and_epic_reports() {
        let text = tmux();
        let codex = section(&text, "## Codex workers");
        assert!(codex.contains(CODEX_EMPTY_BOX), "Codex 입력창 잣대가 공용 글과 다르다");
        assert!(codex.contains(REPORT_WATCH), "Codex 보고 기다리기가 공용 글과 다르다");
        assert!(codex.contains(CODEX_WORKER_RULES), "Codex 모델·리뷰 규약이 공용 글과 다르다");
        assert!(super::worker().contains("## The review brief\n"), "Codex가 가리키는 리뷰 브리프가 없다");
        for part in [
            "codex-pane.py",
            "ready <pane>",
            "clear <pane>",
            "send <pane> <file>",
            "supervise message <id>`",
            "--steps <that path>",
            "Report-checked:",
            "ask the person **once**",
        ] {
            assert!(codex.contains(part), "missing {part}");
        }
        for line in text.lines().filter(|line| line.contains("gpt-")) {
            assert_eq!(line, "the person under `[models] codex`. Default example: `gpt-6.1-sol`.");
        }
        assert!(!codex.contains("/clear Enter"), "Codex /clear 와 Enter 를 한 호출에 친다");
        assert!(!codex.contains("/new"), "Codex 를 작업 디렉터리 메뉴를 띄우는 /new 로 비운다");

        let launches: Vec<_> = codex.lines().filter(|line| line.contains("'codex ")).collect();
        assert_eq!(launches.len(), 1, "Codex 띄우는 줄이 하나가 아니다");
    }

    /// **되살리기는 Saycode 세션을 칸에서 되살리지 않고, `happy resume` 을 제가 치지 않는다**(moai-l244.nj6). 그 줄은
    /// 부른 셸을 앞에서 쥐어 사람이 제 터미널에서 친다. 끝난 세션 대신 새 세션을 여는 것(`spawn`)은 되살리기가 아니다.
    #[test]
    fn the_recover_skill_hands_saycode_sessions_to_the_person() {
        let text = recover();
        let saycode = &text[text.find("## 9. Saycode sessions").expect("Saycode 절이 없다")..];
        assert!(!text.contains("happy agent spawn"), "되살리기가 새 세션을 연다");
        let resumes: Vec<&str> = text.lines().filter(|l| l.contains("happy resume")).collect();
        assert_eq!(resumes, ["    happy resume <saycode id>"], "happy resume 이 사람에게 낼 줄 밖에도 섰다");
        assert!(saycode.contains("happy resume <saycode id>"), "happy resume 줄이 Saycode 절 밖에 섰다");
        assert!(saycode.contains("so never run it yourself"), "happy resume 을 제가 친다");
        assert!(saycode.contains("not verified"), "같은 Saycode id 로 돌아온다고 단정한다");
        assert!(text.contains("`ended`") && text.contains("happy agent ls --status"), "끝난 Saycode 세션을 안 찾는다");
        // 짝을 `lastAgentText` 로만 지으면 턴 가운데 죽은 세션(그 값이 빈다)과 Saycode 밖의 되살리기가 칸으로 샌다 —
        // 대화 기록의 `entrypoint` 가 Saycode 세션을 가른다(리뷰 moai-l244).
        assert!(text.contains(r#""entrypoint":"remote_mobile""#), "Saycode 세션을 대화 기록으로 안 가른다");
        assert!(text.contains("is still never\nresumed in a pane"), "짝을 못 지은 Saycode 세션을 칸에서 되살린다");
        assert!(
            text.contains("open the\nsupervisor's pane — or print its line — only after they say that worker is back"),
            "Saycode 일꾼보다 감독을 먼저 되살린다"
        );
        let open = &text[text.find("## 5. Inside tmux").unwrap()..text.find("## 6. Inside cmux").unwrap()];
        assert!(open.contains("not a Saycode session (9)"), "tmux 칸이 Saycode 세션도 되살린다");
        let tab = &text[text.find("## 6. Inside cmux").unwrap()..text.find("## 7. Inside herdr").unwrap()];
        assert!(tab.contains("not a Saycode\nsession (9)"), "cmux 탭이 Saycode 세션도 되살린다");
        let pane = &text[text.find("## 7. Inside herdr").unwrap()..text.find("## 8. Outside tmux").unwrap()];
        assert!(pane.contains("not a Saycode session (9)"), "herdr 칸이 Saycode 세션도 되살린다");
    }

    /// **`moai-saycode` 는 Saycode 가 대는 일꾼만 `happy agent` 로 몬다**(2026-10-10 사용자 결정, moai-l244). 줄은 여섯 낱말
    /// (`whoami`·`ls`·`prompt`·`wait`·`read`·`spawn`)뿐이고 `steer`·`stop` 은 하지 말라는 줄에만 선다. `prompt --wait` 는
    /// 닿고도 `prompt_stalled` 로 실패해(xw9) 쓰지 않고, 기다림은 보내기 **전에** 백그라운드로 띄운다. 여는 줄은 "No idle
    /// worker left" 에만 서고, 묻기·권한 건너뛰기를 말하기·사람이 고른 값만 쓰기가 그 절에 선다. Saycode 의 worktree 는
    /// `.worktrees/moai-<id>` 에 안 서서 그 깃발이 글에 없다. 감독 글은 그 절들을 이름으로 대되 `happy agent` 줄은 안 든다.
    #[test]
    fn the_saycode_skill_drives_only_the_workers_saycode_lists() {
        let text = saycode();
        let section = |heading: &str| -> &str {
            let at = text.find(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("{heading} 절이 없다")) + 1;
            let rest = &text[at..];
            &rest[..rest[3..].find("\n## ").map_or(rest.len(), |end| end + 3)]
        };
        let never = section("What never happens");
        for word in ["`claude -p`", "`--permission-mode`", "`steer`", "`stop`", "`prompt --wait`", "`sleep`"] {
            assert!(never.contains(word), "하지 않는 것에 {word} 가 없다");
        }
        for flag in ["claude -p", "--permission-mode", "prompt --wait"] {
            assert_eq!(text.matches(flag).count(), never.matches(flag).count(), "{flag} 가 하지 않는 것 밖에도 섰다");
        }
        assert!(!text.contains("--worktree"), "Saycode 의 worktree 깃발을 가르친다");
        let commands: Vec<&str> = text.lines().map(str::trim).filter(|l| l.starts_with("happy ")).collect();
        assert!(commands.len() >= 8, "happy agent 줄을 못 셌다 — {commands:?}");
        for cmd in &commands {
            let verb = cmd.strip_prefix("happy agent ").and_then(|c| c.split_whitespace().next());
            assert!(
                verb.is_some_and(|v| ["whoami", "ls", "prompt", "wait", "read", "spawn"].contains(&v)),
                "가르치지 않는 낱말의 줄 — {cmd}"
            );
            assert!(!cmd.contains("--wait"), "prompt 를 --wait 로 친다 — {cmd}");
        }
        // 여는 줄은 하나고, 묻는 절에만 선다.
        let open = section("No idle worker left");
        let spawns: Vec<&&str> = commands.iter().filter(|c| c.starts_with("happy agent spawn")).collect();
        assert_eq!(
            spawns,
            [&"happy agent spawn --prompt \"$(cat <file>)\" --agent <agent> --model <model> --effort <effort>"],
            "여는 줄이 하나가 아니거나 다른 깃발이 섰다"
        );
        assert!(open.contains(*spawns[0]), "여는 줄이 묻는 절 밖에 섰다");
        assert!(open.contains("ask the person **once**") && open.contains("only on their yes"), "묻지 않고 연다");
        assert!(
            open.contains("**it runs with permission prompts bypassed.**")
                && open.contains("`--dangerously-skip-permissions`"),
            "권한 묻기를 건너뛴다고 안 말한다"
        );
        assert_eq!(
            text.matches("--dangerously").count(),
            open.matches("--dangerously").count(),
            "권한 건너뛰기가 밖에 섰다"
        );
        assert!(
            open.contains("`spawnModelOptions`")
                && open.contains("never fill in a value they left out")
                && open.contains("Never fall back"),
            "사람이 안 고른 에이전트·모델을 지어낸다"
        );
        // 기다림은 보내기 전에 백그라운드로 — 뒤에 띄우면 짧은 턴을 놓치고 시간이 다할 때까지 선다.
        let send = section("Send work");
        let wait_at = send.find("happy agent wait <id> --until turn-end").expect("보내기 절에 기다림이 없다");
        let prompt_at = send.find("happy agent prompt <id> \"$(cat <file>)\"").expect("보내기 절에 prompt 가 없다");
        assert!(
            wait_at < prompt_at && send.contains("run_in_background"),
            "기다림을 보내기 전에 백그라운드로 안 띄운다"
        );
        // Bash 는 백그라운드 명령을 따로 이르지 않으면 30분에 멈춘다 — 한 시간 기다림이 그 전에 죽는다(리뷰 moai-l244).
        assert!(send.contains("`3660000`"), "백그라운드 기다림의 Bash timeout 을 안 이른다");
        // spawn 은 별칭을 안 받는다 — 2-1 의 `opus` 를 그대로 주면 `invalid_spawn_options` 다(리뷰 moai-l244).
        assert!(open.contains("Spawn takes no alias"), "2-1 의 모델 낱말을 spawn 에 그대로 준다");
        assert!(send.contains("`from: <your ListAgents name>`"), "prompt 에 보낸 이를 안 싣는다");
        assert!(send.contains("names the worker as `saycode <id>`"), "보낸 노트가 /clear 로 바뀌는 이름을 든다");
        // 이름과 Saycode id 를 잇는 짝은 없다 — 두 목록을 가른다: Saycode 의 줄은 여기서, `ListAgents` 의 후보는 짝이
        // `saycode` 로 표하지 않은 줄뿐이다(develop 머지 — 짝은 남의 환경을 안 읽는다).
        assert!(
            text.contains("**Nothing pairs a `ListAgents` name with a Saycode id**")
                && text.contains("**left out of the supervisor's 2**"),
            "두 목록을 안 가르고 이름과 id 를 잇는다"
        );
        assert!(text.contains("**A report is tied to the work, not to a name.**"), "보고를 이름으로 일꾼에 잇는다");
        let clear = section("Clear a worker");
        for gate in [
            "**Its report is checked**",
            "`Report-checked:`",
            "**Its row reads `idle`**",
            "**The person is not talking to it.**",
        ] {
            assert!(clear.contains(gate), "비우기 전의 조건 {gate} 가 없다");
        }
        assert!(clear.contains("    happy agent prompt <id> /clear\n"), "비우는 줄이 없다");
        assert!(clear.contains("\"Send work\" needs no name"), "비운 뒤 바뀐 이름에 기댄다");
        let stall = section("When a worker stalls");
        assert!(stall.contains("**tell the person**") && stall.contains("Do not answer it"), "멈춘 일꾼에 대신 답한다");
        assert!(stall.contains("`moai-recover`"), "죽은 세션을 되살리기로 안 보낸다");
        assert!(text.contains("If it does not answer `\"ok\":true`"), "whoami 가 실패하면 물러서지 않는다");
        assert!(text.contains("**Saycode first, tmux second**"), "Saycode 가 먼저라는 사람의 결정이 없다");
        // 감독 글이 대는 절은 이 스킬에 서 있고, 감독 글은 `happy agent` 를 직접 안 친다.
        let supervise = supervise();
        assert!(
            supervise.contains("**Inside Saycode, load `moai-saycode` too — it comes first.**"),
            "감독이 moai-saycode 를 안 읽는다"
        );
        assert!(!supervise.contains("happy agent"), "감독 글이 happy agent 를 직접 친다");
        let mut named = 0;
        for piece in supervise.split("`moai-saycode`, ").skip(1) {
            let mut rest = piece;
            while let Some(after) = rest.strip_prefix('"') {
                let (heading, tail) = after.split_once('"').expect("닫는 따옴표가 없다");
                let heading = heading.replace('\n', " ");
                named += 1;
                assert!(text.contains(&format!("\n## {heading}\n")), "감독 글이 없는 절 \"{heading}\" 을 댄다");
                rest = tail.strip_prefix(" and ").unwrap_or("");
            }
        }
        assert!(named >= 5, "감독 글이 Saycode 스킬의 절을 안 댄다 — {named}");
        assert!(
            worker().contains("sent as a Saycode prompt\n(`moai-saycode`)"),
            "일꾼이 prompt 의 보낸 이를 못 읽는다"
        );
    }

    /// **`moai-recover` 는 제가 연 칸만 만지고, 되살리는 줄은 `--resume` 하나다**(2026-10-10 사용자 결정, moai-uqf7).
    /// 되살려 달라는 말이 곧 허락이라 묻지 않고 칸을 열지만, 금은 `moai-tmux` 와 같다 — 이름 댄 칸, 죽이지 않기, 헤드리스
    /// 없음, 빈 입력 칸에만 붙이기. tmux 와 cmux 밖이면 칠 줄을 내기만 한다. 차례는 일꾼 먼저, 감독 마지막이다 — 감독의
    /// `ListAgents` 가 일꾼을 봐야 한다. 짝에 없는 것은 대화 기록에서 읽고, 둘째 짝은 적지 않는다.
    #[test]
    fn the_recover_skill_resumes_into_its_own_panes() {
        let text = recover();
        let calls = tmux_calls(&text);
        assert!(calls >= 5, "되살리기 스킬의 tmux 명령을 못 셌다 — {calls}");
        let calls = cmux_calls(&text);
        assert!(calls >= 4, "되살리기 스킬의 cmux 명령을 못 셌다 — {calls}");
        never_kills_nor_runs_headless(&text);
        // cmux 안에서도 아무것도 닫지 않고 초안 가드를 건너뛰지 않는다(moai-p5sz.kfi).
        let never = section(&text, "## What never happens");
        for gone in ["`close-surface`", "`close-workspace`", "`close-window`", "`--force`"] {
            assert!(never.contains(gone), "되살리기의 하지 않는 것에 {gone} 가 없다");
        }
        // 짝은 하나다 — `~/.claude/sessions` 를 읽는 둘째 파이썬이 서면 기록의 꼴이 바뀌는 날 한쪽만 고쳐진다.
        assert_eq!(text.matches("~/.claude/sessions/*.json").count(), 1, "세션 기록을 읽는 짝이 둘이다");
        // 산 줄이 하나도 없다고 짝이 멈추면 아무것도 안 되살린다 — 그 판의 `dead` 를 믿으면 산 세션을 한 번 더 띄운다.
        let dead = section(&text, "## 1. Find the dead");
        assert!(dead.contains("Bring nothing back"), "짝이 산 줄을 못 읽는 판에도 되살린다");
        // 되살리기가 연 칸도 셸 대신 remain-on-exit 다(moai-jn8d.ni8).
        assert!(!text.contains("exec bash") && !text.contains("set-option -p -t <pane> remain-on-exit"));
        // 띄우는 줄은 넷 — tmux 칸, cmux 탭(moai-p5sz.kfi), herdr 칸(moai-hjy0.8ih), 셋 밖에서 사람이 칠 줄. 깃발은 `--resume` 하나다. 코드 줄에서
        // `claude ` 를 든 줄을 다 센다 — `--resume` 앞에 다른 깃발(`--model …`)을 끼운 줄도 걸려야 한다.
        let launches: Vec<&str> = text.lines().filter(|l| l.starts_with("    ") && l.contains("claude ")).collect();
        assert_eq!(
            launches,
            [
                "    tmux split-window -P -F '#{pane_id}' -t \"$TMUX_PANE\" -c \"<cwd>\" 'claude --resume <sessionId>' \\; set-option -p remain-on-exit on",
                "    cmux --id-format both new-split right --surface \"$CMUX_SURFACE_ID\" --command 'cd \"<cwd>\" && claude --resume <sessionId>'",
                "    herdr agent start <name> --kind claude --pane <new-pane> -- --resume <sessionId>",
                "    cd \"<cwd>\" && claude --resume <sessionId>",
            ],
            "claude 를 띄우는 줄이 넷이 아니거나 다른 깃발이 섰다"
        );
        for flag in ["claude -p", "--dangerously", "--permission-mode"] {
            assert_eq!(text.matches(flag).count(), 1, "{flag} 가 하지 않는 것 밖에도 섰다");
        }
        let open = section(&text, "## 5. Inside tmux — open a pane each");
        let tabs = section(&text, "## 6. Inside cmux — open a tab each");
        let outside = section(&text, "## 8. Outside tmux, cmux and herdr — say what to type");
        assert!(open.contains("paste-buffer -p -d -b moai-recover -t <pane>"), "여러 줄을 붙이기로 안 싣는다");
        assert!(outside.contains("open nothing"), "tmux·cmux 밖에서도 칸을 연다");
        assert!(open.contains("does not start with `/tmp/cmux-`"), "되살리기가 cmux 의 가짜 TMUX 를 tmux 로 읽는다");
        // cmux 의 판은 제 글이 잰다 — `moai-cmux` 는 고른 사람에게만 서서 그 절을 대면 없는 글을 가리킨다.
        assert!(tabs.contains("`cmux capabilities` lists `surface.input_state`"), "되살리기가 cmux 의 판을 안 잰다");
        assert!(
            tabs.contains("    cmux paste --surface <surface> --submit - < <file>"),
            "cmux 탭에 한 덩이로 안 붙인다"
        );
        assert!(tabs.contains("do not paste again either"), "못 누른 붙이기를 cmux 탭에 또 붙인다");
        assert!(
            tabs.contains("when it prints an error instead of a\n`methods` list"),
            "판을 재는 줄의 오류를 옛 판으로 읽는다"
        );
        assert!(tabs.contains("(\"Is the input box empty\"\nabove"), "cmux 탭에 붙이기 전에 입력 칸을 안 본다");
        // 죽은 Claude Code 가 남긴 칸도 `empty` 로 읽힌다 — 되살린 세션이 그 탭에서 살아 있어야 붙인다.
        assert!(
            tabs.contains("the session map reads the resumed session `alive` in that tab"),
            "죽은 탭의 셸에 붙인다"
        );
        // 한 줄로 쪼개는 칸은 자리가 다하면 거절된다 — 남은 세션은 감독까지 7 의 줄을 받는다.
        assert!(
            tabs.contains("**If cmux refuses a split**") && tabs.contains("the supervisor among them"),
            "칸이 더 안 열릴 때 남은 세션을 버린다"
        );
        assert!(!text.contains("`moai-cmux`"), "되살리기가 심기지 않았을 수 있는 moai-cmux 를 댄다");
        // 빈 입력 칸의 잣대는 제 글 안에 선다 — `moai-tmux` 는 고른 사람에게만 심기니(moai-3r7l) 그 절을 대면 없는
        // 글을 가리킨다(moai-o9je). 잣대는 `moai-tmux` 와 한 상수다.
        assert!(!text.contains("`moai-tmux`, \"Is the"), "되살리기가 심기지 않았을 수 있는 moai-tmux 의 절을 댄다");
        let rule = &text[text.find("\n## Is the input box empty\n").expect("되살리기에 빈 입력 칸의 절이 없다")..];
        let rule = &rule[..rule.find("\n## 1. Find the dead").expect("빈 입력 칸의 절이 1 앞에 안 선다")];
        assert!(rule.contains(EMPTY_BOX) && tmux().contains(EMPTY_BOX), "두 스킬이 빈 입력 칸의 잣대를 따로 적는다");
        assert!(rule.contains(CMUX_EMPTY_BOX) && cmux().contains(CMUX_EMPTY_BOX), "cmux 의 빈 입력 칸 잣대가 갈렸다");
        assert!(
            EMPTY_BOX.contains("#{pane_in_mode}") && EMPTY_BOX.contains("capture-pane -p -e"),
            "잣대가 칸을 안 본다"
        );
        assert!(open.contains("(\"Is the input box empty\" above)"), "붙이기 전에 입력 칸을 안 본다");
        assert!(text.contains("**Their asking is the yes:**"), "되살려 달라는 말을 허락으로 안 읽는다");
        assert!(text.contains("**Workers first, the supervisor last**"), "일꾼 먼저·감독 마지막의 차례가 없다");
        assert!(
            text.contains("their names may have changed — run `ListAgents` again**"),
            "감독에게 일꾼의 이름이 바뀌었을 수 있다고 안 이른다"
        );
        // 이미 되살아난 것은 거른다 — 같은 세션을 두 칸에서 되살리면 두 창이 한 대화를 이어 쓴다.
        assert!(text.contains("**Drop it when it is back already**"), "이미 되살아난 세션을 안 거른다");
        // 사람이 감독을 먼저 되살려 그 창에서 부르면 제 줄이 그 id 를 든다 — 제 줄을 빼면 제 대화를 한 번 더 연다.
        assert!(text.contains("**your own row included**"), "제 줄이 든 id 를 이미 되살아난 것으로 안 읽는다");
        // 루트에는 산 세션이 여럿 선다 — 같은 cwd 로 거르면 루트의 죽은 감독이 늘 빠진다.
        assert!(text.contains("The\n  root is not such a place"), "루트에서도 같은 cwd 로 거른다");
        // 끝나지 못한 백그라운드 일과 끊긴 target 링크(moai-uqf7.e7z).
        assert!(
            text.contains("`<task-notification>`")
                && text.contains("`Async agent launched`")
                && text.contains("`moved to the background (ID: <id>)`"),
            "끝나지 못한 서브에이전트를 결과 글로 안 찾는다"
        );
        assert!(text.contains("mkdir -p /tmp/cargo-target/<name>"), "끊긴 target 링크를 다시 안 세운다");
        assert!(text.contains("Do not build it yourself"), "되살리는 쪽이 빌드한다");
        // 일꾼의 대화 기록은 처음 선 자리(루트)의 슬러그 밑에 남는다 — id 로 찾는다.
        assert!(text.contains("ls ~/.claude/projects/*/<sessionId>.jsonl"), "대화 기록을 id 로 안 찾는다");
        // 감독과 tmux 의 글이 죽은 세션의 자리에서 이 스킬을 댄다.
        assert!(supervise().contains("load `moai-recover`"), "감독 글이 되살리기를 안 댄다");
        assert!(tmux().contains("back is `moai-recover`"), "tmux 스킬의 멈춘 일꾼 절이 되살리기를 안 댄다");
    }

    /// **되살리기의 herdr 절(7)은 묻지 않고 칸을 열되, 줄은 `--resume` 하나이고 거절 뒤에는 더 안 연다**(2026-12-01 사용자 결정,
    /// moai-hjy0). 쪼개는 줄은 제 칸(`--pane "$HERDR_PANE_ID"`)을 대고 포커스를 안 가져가며 `--cwd` 로만 경로를 받고, 띄우는
    /// 줄은 `--` 뒤에 `--resume <sessionId>` 하나다. 판(0.8.0)과 빈 입력 칸의 잣대는 이 글에 싣는다 — `moai-herdr` 는
    /// 고른 사람에게만 심긴다. 붙이기 앞에 칸을 따로 한 번 보고, `--` 도 `--wait` 도 안 붙인다. cmux 절은 herdr 안에서 물러선다.
    #[test]
    fn the_recover_skill_resumes_into_herdr_panes_only_as_it_says() {
        let text = recover();
        let never = section(&text, "## What never happens");
        for gone in ["`pane close`", "`tab close`", "`workspace close`", "`server stop`", "`--focus`"] {
            assert!(never.contains(gone), "되살리기의 하지 않는 것에 herdr 의 {gone} 가 없다");
        }
        assert!(never.contains("`.result.pane.pane_id`"), "herdr 에서 친 칸을 split 이 낸 id 로만 댄다고 안 적었다");
        assert!(
            never
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("`$HERDR_PANE_ID`, is named in one place, to read its layout and split it"),
            "제 칸 $HERDR_PANE_ID 를 레이아웃 읽기와 쪼개기 한 자리에만 댄다고 안 적었다"
        );
        assert!(!text.contains("`moai-herdr`"), "되살리기가 심기지 않았을 수 있는 moai-herdr 를 댄다");
        let rule = &text[text.find("\n## Is the input box empty\n").expect("빈 입력 칸의 절이 없다")..];
        let rule = &rule[..rule.find("\n## 1. Find the dead").unwrap()];
        assert!(
            rule.contains("Inside herdr:") && rule.contains(HERDR_EMPTY_BOX),
            "herdr 의 빈 입력 칸 잣대를 제 글에 안 싣는다"
        );
        assert!(rule.contains("its `pane` column reads `-`"), "herdr 안에서 지도의 pane 칸을 읽는다");

        let herdr = section(&text, "## 7. Inside herdr — open a pane each");
        // 조건: 표식 · 제 칸 · `$TMUX` · 판. 하나라도 빠지면 다른 멀티플렉서 안에서도, 칸 없는 셸에서도 선다.
        for gate in [
            "`HERDR_ENV` is `1` and `$HERDR_PANE_ID` is set",
            "`$TMUX` is not set or is cmux's\nstand-in",
            "a real tmux inside a herdr pane is 5",
            "    herdr --version\n    herdr pane current --current\n",
            "older than 0.8.0",
            "prints an error instead",
            "there is no pane of yours to split",
        ] {
            assert!(herdr.contains(gate), "herdr 절의 조건에 {gate:?} 가 없다");
        }
        assert!(
            herdr.contains("tell the person that this way needs herdr 0.8.0, and go to 8"),
            "옛 판에서 8 로 안 간다"
        );
        // 쪼개고 띄우는 줄은 하나씩이고 깃발이 정해져 있다.
        let lines: Vec<&str> = herdr.lines().filter(|l| l.starts_with("    herdr ")).collect();
        assert_eq!(
            lines,
            [
                "    herdr --version",
                "    herdr pane current --current",
                "    herdr pane layout --pane \"$HERDR_PANE_ID\" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'",
                "    herdr pane split --pane \"$HERDR_PANE_ID\" --direction <direction> --cwd \"<cwd>\" --no-focus",
                "    herdr agent start <name> --kind claude --pane <new-pane> -- --resume <sessionId>",
                "    herdr agent list | jq -r '.result.agents[].name // empty'",
                "    herdr agent get <pane>",
                "    herdr agent prompt <pane> \"$(cat <file>)\"",
            ],
            "herdr 절의 줄이 정한 여덟이 아니다"
        );
        assert!(
            herdr.contains("**Nothing after `--` but `--resume <sessionId>`**, as in 5 and 6."),
            "`--` 뒤에 다른 깃발을 허락한다"
        );
        // 쪼갤 때마다 제 칸이 좁아진다 — 방향은 칸의 크기로 고르고, 못 읽으면 `down` 이다(`moai-herdr` 와 같은 규칙).
        assert!(
            herdr.contains("`right` when `width` is at least twice `height`, and `down` otherwise")
                && herdr.contains("use `down` and tell the person"),
            "쪼개는 방향을 칸의 크기로 안 고른다"
        );
        // 시간이 다한 `agent start` 도 Claude 를 띄웠을 수 있다 — 8 의 줄을 내기 전에 그 칸을 한 번 본다.
        let flat = herdr.replace('\n', " ");
        assert!(
            flat.contains(
                "When the split made a new pane, look once at it as its own call before that session is handed any line"
            ),
            "시간이 다한 시작이 띄운 세션에 8 의 줄을 또 낸다"
        );
        // 열린 판정(칸이 만들어졌으면 `agent` 가 `claude` 이고 그 `sessionId` 일 때)과 그 look 은 8 의 줄보다 앞선다.
        let refuses = herdr.find("**If herdr refuses**").expect("거절 갈래가 없다");
        let get = herdr.find("    herdr agent get <pane>").expect("`agent get` 줄이 없다");
        let open = flat
            .find("When `agent` reads `claude` and `agent_session.value` is that `sessionId`, the session is open: do not hand out its line, and do not start it again. Otherwise it gets the lines of 8.")
            .expect("열린 판정이 `agent` 와 `sessionId` 둘을 대고, 아니면 8 의 줄이라고 안 적었다");
        assert!(
            !herdr[refuses..get].contains("lines of 8") && !herdr[refuses..get].contains("line of 8"),
            "8 의 줄이 열린 판정을 하는 look 보다 앞선다"
        );
        let flat_get = flat.find("herdr agent get <pane>").unwrap();
        assert!(flat_get < open, "열린 판정이 look 보다 앞선다");
        // 어느 갈래든 남은 세션(감독 포함)은 8 의 줄을 받는다 — 열린 갈래의 "더 열지 않는다" 가 그들을 칸도 줄도 없이 두지 않는다.
        let either = flat
            .find("Either way, the sessions left, the supervisor among them, get the lines of 8.")
            .expect("남은 세션이 어느 갈래든 8 의 줄을 받는다고 따로 안 적었다");
        assert!(open < either, "남은 세션의 문장이 열린 판정보다 앞선다");
        // 뒤늦게 뜬 Claude 는 한 번의 look 이 놓칠 수 있다 — 줄을 받은 사람이 치기 전에 그 칸을 보게 말한다.
        assert!(
            herdr.replace('\n', " ").contains(
                "tell the person to look at that pane before typing the line: if Claude Code came up there with that session, it is already open, and the line is not typed"
            ),
            "연 칸의 세션에 8 의 줄을 줄 때 치기 전에 그 칸을 보라고 안 이른다"
        );
        assert_eq!(herdr.matches("--timeout").count(), 1, "시간 한도를 건드린다");
        assert!(herdr.contains("**never lengthen it with `--timeout`**"));
        assert!(herdr.contains("`--pane \"$HERDR_PANE_ID\"` is not optional"), "칸을 안 댄 쪼개기를 막지 않는다");
        // 일꾼 먼저, 감독 마지막 — 줄 앞의 차례 말과 `--no-focus` 가 선다.
        assert!(herdr.contains("in that order"), "열기의 차례를 안 이른다");
        // 거절 — 더 열지 않고, 그 세션과 남은 세션(감독 포함)은 8 의 줄, 닫지 않는다.
        for refuse in [
            "**If herdr refuses**",
            "open no more",
            "do not try the same\npane again",
            "close nothing",
            "a\n`--resume` that fails at once, no such conversation, is one",
        ] {
            assert!(herdr.contains(refuse), "herdr 절의 거절에 {refuse:?} 가 없다");
        }
        assert!(!herdr.contains("open one more") && !herdr.contains("`pane close`"), "거절 뒤 더 열거나 닫는다");
        // 붙이기: 칸을 따로 한 번 본 뒤에, 한 줄로, `--` 없이 `--wait` 없이.
        let look = herdr.find("Then, as a separate call per pane, look once").expect("붙이기 앞에 칸을 안 본다");
        let paste = herdr.find("    herdr agent prompt <pane> \"$(cat <file>)\"").expect("붙이는 줄이 없다");
        assert!(
            look < paste && herdr[look..paste].contains("(\"Is the input box empty\"\nabove"),
            "붙이기 앞에 빈 입력 칸을 안 본다"
        );
        assert!(herdr[look..paste].contains("the session map reads the resumed session `alive`"), "죽은 칸에 붙인다");
        assert_eq!(herdr.matches("herdr agent prompt").count(), 1, "붙이는 줄이 하나가 아니다");
        for part in ["**Put no `--` before it**", "**do not add `--wait`**", "do not try again"] {
            assert!(herdr.contains(part), "붙이기에 {part:?} 가 없다");
        }
        assert!(
            herdr.contains("A question in the pane (trusting the\nfolder, say) is the person's to answer"),
            "칸의 물음에 대신 답한다"
        );
        // herdr 명령은 이 절 말고는 잣대 상수에만 선다 — 칸을 안 대는 줄이 없어야 한다.
        let elsewhere = text.replace(herdr, "").replace(HERDR_EMPTY_BOX, "").replace(SESSIONS, "");
        assert!(
            !elsewhere.lines().any(|l| l.trim_start().starts_with("herdr ")),
            "herdr 줄이 7 절과 빈 입력 칸의 잣대 밖에 섰다"
        );
        for line in HERDR_EMPTY_BOX.lines().filter(|l| l.starts_with("    herdr ")) {
            assert!(line.contains("<pane>"), "칸을 안 댄 잣대 줄 — {line}");
        }
        // cmux 절은 herdr 안에서 서지 않는다 — cmux 탭 안의 herdr 에 친 것은 herdr 로 간다.
        let tabs = section(&text, "## 6. Inside cmux — open a tab each");
        assert!(
            tabs.contains("and `HERDR_ENV` is not `1` (a herdr running in a cmux tab is 7)"),
            "cmux 절이 herdr 안에서도 선다"
        );
        // 발동어도 herdr 칸을 대고, 허락을 다시 묻지 않는다고 적는다.
        assert!(text.contains("tmux pane, cmux tab or herdr pane, or prints the command to type"));
        assert!(
            text.contains("inside tmux, cmux or herdr you open the panes without asking"),
            "herdr 안에서 다시 묻는다"
        );
    }

    /// **절을 하나씩 밀면 글 안의 번호가 같이 밀린다**(moai-hjy0.8ih) — 하나라도 남으면 사람이 엉뚱한 절로 간다. 절 제목은 1~9
    /// 로 차례대로 서고, "go to N" 은 밖 절(8)만, "(N)" 은 1·2 와 Saycode 절(9)만, "the lines of N" 은 짝(1)과 밖 절(8)만 가리킨다.
    #[test]
    fn the_recover_skill_points_at_the_section_it_means() {
        let text = recover();
        let headings: Vec<&str> =
            text.lines().filter(|l| l.starts_with("## ") && l.as_bytes()[3].is_ascii_digit()).collect();
        let titles = [
            "## 1. Find the dead",
            "## 2. Draw the state each was in",
            "## 3. Point out what died with it",
            "## 4. The text each one gets",
            "## 5. Inside tmux — open a pane each",
            "## 6. Inside cmux — open a tab each",
            "## 7. Inside herdr — open a pane each",
            "## 8. Outside tmux, cmux and herdr — say what to type",
            "## 9. Saycode sessions — say how to reopen them",
        ];
        assert_eq!(headings, titles, "절 번호가 1~9 로 차례대로 안 선다");
        // "go to" 와 "gets the line of" 는 예외 없이 한 절만 가리킨다. "the lines of" 만 짝(1)을 가리키는 "the lines of 1 below" 를 예외로 둔다.
        for (prefix, allowed) in [("go to ", "8"), ("the lines of ", "8"), ("gets the line of ", "9")] {
            let rests: Vec<&str> =
                text.split(prefix).skip(1).filter(|r| r.starts_with(|c: char| c.is_ascii_digit())).collect();
            assert!(!rests.is_empty(), "{prefix:?} 참조를 못 찾았다");
            for rest in rests {
                let ok = rest.starts_with(allowed) || (prefix == "the lines of " && rest.starts_with("1 below"));
                assert!(
                    ok,
                    "{prefix:?} 가 {:?} 를 가리킨다 — {allowed} 절(짝은 \"1 below\")이어야 한다",
                    &rest[..rest.len().min(10)]
                );
            }
        }
        // 8 의 줄을 받는 자리는 셋이다 — cmux 의 거절, herdr 의 거절(그 세션과 남은 세션).
        assert_eq!(text.matches("the lines of 8").count(), 3, "8 의 줄을 받는 자리가 셋이 아니다");
        assert_eq!(text.matches("the lines of 1 below").count(), 1, "짝을 가리키는 참조가 하나가 아니다");
        // 괄호 참조: Saycode 절(9) 말고는 짝(1)·상태(2)뿐이다 — `(8)`·`(7)` 이 남으면 옛 번호다.
        let parens: Vec<char> = text
            .match_indices('(')
            .filter_map(|(at, _)| {
                let mut chars = text[at + 1..].chars();
                let (n, close) = (chars.next()?, chars.next()?);
                (n.is_ascii_digit() && close == ')').then_some(n)
            })
            .collect();
        assert_eq!(
            parens.iter().filter(|&&n| n == '9').count(),
            6,
            "Saycode 절(9)을 가리키는 참조가 여섯(1 둘·4·5·6·7)이 아니다 — {parens:?}"
        );
        assert!(parens.iter().all(|n| ['1', '2', '9'].contains(n)), "옛 번호의 괄호 참조가 남았다 — {parens:?}");
        assert!(!text.contains("in 7 or 8"), "cwd 가 안 드는 Saycode 의 줄까지 거둔다");
        // 밖 절(8)로 가는 길은 다섯이다 — cmux 의 옛 판·오류, herdr 의 옛 판·오류·칸 없는 셸. 하나가 빠지면 사람이 갈 곳이 없다.
        assert_eq!(text.matches("go to 8").count(), 5, "밖 절로 가는 길이 다섯이 아니다");
        // 못 싸는 경로의 줄에서 걷는 것은 밖 절의 줄이고, 번호를 옮긴 뒤에도 그 절을 가리킨다.
        assert!(text.contains("no pane or tab, no line of 8"), "못 싸는 경로가 옛 밖 절을 가리킨다");
    }

    #[test]
    fn a_path_placeholder_stands_in_double_quotes() {
        for skill in crate::skill::skills() {
            for (_, text) in skill.files {
                for bare in [
                    "-C <root>",
                    "-C <cwd>",
                    "cd <root>",
                    "cd <cwd>",
                    "<script> <root>",
                    "bash <script>",
                    "readlink <cwd>",
                    "test -e <cwd>",
                    "-c <root>",
                    "-c <cwd>",
                ] {
                    assert!(!text.contains(bare), "{} leaves {bare} bare", skill.name);
                }
            }
        }
        assert!(supervise().contains(PATH_QUOTES));
        assert!(recover().contains(PATH_QUOTES));
        assert!(supervise().contains("stop this round"));
        // 못 싸는 `cwd` 는 빠질 것을 다 뺀 뒤의 후보에만 선다 — 앞에 서면 이미 돌아온 대화까지 사람에게
        // 손으로 되살리라고 넘긴다. 셸 줄은 2·3 의 읽기까지 안 짓고, `cwd` 가 안 드는 8 은 그대로 둔다.
        let text = recover();
        let dead = section(&text, "## 1. Find the dead");
        let unquotable = dead.find("If a candidate still standing after the drops above").unwrap();
        assert!(unquotable > dead.find("**Drop old crashes.**").unwrap(), "못 싸는 경로가 빼기보다 앞에 선다");
        assert!(dead[unquotable..].contains("no `git -C`, `readlink` or `test -e` in 2\nand 3"));
        assert!(!dead.contains("in 7 or 8"), "cwd 가 안 드는 Saycode 의 줄까지 거둔다");
        let cmux = cmux();
        for heading in ["## No idle worker left", "### Open a Codex worker"] {
            assert!(section(&cmux, heading).contains("contains `!`"));
            assert!(section(&cmux, heading).contains(r"'\''"));
        }
        assert!(section(&recover(), "## 6. Inside cmux — open a tab each").contains(r"'\''"));
        assert!(section(&recover(), "## 6. Inside cmux — open a tab each").contains("contains `!`"));
        assert!(section(&recover(), "## 8. Outside tmux, cmux and herdr — say what to type").contains("contains `!`"));
    }

    #[test]
    #[cfg(unix)]
    fn the_supervisor_names_a_root_its_shell_lines_cannot_quote() {
        let Some(python3) = tool("python3") else { return };
        let text = supervise();
        let at = text.find("python3 - \"$(git worktree list --porcelain | sed").unwrap();
        let python = text[at..].split_once("<<'PY'\n").unwrap().1.split("\nPY").next().unwrap();
        // 파이썬은 `realpath` 로 낸다 — macOS 의 임시 자리는 `/private` 로 가는 링크라 푼 자리로 견준다.
        let scratch = crate::scratch::Scratch::real("root-quotes");
        for (name, unsafe_path) in [
            ("space and ' quote", false),
            ("double\"quote", true),
            ("dollar$sign", true),
            ("back`tick", true),
            ("back\\slash", true),
        ] {
            let root = scratch.path().join(name);
            std::fs::create_dir(&root).unwrap();
            let out = std::process::Command::new(&python3)
                .args(["-c", python, root.to_str().unwrap(), root.to_str().unwrap()])
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            let said = String::from_utf8(out.stdout).unwrap();
            assert!(said.starts_with(&format!("root dir {}\n", root.display())));
            assert_eq!(said.contains(&format!("unquotable root {}\n", root.display())), unsafe_path, "{name}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn a_tracker_path_with_spaces_and_an_apostrophe_is_one_shell_word() {
        let scratch = crate::scratch::Scratch::new("tracker-quoted");
        let root = scratch.path().join("someone's repo");
        let below = root.join("src");
        std::fs::create_dir_all(&below).unwrap();
        std::fs::create_dir_all(root.join(".moai")).unwrap();
        std::fs::write(root.join(".moai/issues.jsonl"), "").unwrap();
        let git = |args: &[&str]| crate::git::isolated(&root).args(args).output().unwrap().status.success();
        assert!(git(&["init", "-q"]));
        let command = TRACKER_IN_GIT.replace("<root>", root.to_str().unwrap());
        let asks = || {
            std::process::Command::new("sh")
                .args(["-c", &command])
                .current_dir(&below)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap()
                .status
                .success()
        };
        assert!(!asks(), "an untracked tracker counts as tracked");
        assert!(git(&["add", ".moai"]));
        assert!(asks(), "the quoted root split or the apostrophe closed a quote");
    }

    /// **트래커가 git 밖이면 트래커 커밋을 건너뛴다**(moai-nzmp.ush). 감독과 일꾼이 같은 줄로 묻고, 그 줄은 무시되는가가
    /// 아니라 추적되는가를 묻는다 — 제외 줄을 나중에 더해도 이미 추적되던 트래커는 커밋이 돈다. 실제 git 으로 세 판을 잰다.
    #[test]
    fn a_tracker_out_of_git_skips_the_tracker_commits() {
        let work = worker();
        let before = &work[work.find("## Before the steps").unwrap()..work.find("## The steps").unwrap()];
        assert!(before.contains(TRACKER_IN_GIT), "일꾼 글이 트래커가 git 밖인지 안 묻는다");
        assert!(before.contains("\"commit with a path, as in 11\""), "건너뛸 걸음을 일꾼 글의 말로 안 댄다");
        // 그 말이 가리키는 걸음에 커밋의 꼴이 선다 — 집기 커밋을 걷은 뒤(moai-p8e9) 꼴이 "커밋하지 말라" 는 2 에 남아,
        // 2 를 읽는 일꾼 앞에 칠 커밋 한 줄이 섰다(리뷰 moai-p8e9.dnl).
        let eleven = &work[step_at(&work, "11")..step_at(&work, "12")];
        assert!(
            eleven.contains("\"a commit with a path, as in 11\", this is its shape"),
            "11 이 트래커 커밋의 꼴을 안 댄다"
        );
        let two = &work[step_at(&work, "2")..step_at(&work, "3")];
        assert!(!two.contains("git commit"), "커밋하지 않는 집기 걸음에 칠 커밋이 섰다");
        let shared = supervise();
        let shared = &shared[shared.find("## The shared root").unwrap()..];
        assert!(shared.contains(TRACKER_IN_GIT), "감독이 같은 줄로 안 묻는다 — 감독의 트래커 커밋 하나가 진다");
        // 한 걸음의 커밋에 매지 않는다 — 집기를 커밋하던 판에 "2 의 첫 커밋 앞" 에 매면 2 를 안 지나는 이어받기
        // 일꾼이 8·10 의 커밋에서 졌다. 지금 트래커 커밋은 8 과 11 이다.
        assert!(before.contains("before your first tracker commit"), "묻는 때를 2 의 커밋에 맸다");

        let s = crate::scratch::Scratch::new("tracker-in-git");
        let git =
            |args: &[&str]| crate::git::isolated(s.path()).args(args).output().expect("git 이 없다").status.success();
        // 줄의 `<root>` 는 감독이 채우는 자리라 시험의 저장소로 채운다. **그 밑의 하위 디렉터리에서 묻는다** — 맨 상대
        // 경로로 묻던 판은 뿌리 밑에 선 감독이 추적되는 트래커를 git 밖으로 읽었다(리뷰 moai-nzmp.nfj).
        let root = s.path().to_str().expect("시험 자리가 UTF-8 이 아니다").to_string();
        let below = s.path().join("src");
        let asks = || {
            let mut words = TRACKER_IN_GIT.split(' ').map(|w| if w == "\"<root>\"" { root.as_str() } else { w });
            assert_eq!(words.next(), Some("git"));
            crate::git::isolated(&below).args(words).output().expect("git 이 없다").status.success()
        };
        assert!(git(&["init", "-q"]));
        std::fs::create_dir_all(&below).unwrap();
        std::fs::create_dir_all(s.path().join(".moai")).unwrap();
        std::fs::write(s.path().join(".moai/issues.jsonl"), "").unwrap();
        std::fs::write(s.path().join(".git/info/exclude"), ".moai/\n").unwrap();
        assert!(!asks(), "제외된 트래커를 git 안으로 읽었다");
        std::fs::write(s.path().join(".git/info/exclude"), "").unwrap();
        assert!(git(&["add", ".moai"]) && git(&["commit", "-qm", "t"]));
        assert!(asks(), "추적되는 트래커를 git 밖으로 읽었다");
        std::fs::write(s.path().join(".git/info/exclude"), ".moai/\n").unwrap();
        assert!(asks(), "나중에 제외 줄을 더한 트래커를 git 밖으로 읽었다 — 그 커밋은 아직 돈다");
    }

    /// **4-3 의 멤버를 훅이 막으면 에픽 밑 backlog 로 세우고 보고에 한 줄로 싣는다**(moai-nzmp.e05). 거절문이 내민 남의
    /// 에픽에 세우지 않는다. 일꾼이 읽을 근거 줄의 머리는 훅이 실제로 내는 글이다(moai-pyi4.w47) — 한쪽만 바꾸면 붉어진다.
    #[test]
    fn a_refused_member_is_parked_under_the_epic_and_reported() {
        let work = worker();
        let steps = numbered_steps(&work);
        let at = steps.find("4-3. ").expect("4-3 이 없다");
        let four3 = &steps[at..at + steps[at..].find("\n5. ").unwrap()];
        for piece in [PARKED_MEMBER, REFUSED_MEMBER, "Why this session holds them:"] {
            assert!(four3.contains(piece), "4-3 에 {piece} 가 없다");
        }
        // 훅이 실제로 내는 머리와 견준다 — `hook.rs` 의 글자를 찾던 판은 그 파일의 시험 단언에 걸려 푸르렀다.
        assert_eq!(
            crate::i18n::say(crate::i18n::Lang::En, "hook.vouch_head"),
            "Why this session holds them:",
            "훅의 근거 줄 머리가 바뀌었다"
        );
        // 그 머리는 화면 말로 오고, 넘치는 거절에는 없다 — 영어 머리만 찾는 일꾼은 한국어 화면에서 근거를 못 읽는다.
        assert!(four3.contains("screen's language"), "4-3 이 근거 줄 머리가 화면 말로 온다고 안 한다");
        let head = REFUSED_MEMBER.split(':').next().unwrap();
        let twelve = &steps[step_at(steps, "12")..];
        assert!(twelve.contains(&format!("`{head}:`")), "보고가 막힌 멤버 줄을 안 싣는다");
        let check = supervise();
        let check = &check[check.find("**5. Check the report").unwrap()..];
        assert!(check.contains(&format!("**A `{head}:` line**")), "감독이 막힌 멤버 줄을 안 읽는다");
        assert!(check.contains(RECALL), "감독이 막힌 멤버를 에픽으로 안 펼친다");
        // 일꾼이 7-1 에서 스스로 되찾은 것을 감독이 또 펼치면 같은 멤버가 둘 선다 — promote 는 닫힌 backlog 도 펼친다.
        let refused = &check[check.find(&format!("**A `{head}:` line**")).unwrap()..check.find(RECALL).unwrap()];
        assert!(refused.contains("do not\nunfold it"), "감독이 일꾼이 되찾은 막힌 멤버를 또 펼친다");
    }

    /// **리뷰 명령이 끝내 막히면 손으로 보고, 손으로 봤다고 첫 줄에 밝힌다**(moai-nzmp.ayq). 세션 길(7)과 서브에이전트의
    /// 리뷰 브리프가 같은 머리를 싣는다 — 머리 없는 손 리뷰는 다음 사람이 리뷰 명령의 말로 읽는다.
    #[test]
    fn a_refused_review_is_run_by_hand_and_says_so() {
        let work = worker();
        let steps = numbered_steps(&work);
        let seven = &steps[step_at(steps, "7")..steps.find("\n7-1. ").unwrap()];
        assert!(seven.contains("**If the review stays refused**"), "7 에 막힌 리뷰의 길이 없다");
        let branches = worker_branches();
        // 그 절에서 끊는다(리뷰 moai-w25x.54r) — 뒤의 리뷰 브리프가 같은 머리를 들어, 끝까지 자르면 이 절에서 빠져도 푸르다.
        let by_hand = section(&branches, "## When the review stays refused");
        assert!(seven.contains("\"When the review stays refused\""), "7 이 막힌 리뷰의 절을 안 댄다");
        assert!(by_hand.contains(MANUAL_REVIEW), "7 의 손 리뷰가 머리를 안 단다");
        assert!(seven.contains("do not work around the hook"), "7 이 훅을 비켜 가지 말라고 안 한다");
        assert!(review_brief().contains(MANUAL_REVIEW), "리뷰 브리프가 손 리뷰의 머리를 안 싣는다");
        assert!(!MANUAL_REVIEW.contains("/code-review"), "머리가 리뷰 명령을 글자로 들어 브리프의 셈을 늘린다");
        // 서브에이전트 길의 일꾼은 손으로 봤다는 것을 돌려받은 글로만 안다 — 첫 줄(`Model ran:`)은 10 이 모델 이름으로
        // 베끼니 둘째 줄에 싣는다. 거기 덧붙이면 `anthropic/<모델> manual` 이 `work` 가 못 읽는 줄이 된다.
        assert!(
            review_brief().contains("second line is Manual review"),
            "리뷰 서브에이전트가 손 리뷰를 일꾼에게 안 알린다"
        );
        assert!(
            steps.contains("second line says `Manual review`"),
            "10 이 손 리뷰의 표를 리뷰 이슈의 모델 줄에 안 단다"
        );
    }

    /// **세션 일꾼의 일한 AI 줄이 빠지지 않는다**(moai-nzmp.fi4). 리뷰 이슈의 줄은 세션도 적고, 닫은 뒤 줄 없는 멤버를
    /// 찾는 줄을 일꾼과 감독이 함께 친다.
    #[test]
    fn a_session_worker_leaves_no_member_without_its_line() {
        let work = worker();
        let steps = numbered_steps(&work);
        let ten = &steps[step_at(steps, "10")..step_at(steps, "11")];
        let sub = ten.find("**In a subagent**").expect("10 에 서브에이전트 줄이 없다");
        assert!(ten[..sub].contains(REVIEW_WORK), "세션 일꾼이 리뷰 이슈의 모델 줄을 안 적는다");
        assert!(ten.contains(UNWRITTEN), "10 이 줄 없는 멤버를 안 찾는다");
        let check = supervise();
        let check = &check[check.find("**5. Check the report").unwrap()..check.find("## The shared root").unwrap()];
        assert!(check.contains(UNWRITTEN), "감독이 세션 일꾼의 줄을 안 본다");
        assert!(UNWRITTEN.contains("--all"), "이미 닫은 멤버가 빠진다");
        // 그 줄은 이 창이 안 한 멤버(앞 회차·이어받기)도 낸다 — 거기 이 창의 모델을 적으면 거짓 줄이다.
        assert!(
            ten.contains("finished before this epic came to you"),
            "10 이 앞 창이 끝낸 멤버에 이 창의 모델을 적게 한다"
        );
        assert!(check.contains("an earlier worker finished"), "감독이 앞 일꾼이 끝낸 멤버의 줄까지 이 일꾼에게 청한다");
    }

    /// **일꾼이 제 서브에이전트에 맡길 모델은 메시지의 한 줄이다**(moai-nzmp.x2h). 감독이 그 회차의 표를 옮겨 싣고, 일꾼은
    /// 조각을 맡긴 서브에이전트의 몫도 9-1 에 한 줄로 남긴다. `review` 는 사다리에 안 든다 — 7 의 몫이다.
    #[test]
    fn the_message_carries_the_subagent_ladder() {
        assert!(message().contains(SUBAGENTS_SLOT), "메시지에 서브에이전트 사다리가 없다");
        let supervise = supervise();
        assert!(slot_list(&supervise).contains("`<subagent ladder>`"), "감독이 사다리를 안 채운다");
        // 역할마다 effort 도 싣는다 — 감독이 일꾼을 `Agent` 의 effort 로 세우듯, 일꾼의 `complex` 조각도 그 역할의 effort 로 선다.
        assert!(
            supervise.contains("`bulk <model> (<effort>) · develop <model> (<effort>) · complex <model> (<effort>)`"),
            "사다리의 꼴이 없다"
        );
        // Codex 일꾼에게는 `Agent` 가 없다 — 사다리를 채우면 일꾼 글이 못 부를 도구를 시킨다.
        assert!(supervise.contains("It is `none` for a Codex\nworker"), "감독이 Codex 일꾼에게 사다리를 채운다");
        assert!(worker_codex().contains("`Subagents:`"), "Codex 일꾼 글이 사다리를 걷지 않는다");
        let work = worker();
        assert!(work.contains("effort: <its effort>"), "일꾼의 서브에이전트가 역할의 effort 없이 선다");
        let steps = numbered_steps(&work);
        let nine = &steps[steps.find("9-1. ").unwrap()..step_at(steps, "10")];
        assert!(nine.contains("(`Subagents:`)"), "9-1 이 서브에이전트의 몫을 안 적는다");
        // 서브에이전트 일꾼은 9-1 을 건너뛴다 — 제 서브에이전트의 몫은 보고의 줄로 감독에게 가야 남는다.
        assert!(
            nine.contains("`Subagent ran:`"),
            "서브에이전트 일꾼의 9-1 이 제 서브에이전트의 몫을 감독에게 안 넘긴다"
        );
        let twelve = &steps[step_at(steps, "12")..];
        assert!(
            twelve.contains("`Subagent ran: anthropic/<its real name> on <member>`"),
            "보고가 제 서브에이전트의 몫을 안 싣는다"
        );
        let check = &supervise[supervise.find("**5. Check the report").unwrap()..];
        assert!(
            check.contains("`Subagent ran: anthropic/<model> on <member>`"),
            "감독이 일꾼의 서브에이전트 몫을 안 적는다"
        );
    }
}
