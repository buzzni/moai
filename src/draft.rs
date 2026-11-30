//! `moai add --from` 이 받는 마크다운을 읽는다. **순수 함수다** — 파일도
//! 터미널도 모른다.
//!
//! 사람이 "좋다" 고 한 순간 에이전트가 에픽 하나와 이슈 여섯을 **한 번의
//! 호출로** 만들 수 있어야 한다. 일곱 번 따로 부르면 에이전트가 중간에
//! 흘리고, 사람은 그 일곱 줄의 출력을 보며 지친다.
//!
//! 형식은 규칙 넷뿐이다.
//!
//! ```text
//! # 에픽 제목 @2026-10-31         `#` 줄은 에픽
//! - [p1] 이슈 제목 #bug           `-` 줄은 바로 위 에픽의 이슈
//! - 이슈 제목                     [pN] 과 #태그 와 @기한 은 없어도 된다
//! - \[WIP] 제목 \#12              `[`·끝의 `#낱말`·`@숫자…` 가 제목이면 `\` 를 앞에 둔다
//!   after: 1, moai-ab12            바로 위 이슈를 막는 것 — 같은 에픽의 몇 번째 이슈나 이미 선 id
//! ```
//!
//! **`after:` 줄이 의존을 적는다**(moai-bpz4.87g). 바로 위 `-` 줄의 `blocked_by` 가 된다. 이 줄 전의 형식은
//! `#`·`-`·`*` 아닌 줄을 모두 거절했으므로, 새 줄은 **오늘 받던 계획의 뜻을 하나도 안 바꾼다** — 그래서 줄 끝의
//! 표식(`^1`)이 아니라 줄 하나로 두었다. 제목 끝의 낱말을 새로 읽으면 이미 쓰던 제목의 뜻이 바뀐다.
//!
//! **날짜는 줄 끝의 `@` 하나다**(moai-ghkp.u1w) — 태그와 섞여 끝쪽에 선다. 꼴은 셋이다(moai-xf0p.due):
//! `@2026-10-30` 은 기한, `@2026-10-25~2026-10-30` 은 시작~기한, `@2026-10-25~` 은 시작만. `@` 뒤가
//! 숫자(또는 `~` 와 숫자)일 때만 날짜로 읽는다: `@raven` 같은 끝 낱말은 제목이다. 꼴이 틀리거나 시작이 기한보다 뒤면
//! 줄 번호와 거절한다 — 시작 자리를 비운 `@~2026-10-30` 도 받지 않고 거절한다(제목에 말없이 남기지 않는다).
//! 범위의 `～`(U+FF5E)·`〜`(U+301C)도 `~` 로 읽고, 되뽑을 때는 ASCII `~` 를 쓴다(moai-fcj3.qho).
//! 전각 `＠`(U+FF20)도 같은 표식이다(moai-uwi9.kr5) — `＠2026-10-30` 은 기한이고, 제목의 글자면 `\＠…` 로 적는다.
//!
//! **이스케이프는 네 자리뿐이다** — 앞머리 `\[` 와 끝쪽에 이어진 `\#낱말`(moai-a5pz)·`\@숫자…`(moai-ghkp.u1w, `\＠숫자…` 도),
//! 그리고 템플릿 변수로 안 읽힐 글자 `\{{`(moai-xqxu). `{{` 바로 앞의 역슬래시는 쌍으로 센다 — `\\{{이름}}` 은 글자
//! 역슬래시 하나와 변수다(moai-nqk5). 오타(`[P1]`·`[x]`)는 조용히 제목이 되지 않고 전처럼 줄
//! 번호와 거절한다.
//!
//! **JSON 입력은 두지 않는다.** 에이전트가 Bash heredoc 안에서 중첩 JSON 을
//! 이스케이프하는 것이 마크다운을 쓰는 것보다 훨씬 잘 깨진다. 그리고 사람도
//! 이 마크다운은 손으로 쓴다.

use crate::i18n::{Lang, fill as say_fill, say};
use crate::model::{Issue, Kind, normalize_tag};

#[derive(Debug, PartialEq)]
pub struct Draft {
    pub kind: Kind,
    pub title: String,
    pub priority: Option<u8>,
    pub tags: Vec<String>,
    /// 몇 번째 에픽에 속하는가. 에픽 자신은 `None`.
    pub epic: Option<usize>,
    /// 줄 끝의 `@…~YYYY-MM-DD` 나 `@YYYY-MM-DD`(moai-ghkp.u1w). 꼴은 [`crate::model::parse_date`] 가 이미 쟀다.
    pub due: Option<String>,
    /// 줄 끝의 `@YYYY-MM-DD~…`(moai-xf0p.due) — 계획 시작일. 있으면 `due` 보다 늦지 않다(읽을 때 쟀다).
    pub start: Option<String>,
    /// 이 초안을 막는 것 — 바로 아래 `after:` 줄들(moai-bpz4.87g). 적힌 차례대로, 겹친 것은 하나로 든다.
    pub after: Vec<After>,
}

/// `after:` 의 한 낱말이 가리키는 것.
#[derive(Debug, Clone, PartialEq)]
pub enum After {
    /// 같은 계획의 초안 — `drafts` 의 첨자다. "에픽 안 몇 번째" 는 읽을 때 이미 풀었다.
    Draft(usize),
    /// 이미 선 줄의 id. 있는가·담아 둔 생각이 아닌가는 쓰는 자리(`cmd::add::create_drafts`)가 잰다 — 이 파일은
    /// 트래커를 모른다.
    Id(String),
}

/// 줄 끝 `@` 의 글 — 시작·기한 둘 다, 기한만, 시작만(`2026-10-25~`). 읽는 자([`split_parts`])와 쓰는 자
/// ([`body`]·`cmd::add::line_of`)가 이 한 꼴을 같이 든다. 둘 다 없으면 `None` 이다.
pub fn at_form(start: Option<&str>, due: Option<&str>) -> Option<String> {
    match (start, due) {
        (Some(s), Some(d)) => Some(format!("{s}~{d}")),
        (Some(s), None) => Some(format!("{s}~")),
        (None, Some(d)) => Some(d.to_string()),
        (None, None) => None,
    }
}

/// 끝 낱말이 날짜 자리인가 — 표식(`@`·`＠`) 뒤가 숫자다([`due_part`]). 읽는 자와 되뽑는 자가 이 하나로 가른다.
///
/// 전각 숫자로 시작하는 낱말도 날짜 자리로 본다 — 날짜로 풀지 못하면 제목에 남기지 않고 거절한다.
///
/// **`@~숫자…` 도 날짜 자리다**(moai-xf0p.due 리뷰) — 시작 자리를 비운 꼴은 받지 않지만, 날짜 자리로 안 보면 그
/// 낱말이 말없이 제목에 남아 기한만 적으려던 줄이 기한 없이 만들어진다(종료 0). 날짜 자리로 보면 [`split_parts`] 가
/// 빈 시작을 꼴 틀림으로 줄 번호와 거절하고, 그 글자를 제목으로 쓰려면 다른 날짜 낱말처럼 `\@~…` 로 적는다.
/// 전각 구분자 `～`·`〜` 도 같은 자로 가른다(moai-fcj3.qho).
fn is_due_word(w: &str) -> bool {
    due_part(w).is_some()
}

/// 날짜 자리인 끝 낱말의 **표식 뒤 글**(`2026-10-25~2026-10-30` 따위) — 날짜 자리가 아니면 `None`. 표식은 `@` 와 전각 `＠`
/// (U+FF20, moai-uwi9.kr5)다. **표식 목록은 여기 하나다**(리뷰 moai-uwi9.j8c) — 읽는 자([`split_parts`])가 제 목록으로 표식을
/// 다시 떼고 `unwrap` 하던 판은 [`is_due_word`] 에만 더한 표식 하나가 거절이 아니라 패닉이 되는 자리였다.
fn due_part(w: &str) -> Option<&str> {
    let date = w.strip_prefix(['@', '＠'])?;
    let first = date.strip_prefix(['~', '～', '〜']).unwrap_or(date);
    first.starts_with(|c: char| c.is_ascii_digit() || ('０'..='９').contains(&c)).then_some(date)
}

/// 떼어 낸 한 줄 — 제목·우선순위·태그·기한·시작.
type Parts = (String, Option<u8>, Vec<String>, Option<String>, Option<String>);

/// 줄 끝의 `#태그`·`@기한` 들과 앞머리의 `[pN]` 을 떼어 낸다.
///
/// 태그와 기한은 **끝에서부터** 뗀다 — 제목 가운데의 `#`·`@` 은 제목의 일부다
/// (`--json 이 #1 에서 깨진다`).
fn split_parts(raw: &str, n: usize, lang: Lang) -> Result<Parts, String> {
    // **거절할 때만 짓는다**(`store::with_write` 가 같은 자로 적어 둔 규칙, 리뷰) — 줄머리에서
    // 미리 지으면 8,000줄 계획이 제 줄을 8,000번 `Debug` 로 베껴 놓고 전부 버린다.
    let at = || n.to_string();
    let mut rest = raw.trim();
    let mut priority = None;

    if let Some(after) = rest.strip_prefix('[') {
        let (tag, tail) = after.split_once(']').ok_or_else(|| {
            say_fill(say(lang, "draft.unclosed_bracket"), &[("line", &at()), ("raw", &format!("{raw:?}"))])
        })?;
        let p = tag
            .trim()
            .strip_prefix('p')
            .and_then(|d| d.parse::<u8>().ok())
            .filter(|p| *p <= crate::model::MAX_PRIORITY)
            .ok_or_else(|| {
                say_fill(
                    say(lang, "draft.not_a_priority"),
                    &[("line", &at()), ("tag", tag), ("max", &crate::model::MAX_PRIORITY.to_string())],
                )
            })?;
        priority = Some(p);
        rest = tail.trim();
    }
    // `\[` 로 시작하면 우선순위가 아니라 제목의 `[` 다(moai-a5pz) — `[pN]` 을 뗀 **뒤에** 본다.
    // 떼는 것은 역슬래시 하나뿐이다.
    if rest.starts_with("\\[") {
        rest = &rest[1..];
    }

    let mut tags = Vec::new();
    let mut due: Option<String> = None;
    let mut start: Option<String> = None;
    let mut dated = false;
    while let Some((head, last)) = rest.rsplit_once(char::is_whitespace) {
        if let Some(date) = due_part(last) {
            // `@시작~기한`·`@시작~`·`@기한` — `~` 앞이 시작이고 뒤가 기한이다. 비어 있는 쪽은 그쪽이 없다는 뜻이다.
            let (first, second) = match date.split_once(['~', '～', '〜']) {
                Some((a, "")) => (Some(a), None),
                Some((a, b)) => (Some(a), Some(b)),
                None => (None, Some(date)),
            };
            if [first, second].into_iter().flatten().any(|d| crate::model::parse_date(d).is_none()) {
                return Err(say_fill(say(lang, "draft.not_a_due"), &[("line", &at()), ("due", last)]));
            }
            if dated {
                return Err(say_fill(say(lang, "draft.two_dues"), &[("line", &at()), ("raw", &format!("{raw:?}"))]));
            }
            // 날짜는 고정폭이라 글로 견준다(`Issue::validate_fields` 의 `DateOrder` 와 같은 자).
            if first.zip(second).is_some_and(|(a, b)| a > b) {
                return Err(say_fill(say(lang, "draft.start_after_due"), &[("line", &at()), ("due", last)]));
            }
            dated = true;
            (start, due) = (first.map(str::to_string), second.map(str::to_string));
            rest = head.trim_end();
            continue;
        }
        match last.strip_prefix('#') {
            Some(t) if !t.is_empty() => {
                tags.push(normalize_tag(t));
                rest = head.trim_end();
            }
            _ => break,
        }
    }
    tags.reverse();

    if rest.is_empty() {
        return Err(say_fill(say(lang, "draft.no_title"), &[("line", &at()), ("raw", &format!("{raw:?}"))]));
    }
    // 제목 끝쪽에 이어진 `\#낱말` 은 태그가 아니라 제목의 `#낱말` 이다(moai-a5pz). 가운데
    // 것은 원래 태그로 안 읽히므로 이스케이프도 안 하고 풀지도 않는다 — render 와 같은 자리.
    // `\@숫자…` 도 같다 — 기한으로 안 읽힐 제목의 끝 낱말이다(moai-ghkp.u1w).
    let title = map_trailing_words(rest, |w| match w.strip_prefix('\\') {
        Some(t) if t.strip_prefix('#').is_some_and(|x| !x.is_empty()) || is_due_word(t) => Some(t.to_string()),
        _ => None,
    });
    Ok((title, priority, tags, due, start))
}

/// 끝쪽에 이어진 낱말을 `f` 가 `None` 을 낼 때까지 바꾼다 — 이스케이프의 두 짝이 같이 쓴다.
///
/// 낱말은 **태그 고리와 같은 `char::is_whitespace` 로 가른다.** `' '` 로만 가르면
/// `메모\u{3000}#12` 의 끝 `#12` 를 render 는 낱말로 안 보고 parse 는 태그로 먹는다.
/// 가름자는 그대로 둔다 — 빈 낱말(겹친 공백)은 `f` 가 거절해 멈춘다.
fn map_trailing_words(s: &str, f: impl Fn(&str) -> Option<String>) -> String {
    let pieces: Vec<&str> = s.split_inclusive(char::is_whitespace).collect();
    let mut keep = pieces.len();
    let mut tail = Vec::new();
    for p in pieces.iter().rev() {
        let word = p.strip_suffix(char::is_whitespace).unwrap_or(p);
        match f(word) {
            Some(w) => tail.push(format!("{w}{}", &p[word.len()..])),
            None => break,
        }
        keep -= 1;
    }
    pieces[..keep].concat() + &tail.into_iter().rev().collect::<String>()
}

/// 변수 이름의 모양 — 영문·숫자·`_`·`-`. **이 모양이 아닌 `{{…}}` 는 변수가 아니라 글자다** —
/// `{{ 빈칸 }}` 같은 글이 멀쩡한 계획을 거절시키지 않게. `--var` 의 이름도 이것으로 가른다
/// (`cmd::add::read_plan`) — 두 곳이 따로 알면 `{{버전}}` 이 든 계획에 `--var 버전=…` 을 준 사람이
/// "계획에 없는 변수" 라는 틀린 말을 듣는다.
pub fn is_var_name(n: &str) -> bool {
    !n.is_empty() && n.chars().all(is_name_char)
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// 글 하나의 `{{이름}}` 을 `vars` 의 값으로 바꾸고 `\{{` 를 글자 `{{` 로 푼다 — `{{` 바로 앞의 역슬래시는
/// 쌍으로 세어 둘마다 글자 하나를 내고, 홀수로 남은 하나만 `{{` 를 글자로 만든다(moai-nqk5). 만난 변수 이름을
/// 처음 나온 차례로 한 번씩 같이 돌려준다 — 값이 없는 이름은 `{{이름}}` 그대로 둔다.
///
/// - 치환은 한 번뿐이다 — 값 안의 `{{…}}` 는 다시 펴지 않는다
/// - 이름 글자만 훑고 바로 뒤의 `}}` 를 본다. `}}` 를 글 끝까지 찾으면 닫히지 않은 `{{` 마다 나머지를
///   다시 훑어 큰 계획에서 제곱으로 느려진다 — 이름에는 `}` 가 없으니 뜻은 같다
/// - 변수가 아닌 `{{` 는 `{` 하나만 글자로 넘기고 다음 `{` 부터 다시 본다 — `{{` 를 통째로 넘기면
///   `{{{a}}}` 의 `{{a}}` 가 변수로 안 읽힌다(리뷰 moai-3faw.6fy)
fn expand<'a>(s: &'a str, vars: &[(&str, &str)]) -> (String, Vec<&'a str>) {
    let mut out = String::with_capacity(s.len());
    let mut names: Vec<&str> = Vec::new();
    let mut rest = s;
    while let Some(open) = rest.find("{{") {
        // `{{` 바로 앞의 역슬래시는 **쌍으로 센다**(moai-nqk5, 사람이 정했다) — 둘이 글자 하나, 홀수면
        // 남은 하나가 `{{` 를 글자로 만든다. 그래야 `C:\\{{dir}}` 로 역슬래시 뒤에 변수를 둔다.
        let head = &rest[..open];
        let slashes = head.len() - head.trim_end_matches('\\').len();
        out.push_str(&head[..open - slashes]);
        out.push_str(&"\\".repeat(slashes / 2));
        if slashes % 2 == 1 {
            out.push_str("{{");
            rest = &rest[open + 2..];
            continue;
        }
        let after = &rest[open + 2..];
        let end = after.find(|c: char| !is_name_char(c)).unwrap_or(after.len());
        if end == 0 || !after[end..].starts_with("}}") {
            out.push('{');
            rest = &rest[open + 1..];
            continue;
        }
        let name = &after[..end];
        match vars.iter().find(|(k, _)| *k == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[open..open + end + 4]),
        }
        if !names.contains(&name) {
            names.push(name);
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    (out, names)
}

/// 템플릿 계획을 읽는다(moai-3faw) — **형식을 먼저 읽고**, 읽힌 제목 안의 `{{이름}}` 을 `vars` 의
/// 값으로 채운다. 변수도 `\{{` 도 없는 계획은 [`parse`] 가 읽는 그대로다.
///
/// - **변수는 선언 없이 전부 필수다**(사람이 정했다). 못 채운 이름과 계획에 없는 `--var` 는
///   **전부** 대며 거절한다 — 반만 채운 계획이 조용히 만들어지거나 오타가 넘어가지 않게. 형식은 값
///   없이도 읽히므로 변수 거절과 줄 거절을 [`parse`] 처럼 한 번에 다 말한다
/// - **값은 늘 제목 글자다**(사람이 정했다, 리뷰 moai-cypw.nn4). 값은 형식을 안 지나므로 `[pN]`·
///   `#태그`·`- `·`# ` 로 읽힐 길이 없고, 값의 글자는 역슬래시까지 그대로 제목에 선다. 채운 글을
///   형식으로 읽으며 값이 설 자리를 앞뒤 글로 짐작해 이스케이프하던 때는 줄머리·`[p{{n}}]`·`#{{t}}`·
///   같은 줄 뒤 변수의 값에 따라 값이 우선순위·태그·에픽을 세우거나 제목에 역슬래시가 새고 먹혔다
/// - 그래서 변수는 **제목 자리에만** 선다. 줄머리·우선순위 자리의 변수는 형식이 그 줄을 거절하고,
///   태그 자리(`#{{t}}`)의 변수는 그 태그를 대며 거절한다 — 제목의 글자 `#` 뒤에 두려면 `\#{{t}}`
/// - **`\{{` 는 글자 `{{` 다**(moai-xqxu) — 역슬래시를 떼고 변수로 세지 않는다. [`render`] 가 제목과
///   태그의 `{{` 를 그렇게 써서, 되뽑은 계획이 채우지 않은 변수로 거절되지 않는다
///
/// **시험만 부른다** — 도는 길은 [`fill_as`] 를 지난다([`parse`] 와 같은 자). 말을 [`Lang::Ko`] 로
/// 박아 두는 것은 거절문의 낱말을 재는 시험이 돌리는 사람의 설정에 안 달리게 하려는 것이다.
#[cfg(test)]
pub fn fill(src: &str, vars: &[(&str, &str)]) -> Result<Vec<Draft>, String> {
    fill_as(src, vars, Shape::Plan, Lang::Ko)
}

/// [`fill`] 을 [`Shape`] 대로 읽는다.
pub fn fill_as(src: &str, vars: &[(&str, &str)], shape: Shape, lang: Lang) -> Result<Vec<Draft>, String> {
    let (_, names) = expand(src, vars);
    let quote = |v: &[&str]| v.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join("·");
    let missing: Vec<&str> = names.iter().copied().filter(|n| !vars.iter().any(|(k, _)| k == n)).collect();
    let mut unknown: Vec<&str> = Vec::new();
    for &(k, _) in vars {
        if !names.contains(&k) && !unknown.contains(&k) {
            unknown.push(k);
        }
    }
    let mut errors = Vec::new();
    if !missing.is_empty() {
        errors.push(say_fill(say(lang, "draft.var_missing"), &[("names", &quote(&missing))]));
    }
    if !unknown.is_empty() {
        errors.push(say_fill(say(lang, "draft.var_unknown"), &[("names", &quote(&unknown))]));
    }
    // 형식은 값 없이도 읽힌다 — 변수 거절이 있어도 줄 거절까지 한 번에 말한다.
    let mut drafts = parse_as(src, shape, lang).unwrap_or_else(|e| {
        errors.push(e);
        Vec::new()
    });
    for d in &mut drafts {
        // 값의 겉 빈칸은 형식이 제목을 깎듯 깎는다 — 값 하나로 된 제목이 빈칸으로 시작하지 않게.
        let title = expand(&d.title, vars).0.trim().to_string();
        d.title = title;
        for t in &mut d.tags {
            let (tag, found) = expand(t, vars);
            if !found.is_empty() {
                errors.push(say_fill(say(lang, "draft.tag_has_var"), &[("tag", t.as_str())]));
            }
            *t = tag;
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n      "));
    }
    Ok(drafts)
}

/// [`parse_as`] 를 [`Shape::Plan`] 으로. 시험만 부른다 — 쓰는 길은 [`fill_as`] 를 지난다.
#[cfg(test)]
pub fn parse(src: &str) -> Result<Vec<Draft>, String> {
    parse_as(src, Shape::Plan, Lang::Ko)
}

/// 계획이 무엇을 세우는가. 형식은 하나고, 다른 것은 `#` 줄이 설 자리가 있느냐뿐이다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// 에픽과 그 이슈 — `add --from`, `backlog promote`
    Plan,
    /// 이미 선 에픽에 넣을 이슈만 — `backlog promote -e` (moai-f3ml). 에픽은 이미 있으니
    /// `#` 줄은 받지 않고, `-` 줄의 `epic` 은 비어 나온다 — 어느 에픽인지는 부르는 쪽이 안다
    Members,
}

/// 못 읽은 줄은 **전부** 모아 한 번에 말한다. 하나씩 고치게 하면 여섯 줄짜리
/// heredoc 을 여섯 번 다시 보낸다.
pub fn parse_as(src: &str, shape: Shape, lang: Lang) -> Result<Vec<Draft>, String> {
    let mut out: Vec<Draft> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut epic: Option<usize> = None;
    // 바로 위 줄이 무엇이었나 — `after:` 가 붙을 자리다. 못 읽은 이슈 줄 밑의 `after:` 는 말하지 않는다: 그 줄의
    // 거절이 이미 섰고, 같은 자리를 두 번 대면 고칠 것이 둘인 줄 안다.
    let mut last = Last::Nothing;
    // `after: 3` 처럼 번호로 적은 것 — 계획을 다 읽어야 몇 번째가 누구인지 안다(앞을 가리켜도 된다).
    let mut numbered: Vec<Numbered> = Vec::new();

    for (i, line) in src.lines().enumerate() {
        let n = i + 1;
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        // **거절할 때만 짓는다**(리뷰) — `shown` 은 제 줄을 `Debug` 로 통째로 베끼는 자리라,
        // 줄머리에서 지으면 멀쩡한 8,000줄 계획이 그 헛일을 8,000번 하고 전부 버린다.
        // `store::with_write` 가 같은 까닭으로 가리키는 말을 닫힘에 담아 둔 것과 한 자다.
        let at = || n.to_string();
        let shown = || format!("{l:?}");
        if let Some(rest) = l.strip_prefix(AFTER) {
            match last {
                Last::Issue(me) => {
                    after_line(rest, n, me, out[me].epic, &mut out[me].after, &mut numbered, &mut errors, lang)
                }
                Last::Failed => {}
                Last::Nothing => {
                    errors.push(say_fill(say(lang, "draft.after_alone"), &[("line", &at()), ("raw", &shown())]))
                }
            }
            continue;
        }
        let (kind, body) = match l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            Some(b) => (Kind::Issue, b),
            None => match l.strip_prefix("# ") {
                Some(b) => (Kind::Epic, b),
                None => {
                    errors.push(say_fill(say(lang, "draft.not_a_line"), &[("line", &at()), ("raw", &shown())]));
                    last = Last::Failed;
                    continue;
                }
            },
        };
        if kind == Kind::Epic && shape == Shape::Members {
            errors.push(say_fill(say(lang, "draft.no_epic_line"), &[("line", &at()), ("raw", &shown())]));
            last = Last::Failed;
            continue;
        }
        if kind == Kind::Issue && epic.is_none() && shape == Shape::Plan {
            errors.push(say_fill(say(lang, "draft.no_epic_above"), &[("line", &at()), ("raw", &shown())]));
            last = Last::Failed;
            continue;
        }
        match split_parts(body, n, lang) {
            Err(e) => {
                errors.push(e);
                last = Last::Failed;
            }
            Ok((title, priority, tags, due, start)) => {
                if kind == Kind::Epic {
                    epic = Some(out.len());
                }
                last = match kind {
                    Kind::Issue => Last::Issue(out.len()),
                    _ => Last::Nothing,
                };
                out.push(Draft {
                    kind,
                    title,
                    priority,
                    tags,
                    epic: (kind == Kind::Issue).then_some(epic).flatten(),
                    due,
                    start,
                    after: Vec::new(),
                });
            }
        }
    }
    resolve_numbers(&mut out, &numbered, &mut errors, lang);

    if !errors.is_empty() {
        return Err(errors.join("\n      "));
    }
    if out.is_empty() {
        // **갈래마다 제 `say` 를 적는다** — 키를 `match` 의 팔로 넘기면 소스를 훑는 시험의 눈에서 사라진다.
        return Err(match shape {
            Shape::Plan => say(lang, "draft.nothing_plan"),
            Shape::Members => say(lang, "draft.nothing_members"),
        }
        .to_string());
    }
    Ok(out)
}

/// 의존 줄의 머리. 읽는 자([`parse_as`])와 쓰는 자([`render`])가 이 하나를 든다.
const AFTER: &str = "after:";

/// [`parse_as`] 가 바로 위 줄을 기억하는 꼴.
#[derive(Clone, Copy)]
enum Last {
    /// 아직 아무 줄도 없거나, 에픽 줄이다 — `after:` 가 붙을 이슈가 없다.
    Nothing,
    /// 그 첨자의 이슈 줄.
    Issue(usize),
    /// 못 읽은 줄 — 그 거절이 이미 섰다.
    Failed,
}

/// 번호로 적은 막음 하나 — 계획을 다 읽은 뒤 [`resolve_numbers`] 가 첨자로 푼다.
struct Numbered {
    /// 막히는 초안의 첨자.
    me: usize,
    /// 그 초안이 든 에픽(`Shape::Members` 면 `None` — 계획 전체가 한 묶음이다).
    epic: Option<usize>,
    /// 적힌 번호(1부터).
    nth: usize,
    /// 막히는 초안의 `after` 에서 이 번호가 잡아 둔 자리 — 적힌 차례를 지키려고 읽을 때 자리부터 잡는다.
    slot: usize,
    /// `after:` 가 선 줄 번호 — 거절이 가리킬 자리.
    line: usize,
}

/// `after:` 한 줄을 읽는다. 쉼표로 가른 낱말마다 번호(같은 에픽 안 몇 번째 이슈)나 id 다.
fn after_line(
    rest: &str,
    line: usize,
    me: usize,
    epic: Option<usize>,
    after: &mut Vec<After>,
    numbered: &mut Vec<Numbered>,
    errors: &mut Vec<String>,
    lang: Lang,
) {
    let at = line.to_string();
    let words: Vec<&str> = rest.split(',').map(str::trim).collect();
    if words.iter().all(|w| w.is_empty()) {
        errors.push(say_fill(say(lang, "draft.after_empty"), &[("line", &at)]));
        return;
    }
    for w in words {
        if !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()) {
            match w.parse::<usize>() {
                Ok(nth) if nth > 0 => {
                    numbered.push(Numbered { me, epic, nth, line, slot: after.len() });
                    after.push(After::Draft(UNSET));
                }
                _ => errors.push(say_fill(say(lang, "draft.after_no_such"), &[("line", &at), ("n", w)])),
            }
        } else if crate::id::is_valid(w) {
            after.push(After::Id(w.to_string()));
        } else {
            errors.push(say_fill(say(lang, "draft.after_bad"), &[("line", &at), ("word", &format!("{w:?}"))]));
        }
    }
}

/// 번호가 잡아 둔 자리 — [`resolve_numbers`] 가 채우거나 걷는다. 밖으로 안 나간다.
const UNSET: usize = usize::MAX;

/// 번호로 적은 막음을 첨자로 푼다 — 같은 에픽 안 몇 번째 이슈다. 없는 번호·제 자신·도는 막음은 줄 번호와 거절한다.
///
/// **도는 막음은 계획 안에서만 생긴다** — 이미 선 줄은 새 줄을 가리킬 수 없으니 id 로 적은 것은 고리를 못 닫는다.
///
/// **번호가 없으면 고리를 안 찾는다** — 계획 안의 막음(`After::Draft`)은 번호에서만 나오므로 고리도 없다. `after:` 를 안
/// 쓴 계획이 이 셈을 지나며 줄 수의 제곱을 걷지 않게 한다(리뷰: 8,000줄 계획의 읽기가 1.3초였다). 겹친 id 를 하나로
/// 드는 것은 번호가 없어도 한다.
fn resolve_numbers(out: &mut [Draft], numbered: &[Numbered], errors: &mut Vec<String>, lang: Lang) {
    // 에픽마다 이슈 줄의 첨자 — 번호 하나를 풀 때마다 계획을 처음부터 다시 세지 않는다.
    let mut issues_of: std::collections::BTreeMap<Option<usize>, Vec<usize>> = std::collections::BTreeMap::new();
    for (i, d) in out.iter().enumerate().filter(|(_, d)| d.kind == Kind::Issue) {
        issues_of.entry(d.epic).or_default().push(i);
    }
    let mut lines: std::collections::BTreeMap<(usize, usize), usize> = std::collections::BTreeMap::new();
    for n in numbered {
        let at = n.line.to_string();
        let target = issues_of.get(&n.epic).and_then(|v| v.get(n.nth - 1)).copied();
        match target {
            None => {
                errors.push(say_fill(say(lang, "draft.after_no_such"), &[("line", &at), ("n", &n.nth.to_string())]))
            }
            Some(t) if t == n.me => errors.push(say_fill(say(lang, "draft.after_self"), &[("line", &at)])),
            Some(t) => {
                out[n.me].after[n.slot] = After::Draft(t);
                lines.entry((n.me, t)).or_insert(n.line);
            }
        }
    }
    // 못 푼 자리는 걷고(그 거절은 이미 섰다), 겹친 것은 처음 적힌 자리 하나로 든다.
    for d in out.iter_mut() {
        let mut kept: Vec<After> = Vec::with_capacity(d.after.len());
        for a in d.after.drain(..) {
            if a != After::Draft(UNSET) && !kept.contains(&a) {
                kept.push(a);
            }
        }
        d.after = kept;
    }
    if numbered.is_empty() {
        return;
    }
    // 고리 찾기 — 막음이 없는 초안부터 떼어 내고(칸 위상 정렬), 끝까지 못 뗀 초안이 고리에 든다. 고리마다 그
    // 고리를 닫는 `after:` 줄 하나를 댄다: 고리 하나에 줄을 여럿 대면 고칠 곳이 여럿인 줄 안다.
    // 거꾸로 선 지도(막는 초안 → 그것을 기다리는 초안)를 한 번 짓는다 — 떼어 낼 때마다 계획 전체를 훑으면 제곱이다.
    let mut waits: Vec<usize> = vec![0; out.len()];
    let mut waiting_on: Vec<Vec<usize>> = vec![Vec::new(); out.len()];
    for (j, d) in out.iter().enumerate() {
        for a in &d.after {
            if let After::Draft(t) = a {
                waits[j] += 1;
                waiting_on[*t].push(j);
            }
        }
    }
    let mut free: Vec<usize> = (0..out.len()).filter(|&i| waits[i] == 0).collect();
    let mut done = vec![false; out.len()];
    while let Some(i) = free.pop() {
        done[i] = true;
        for &j in &waiting_on[i] {
            waits[j] -= 1;
            if waits[j] == 0 {
                free.push(j);
            }
        }
    }
    // 못 뗀 초안에서 못 뗀 막음을 따라 걸으면 반드시 고리에 닿는다 — 고리 **아래에서** 기다리는 줄을 대면 고칠
    // 자리가 아니다. 처음 되밟은 자리에서 닫히는 막음의 줄을 댄다. **고리마다 한 줄이다**(리뷰): 다른 잘못처럼 한 번에
    // 다 대야 두 번 내지 않는다. 이미 걸은 자리에 닿은 걸음은 이미 댄 고리 아래에서 기다리는 줄이라 안 댄다.
    // 0 은 안 걸음, 1 은 지금 걸음 위, 2 는 다 걸음이다 — 되밟기를 걸음 목록에서 찾으면 긴 고리가 다시 제곱이다.
    let mut step = vec![0u8; out.len()];
    for start in 0..out.len() {
        if done[start] || step[start] != 0 {
            continue;
        }
        let mut walked = vec![start];
        step[start] = 1;
        let mut u = start;
        while let Some(t) = out[u].after.iter().find_map(|a| match a {
            After::Draft(t) if !done[*t] => Some(*t),
            _ => None,
        }) {
            if step[t] == 1 {
                if let Some(line) = lines.get(&(u, t)) {
                    errors.push(say_fill(say(lang, "draft.after_cycle"), &[("line", &line.to_string())]));
                }
            }
            if step[t] != 0 {
                break;
            }
            step[t] = 1;
            walked.push(t);
            u = t;
        }
        for w in walked {
            step[w] = 2;
        }
    }
}

/// [`parse`] 의 반대. 에픽 하나와 그 멤버를 `add --from` 이 받는 마크다운으로
/// 되뽑는다 (`moai show <에픽> --as-plan`).
///
/// **이 파일에 둔다.** 형식을 아는 자리가 둘이 되면 되뽑은 것을 도로 넣을 때
/// 한쪽만 바뀐 형식에서 깨진다 — 짝을 같은 파일에 두고 되돌려 읽는 시험으로 묶는다.
///
/// - 형식이 받는 것만 낸다: 제목·`[pN]`·`#태그`·`@기한`, 그리고 멤버의 막음(`blocked_by`)을 `after:` 줄로
///   (moai-bpz4.87g). 에픽의 막음·담당·본문·부모는 형식에 자리가 없어 빠진다 — 자식 이슈는 형제로 평평하게 선다. 없는
///   문법을 지어내면 `add --from` 이 그 줄을 거부해 되뽑은 것이 도로 안 들어간다
/// - 우선순위는 **적힌 것만** 낸다. 기본값을 채워 쓰면 템플릿이 설정의 기본값을
///   박제한다
/// - 멤버는 받은 차례 그대로 적는다 — 차례를 정하는 것은 부르는 쪽이다
/// - 제목은 [`crate::text::one_line`] 을 지난다. 형식은 한 줄에 하나라 손으로 고친
///   파일의 줄바꿈이 든 제목은 다음 줄을 딴 이슈로 만들고, 제어문자는 이 글을
///   그대로 찍는 터미널을 다시 칠한다
///
/// **시험만 부른다** — 도는 길(`moai show --as-plan`)은 [`render_in`] 으로 어느 막는 줄이 아직 서 있는지를 함께 건넨다.
#[cfg(test)]
pub fn render(epic: &Issue, members: &[&Issue]) -> String {
    render_in(epic, members, &|_| true)
}

/// [`render`] — `stands` 는 형제 밖의 막는 줄이 `add --from` 이 받는 줄(있고, 담아 둔 생각이 아니다)인가다. 아닌 것을
/// `after:` 로 내면 되뽑은 틀이 통째로 거절된다(`cmd::add::create_drafts`) — 끊긴 참조(`moai rm` 이 남긴 것)는 안 막으니
/// 빼고, 그 멤버는 [`lossy_in`] 이 댄다.
pub fn render_in(epic: &Issue, members: &[&Issue], stands: &dyn Fn(&str) -> bool) -> String {
    let mut out = format!("# {}\n", body(epic));
    for m in members {
        out.push_str(&format!("- {}\n", body(m)));
        let after = after_words(m, members, stands);
        if !after.is_empty() {
            out.push_str(&format!("  {AFTER} {}\n", after.join(", ")));
        }
    }
    out
}

/// 멤버의 `blocked_by` 를 `after:` 의 낱말로 — 형제면 그 번호(1부터), 아니면 id(moai-bpz4.87g). [`parse_as`] 가 도로
/// 못 읽는 것(id 꼴이 아닌 값, 제 자신)과 `add --from` 이 거절할 것(`stands` 가 아닌 줄)은 빼고, 그 멤버는 [`lossy_in`] 이 댄다.
fn after_words(m: &Issue, members: &[&Issue], stands: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for b in &m.blocked_by {
        let word = match members.iter().position(|x| &x.id == b) {
            Some(_) if b == &m.id => None,
            Some(j) => Some((j + 1).to_string()),
            None => (crate::id::is_valid(b) && b != &m.id && stands(b)).then(|| b.clone()),
        };
        if let Some(w) = word.filter(|w| !out.contains(w)) {
            out.push(w);
        }
    }
    out
}

/// 글머리(`#`·`-`)를 뗀 한 줄 — [`split_parts`] 가 읽는 바로 그 자리.
///
/// **제목은 parse 가 달리 읽을 자리만 이스케이프한다**(moai-a5pz) — 앞머리 `[` 는 `\[`,
/// 끝쪽에 이어진 `#낱말` 은 `\#낱말`. 가운데 `#` 은 원래 태그로 안 읽혀 그대로 둔다. 제목과
/// 태그의 `{{` 는 자리와 상관없이 `\{{` 다(moai-xqxu) — [`fill`] 이 변수로 읽지 않게.
fn body(i: &Issue) -> String {
    let mut s = String::new();
    if let Some(p) = i.priority {
        s.push_str(&format!("[p{p}] "));
    }
    // 제목의 `{{` 는 [`escape_braces`] 로 쓴다(moai-xqxu·moai-nqk5) — `add --from` 은 [`fill`] 로 읽으므로,
    // 안 쓰면 제목의 `{{version}}` 같은 글자가 채우지 않은 변수로 거절되고, `{{` 앞 역슬래시가 쌍으로
    // 먹혀 `C:\{{dir}}` 가 제자리로 안 돌아온다.
    let title = escape_braces(&crate::text::one_line(&i.title));
    let title = map_trailing_words(&title, |w| {
        (w.strip_prefix('#').is_some_and(|t| !t.is_empty()) || is_due_word(w)).then(|| format!("\\{w}"))
    });
    if title.starts_with('[') {
        s.push('\\');
    }
    s.push_str(&title);
    // 태그의 `{{` 도 제목과 같이 쓴다(리뷰 moai-xqxu.fc3) — 안 쓰면 `#{{a}}` 가 채우지 않은 변수로
    // 거절돼 되뽑은 계획이 도로 안 들어간다.
    for t in &i.tags {
        s.push_str(&format!(" #{}", escape_braces(t)));
    }
    // 날짜는 형식이 받는 자리라 낸다(moai-ghkp.u1w, 시작은 moai-xf0p.due) — 꼴이 틀린 값은 도로 안 들어가므로
    // 안 낸다([`lossy`] 가 댄다). 시작이 기한보다 뒤인 줄(손으로 푼 충돌)을 그대로 내면 도로 읽을 때 계획째 물린다 —
    // 그 줄은 `lossy` 가 댄다.
    if let Some(at) = at_form(i.planned_start(), i.deadline()) {
        s.push_str(&format!(" @{at}"));
    }
    s
}

/// 글자 `{{` 를 [`expand`] 가 도로 글자로 읽는 모양으로 쓴다 — `{{` 바로 앞의 역슬래시 줄은 두 배로,
/// `{{` 는 `\{{` 로(moai-nqk5). `expand` 가 역슬래시를 쌍으로 세므로 둘이 짝이다. 왼쪽부터 겹치지
/// 않게 바꾸어 `{{{` 도 제자리로 돌아온다. `{{` 앞이 아닌 역슬래시는 그대로다.
fn escape_braces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find("{{") {
        let head = &rest[..open];
        let slashes = head.len() - head.trim_end_matches('\\').len();
        out.push_str(head);
        out.push_str(&"\\".repeat(slashes));
        out.push_str("\\{{");
        rest = &rest[open + 2..];
    }
    out.push_str(rest);
    out
}

/// [`render`] 가 쓴 줄을 [`parse`] 가 **다르게 읽는** 줄의 id.
///
/// 앞머리 `[` 와 끝의 `#낱말` 은 이제 이스케이프로 도로 들어간다(moai-a5pz). 남는 것은
/// 이스케이프로도 못 담는 제목 — 원래 역슬래시로 시작하거나 끝의 `#낱말` 앞에 역슬래시를
/// 든 제목 같은 것이다. 견주는 제목은 `one_line` 을 지난 것이라 줄바꿈은 안 짚는다. **조용히 틀리지 않고 이름을 댄다**(moai-nb8d.j61). 되뽑은
/// 글은 사람이 다듬는 틀이라 거절하지는 않는다 — 안전망으로 남긴다(사람이 정했다).
///
/// 판정은 짝이 직접 한다 — 쓴 줄을 도로 읽어 견준다. 규칙을 따로 적으면 parse 가
/// 바뀌는 날 이쪽만 옛 규칙으로 남는다.
///
/// **기한도 견준다**(리뷰, moai-ghkp.u1w) — 꼴이 틀린 기한은 되뽑기가 안 내므로(`body`) 도로 넣으면 사라진다.
/// 그리고 **에픽보다 늦은 멤버**도 댄다: 에픽을 당긴 쓰기는 멤버를 안 막으므로(moai-ghkp.cb3) 도구가 받는 상태인데,
/// 그 틀을 그대로 `add --from` 에 넣으면 같은 쓰기 안의 위계가 계획째 물린다. 위계를 재는 자는 쓰기의 것이라
/// 여기서는 되뽑은 두 날만 견준다 — 틀에 남는 조상은 그 에픽 하나다.
///
/// **시험만 부른다** — 도는 길은 [`render_in`] 과 같은 `stands` 를 [`lossy_in`] 에 건넨다.
#[cfg(test)]
pub fn lossy<'a>(epic: &'a Issue, members: &[&'a Issue]) -> Vec<&'a str> {
    lossy_in(epic, members, &|_| true)
}

/// [`lossy`] — `stands` 는 [`render_in`] 의 그것이다. 둘이 다른 것을 받으면 되뽑기가 뺀 막음을 여기서 못 센다.
pub fn lossy_in<'a>(epic: &'a Issue, members: &[&'a Issue], stands: &dyn Fn(&str) -> bool) -> Vec<&'a str> {
    std::iter::once(epic)
        .chain(members.iter().copied())
        .filter(|i| {
            // `add --from` 이 도로 읽는 길 **그 자체**로 읽는다 — [`fill`] 에 빈 변수로(moai-xqxu). 제목·
            // 우선순위·태그는 줄머리와 상관없이 같게 읽히므로 줄마다 에픽 줄로 넣는다 — 이슈 줄은 위에
            // 에픽이 있어야 읽힌다. 길을 따로 짜 맞추면 읽는 길이 바뀌는 날 이쪽만 옛 길로 남는다.
            // **말은 아무거나 된다** — 읽힌 값만 견주고 거절문은 `ok()` 가 버린다.
            let read = fill_as(&format!("# {}\n", body(i)), &[], Shape::Plan, Lang::default())
                .ok()
                .and_then(|d| d.into_iter().next());
            // 잴 날은 쓰기의 위계가 재는 그 날이다([`crate::model::Issue::plan_days`]) — 따로 적으면 쓰기의 규칙이 바뀌는 날
            // 이 틀만 옛 규칙으로 남아, 도로 못 넣는 계획을 "넣을 수 있다" 고 낸다.
            let over = !std::ptr::eq(*i, epic) && epic.deadline().is_some_and(|above| i.plan_days().any(|d| d > above));
            // 막음은 멤버만 낸다([`render_in`]) — 낸 낱말이 막음보다 적으면(id 꼴이 아닌 값, 제 자신, 서 있지 않은 줄) 도로
            // 넣을 때 빠진다. 겹친 막음은 하나로 읽히니 센다. 에픽 줄(`#`)은 `after:` 를 못 받으니 막음이 있으면 통째로 빠진다.
            let wanted: std::collections::BTreeSet<&String> = i.blocked_by.iter().collect();
            let dropped = match std::ptr::eq(*i, epic) {
                true => !wanted.is_empty(),
                false => after_words(i, members, stands).len() != wanted.len(),
            };
            over || dropped
                || read.map(|d| (d.title, d.priority, d.tags, d.due, d.start))
                    != Some((
                        crate::text::one_line(&i.title),
                        i.priority,
                        i.tags.clone(),
                        i.due_on.clone(),
                        i.starts_on.clone(),
                    ))
        })
        .map(|i| i.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(src: &str) -> Vec<Draft> {
        parse(src).unwrap()
    }

    fn issue(title: &str, kind: Kind, priority: Option<u8>, tags: &[&str]) -> Issue {
        let mut i =
            Issue::new("x-1".into(), title.into(), kind, crate::model::Status::new("todo"), "2026-09-14T00:00:00Z");
        i.priority = priority;
        i.tags = tags.iter().map(|t| t.to_string()).collect();
        i
    }

    /// **`after:` 줄이 바로 위 이슈의 막음이 된다**(moai-bpz4.87g) — 번호는 같은 에픽 안 몇 번째 이슈(1부터)이고,
    /// id 는 그대로 든다. 뒤에 선 이슈를 가리켜도 되고, 겹친 것은 하나로 든다. 에픽마다 번호를 새로 센다.
    #[test]
    fn after_lines_name_the_issues_an_issue_waits_on() {
        let got = one(
            "# 하나\n- 바탕\n- 위층\n  after: 1, moai-ab12\n  after: 1\n- 먼저 선 줄을 기다린다\n  after: 4\n- 뒤\n\
             # 둘\n- 둘의 첫째\n- 둘의 둘째\n  after: 1\n",
        );
        assert_eq!(got[1].after, vec![]);
        assert_eq!(got[2].after, vec![After::Draft(1), After::Id("moai-ab12".into())]);
        assert_eq!(got[3].after, vec![After::Draft(4)]);
        assert_eq!(got[7].after, vec![After::Draft(6)], "에픽마다 번호를 새로 센다");
        // `*` 글머리 밑에도 선다 — `-` 와 같은 이슈 줄이다.
        assert_eq!(one("# e\n* a\n* b\n  after: 1\n")[2].after, vec![After::Draft(1)]);
        // 펼치기의 `Shape::Members` 는 계획 전체가 한 묶음이다.
        let members = parse_as("- a\n- b\n  after: 1\n", Shape::Members, Lang::Ko).unwrap();
        assert_eq!(members[1].after, vec![After::Draft(0)]);
    }

    /// **오늘 받던 계획의 뜻은 안 바뀐다** — `after:` 줄이 없는 계획은 막음 없이 읽힌다. 그리고 `after:` 를 제목
    /// 안에 쓴 줄은 제목이다: 줄머리에서만 읽는다.
    #[test]
    fn plans_without_after_lines_read_as_before() {
        for d in one("# 릴리스 #release\n- [p0] after: 로 시작하는 제목 #bug\n- 둘\n") {
            assert!(d.after.is_empty(), "{d:?}");
        }
        assert_eq!(one("# e\n- after: 제목\n")[1].title, "after: 제목");
    }

    /// 못 읽는 `after:` 는 줄 번호와 거절하고, 계획의 다른 탈과 함께 한 번에 말한다.
    #[test]
    fn after_lines_refuse_what_cannot_stand() {
        let err = |src: &str| parse(src).unwrap_err();
        assert!(err("after: 1\n# e\n- a\n").contains("1줄"), "첫 줄");
        assert!(err("# e\n  after: 1\n- a\n").contains("2줄"), "에픽 줄 밑");
        assert!(err("# e\n- a\n  after:\n").contains("2줄") || err("# e\n- a\n  after:\n").contains("3줄"));
        assert!(err("# e\n- a\n  after: ,\n").contains("가리키는 것이 없다"));
        assert!(err("# e\n- a\n  after: 2\n").contains("2번째"), "없는 번호");
        assert!(err("# e\n- a\n  after: 0\n").contains("0번째"), "0 은 없는 번호다");
        assert!(err("# e\n- a\n  after: 1\n").contains("제 자신"));
        assert!(err("# e\n- a\n  after: 다음\n").contains("\"다음\""), "번호도 id 도 아닌 낱말");
        // 고리 — 고리에 든 막음의 줄을 댄다. 고리 아래에서 기다리는 줄(`c`)이 아니다.
        let looped = err("# e\n- a\n  after: 2\n- b\n  after: 1\n- c\n  after: 1\n");
        assert!(looped.contains("고리"), "{looped}");
        assert_eq!(looped.matches("고리").count(), 1, "고리 하나에 한 번 댄다: {looped}");
        assert!(!looped.contains("7줄"), "고리 밖의 줄을 댔다: {looped}");
        // 따로 선 고리 둘은 한 번에 둘 다 댄다 — 하나 고쳐 다시 넣어야 둘째가 보이면 안 된다(리뷰). 둘째 고리를
        // 기다리는 줄(`e`)은 대지 않는다.
        let two = err("# e\n- a\n  after: 2\n- b\n  after: 1\n- c\n  after: 4\n- d\n  after: 3\n- e\n  after: 4\n");
        assert_eq!(two.matches("고리").count(), 2, "고리마다 한 번 댄다: {two}");
        assert!(!two.contains("11줄"), "고리 밖의 줄을 댔다: {two}");
        // 못 읽은 이슈 줄 밑의 `after:` 는 따로 말하지 않는다 — 그 줄의 거절이 이미 섰다.
        let both = err("# e\n- [x] 틀린 우선순위\n  after: 9\n");
        assert!(!both.contains("3줄"), "{both}");
    }

    /// **되뽑기가 막음을 같은 꼴로 낸다** — 형제는 번호로, 밖의 줄은 id 로. 도로 읽으면 같은 막음이 선다.
    #[test]
    fn render_writes_after_lines_that_read_back() {
        let epic = issue("에픽", Kind::Epic, None, &[]);
        let mut a = issue("바탕", Kind::Issue, None, &[]);
        a.id = "x-aaaa.111".into();
        let mut b = issue("위층", Kind::Issue, None, &[]);
        b.id = "x-aaaa.222".into();
        b.blocked_by = vec!["x-aaaa.111".into(), "x-zzzz".into()];
        let mut c = issue("앞을 기다린다", Kind::Issue, None, &[]);
        c.id = "x-aaaa.333".into();
        c.blocked_by = vec!["x-aaaa.222".into()];
        let md = render(&epic, &[&c, &a, &b]);
        assert_eq!(md, "# 에픽\n- 앞을 기다린다\n  after: 3\n- 바탕\n- 위층\n  after: 2, x-zzzz\n");
        let got = one(&md);
        assert_eq!(got[1].after, vec![After::Draft(3)]);
        assert_eq!(got[3].after, vec![After::Draft(2), After::Id("x-zzzz".into())]);
        assert!(lossy(&epic, &[&c, &a, &b]).is_empty());
        // 막음이 없으면 줄이 바이트째 그대로다.
        assert_eq!(render(&epic, &[&a]), "# 에픽\n- 바탕\n");
        // id 꼴이 아닌 막음(손으로 고친 줄)은 못 낸다 — 그 멤버를 댄다.
        let mut d = issue("손으로 고친 막음", Kind::Issue, None, &[]);
        d.id = "x-aaaa.444".into();
        d.blocked_by = vec!["엉뚱한 값".into()];
        assert_eq!(render(&epic, &[&d]), "# 에픽\n- 손으로 고친 막음\n");
        assert_eq!(lossy(&epic, &[&d]), vec!["x-aaaa.444"]);
        // 서 있지 않은 막는 줄(`moai rm` 이 남긴 끊긴 참조)은 `add --from` 이 거절하니 안 내고, 그 멤버를 댄다(리뷰).
        let gone = |id: &str| id != "x-zzzz";
        assert_eq!(render_in(&epic, &[&a, &b], &gone), "# 에픽\n- 바탕\n- 위층\n  after: 1\n");
        assert_eq!(lossy_in(&epic, &[&a, &b], &gone), vec!["x-aaaa.222"]);
        // 에픽 줄은 `after:` 를 못 받는다 — 막음이 든 에픽은 도로 넣으면 그것을 잃으니 댄다.
        let mut held = issue("막힌 에픽", Kind::Epic, None, &[]);
        held.blocked_by = vec!["x-zzzz".into()];
        assert_eq!(lossy(&held, &[&a]), vec![held.id.as_str()]);
    }

    /// **`after:` 없는 큰 계획은 막음 셈을 안 걷는다**(리뷰) — 풀 번호가 없으면 고리 찾기도 없다. 긴 사슬도 한 번에 푼다.
    #[test]
    fn long_plans_resolve_without_walking_the_plan_per_line() {
        let n = 4000;
        let flat: String = std::iter::once("# e\n".to_string()).chain((1..=n).map(|i| format!("- {i}\n"))).collect();
        assert!(one(&flat).iter().all(|d| d.after.is_empty()));
        // 번호가 없어도 겹친 id 는 하나로 든다.
        assert_eq!(one("# e\n- a\n  after: moai-ab12, moai-ab12\n")[1].after, vec![After::Id("moai-ab12".into())]);
        let chain: String = std::iter::once("# e\n".to_string())
            .chain((1..=n).map(|i| match i {
                1 => "- 1\n".to_string(),
                _ => format!("- {i}\n  after: {}\n", i - 1),
            }))
            .collect();
        let got = one(&chain);
        assert_eq!(got[n].after, vec![After::Draft(n - 1)]);
        // 고리는 여전히 잡는다 — 사슬의 머리가 꼬리를 기다리면 하나의 고리다.
        let looped = parse(&chain.replacen("- 1\n", &format!("- 1\n  after: {n}\n"), 1)).unwrap_err();
        assert_eq!(looped.matches("고리").count(), 1, "{looped}");
    }

    /// **줄 끝의 `@YYYY-MM-DD` 가 기한이다**(moai-ghkp.u1w) — 태그와 섞여 선다. `@` 뒤가 숫자일 때만
    /// 기한으로 읽고, 꼴이 틀리면 줄 번호와 거절한다. `\@` 는 제목의 글자다. 되뽑아도 돌아온다.
    #[test]
    fn a_trailing_at_date_is_the_deadline() {
        let d = one("# 에픽 @2026-10-31\n- [p1] 이슈 #bug @2026-10-20 #parser\n- 사람에게 @raven\n- 이슈 \\@2026\n");
        assert_eq!(d[0].due.as_deref(), Some("2026-10-31"));
        assert_eq!((d[1].title.as_str(), d[1].due.as_deref()), ("이슈", Some("2026-10-20")));
        assert_eq!(d[1].tags, vec!["bug", "parser"]);
        assert_eq!((d[2].title.as_str(), d[2].due.as_deref()), ("사람에게 @raven", None));
        assert_eq!((d[3].title.as_str(), d[3].due.as_deref()), ("이슈 @2026", None));

        let bad = parse("# 에픽\n- 이슈 @2026-02-30\n- 둘 @2026-10-01 @2026-10-02\n").unwrap_err();
        assert!(bad.contains("2줄") && bad.contains("@2026-02-30"), "{bad}");
        assert!(bad.contains("3줄"), "{bad}");

        let mut epic = issue("릴리스", Kind::Epic, None, &[]);
        epic.due_on = Some("2026-10-31".into());
        let mut a = issue("끝이 @2026 인 제목", Kind::Issue, None, &["t"]);
        a.due_on = Some("2026-10-20".into());
        let back = parse(&render(&epic, &[&a])).unwrap();
        assert_eq!(back[0].due.as_deref(), Some("2026-10-31"));
        assert_eq!((back[1].title.as_str(), back[1].due.as_deref()), ("끝이 @2026 인 제목", Some("2026-10-20")));
        let mut tail = issue("마감 @2026", Kind::Issue, None, &[]);
        tail.due_on = None;
        assert_eq!(parse(&render(&epic, &[&tail])).unwrap()[1].title, "마감 @2026");
    }

    #[test]
    fn fullwidth_digits_start_a_date_word_and_can_be_escaped_in_titles() {
        for word in ["@２０２６-10-30", "@２026-10-30", "@~２０２６-10-30", "@２０２６-10-25~2026-10-30"] {
            let err = parse(&format!("# epic\n- task {word}\n")).unwrap_err();
            assert!(err.contains("2줄") && err.contains(word), "{err}");
            let parsed = one(&format!("# epic\n- task \\{word}\n"));
            assert_eq!(parsed[1].title, format!("task {word}"));
            assert!(parsed[1].due.is_none() && parsed[1].start.is_none());
            let epic = issue("epic", Kind::Epic, None, &[]);
            let task = issue(&format!("task {word}"), Kind::Issue, None, &[]);
            assert_eq!(one(&render(&epic, &[&task]))[1].title, task.title);
        }
    }

    #[test]
    fn fullwidth_at_dates_and_escaped_titles_round_trip() {
        let parsed = one("# epic ＠2026-10-31\n- task ＠2026-10-25~2026-10-30\n");
        assert_eq!(parsed[0].due.as_deref(), Some("2026-10-31"));
        assert_eq!((parsed[1].start.as_deref(), parsed[1].due.as_deref()), (Some("2026-10-25"), Some("2026-10-30")));
        for word in ["＠２０２６-10-30", "＠~2026-10-30", "＠2026-02-30"] {
            assert!(parse(&format!("# epic\n- task {word}\n")).is_err());
            let task = issue(&format!("task {word}"), Kind::Issue, None, &[]);
            let epic = issue("epic", Kind::Epic, None, &[]);
            assert_eq!(one(&render(&epic, &[&task]))[1].title, task.title);
        }
        assert!(parse("# epic\n- task @2026-10-30 ＠2026-10-31\n").is_err());
        // A valid date kept as title text comes back as text, and `\＠` keeps the fullwidth sign (review moai-uwi9.j8c).
        let task = issue("task ＠2026-10-30", Kind::Issue, None, &[]);
        let back = one(&render(&issue("epic", Kind::Epic, None, &[]), &[&task]));
        assert_eq!((back[1].title.as_str(), back[1].due.as_deref()), ("task ＠2026-10-30", None));
        assert_eq!(one("# epic\n- 회의 \\＠3층\n")[1].title, "회의 ＠3층");
    }

    #[test]
    fn wide_tildes_parse_ranges_reject_bad_ranges_and_preserve_escaped_titles() {
        for tilde in ['～', '〜'] {
            for marker in ['@', '＠'] {
                let parsed = one(&format!(
                    "# epic {marker}2026-10-25{tilde}2026-10-31\n- task #bug {marker}2026-10-26{tilde}\n"
                ));
                assert_eq!(
                    (parsed[0].start.as_deref(), parsed[0].due.as_deref()),
                    (Some("2026-10-25"), Some("2026-10-31"))
                );
                assert_eq!((parsed[1].start.as_deref(), parsed[1].due.as_deref()), (Some("2026-10-26"), None));
                for date in [
                    format!("{tilde}2026-10-30"),
                    format!("2026-10-31{tilde}2026-10-30"),
                    format!("2026-10-25{tilde}2026-02-30"),
                    format!("2026-10-25{tilde}2026-10-30~2026-10-31"),
                    format!("２０２６-10-25{tilde}2026-10-30"),
                ] {
                    let word = format!("{marker}{date}");
                    let err = parse(&format!("# epic\n- task {word}\n")).unwrap_err();
                    assert!(err.contains("2줄") && err.contains(&word), "{err}");
                    assert_eq!(one(&format!("# epic\n- task \\{word}\n"))[1].title, format!("task {word}"));
                }
                // Literal titles keep the original separator while actual dates render canonically.
                let epic = issue("epic", Kind::Epic, None, &[]);
                let mut task = issue(&format!("task {marker}2026-10-25{tilde}2026-10-30"), Kind::Issue, None, &[]);
                task.starts_on = Some("2026-10-25".into());
                task.due_on = Some("2026-10-30".into());
                let rendered = render(&epic, &[&task]);
                assert!(rendered.contains("@2026-10-25~2026-10-30"));
                let back = one(&rendered);
                assert_eq!(back[1].title, task.title);
                assert_eq!(
                    (back[1].start.as_ref(), back[1].due.as_ref()),
                    (task.starts_on.as_ref(), task.due_on.as_ref())
                );
            }
        }
    }

    /// **`@` 는 시작~기한 꼴도 받는다**(moai-xf0p.due) — `@시작~기한`, `@시작~`(시작만), `@기한`(전처럼). 에픽 줄과
    /// 이슈 줄 둘 다 받는다. 꼴이 틀리거나 시작이 기한보다 뒤거나 한 줄에 `@` 가 둘이면 줄 번호와 거절한다.
    /// `\@` 는 제목의 글자고, 되뽑으면 도로 돌아온다.
    #[test]
    fn a_trailing_at_range_is_the_start_and_the_deadline() {
        let d = one(
            "# 에픽 @2026-10-25~2026-10-30\n- [p1] 둘 #bug @2026-10-26~2026-10-28 #parser\n- 시작만 @2026-10-27~\n- 기한만 @2026-10-29\n- 없음\n- 글자 \\@2026-10-25~\n- 빈 시작 \\@~2026-10-30\n",
        );
        let at = |k: usize| (d[k].start.as_deref(), d[k].due.as_deref());
        assert_eq!(at(0), (Some("2026-10-25"), Some("2026-10-30")));
        assert_eq!(at(1), (Some("2026-10-26"), Some("2026-10-28")));
        assert_eq!((d[1].title.as_str(), d[1].tags.clone()), ("둘", vec!["bug".to_string(), "parser".to_string()]));
        assert_eq!(at(2), (Some("2026-10-27"), None));
        assert_eq!(at(3), (None, Some("2026-10-29")));
        assert_eq!(at(4), (None, None));
        assert_eq!((d[5].title.as_str(), at(5)), ("글자 @2026-10-25~", (None, None)));
        assert_eq!((d[6].title.as_str(), at(6)), ("빈 시작 @~2026-10-30", (None, None)));

        // 틀린 꼴은 줄 번호와 거절한다 — 날짜 오타, 빈 기한 자리 아닌 `~`, 시작 > 기한, 둘째 `@`, 그리고 시작 자리를
        // 비운 `@~기한`(리뷰) — 그 꼴이 말없이 제목에 남으면 기한만 적으려던 줄이 기한 없이 만들어진다.
        for (src, line) in [
            ("# 에픽\n- 이슈 @~2026-10-30\n", "2줄"),
            ("# 에픽 @~2026-10-30\n- 이슈\n", "1줄"),
            ("# 에픽\n- 이슈 @2026-10-25~2026-02-30\n", "2줄"),
            ("# 에픽\n- 이슈 @2026-10-25~2026-10-30~2026-11-01\n", "2줄"),
            ("# 에픽\n- 이슈 @2026-10-30~2026-10-25\n", "2줄"),
            ("# 에픽\n- 이슈 @2026-10-25~ @2026-10-30\n", "2줄"),
            ("# 에픽 @2026-10-30~2026-10-25\n- 이슈\n", "1줄"),
        ] {
            let bad = parse(src).unwrap_err();
            assert!(bad.contains(line), "{src:?}: {bad}");
        }
        // 시작이 기한보다 뒤인 것은 같은 날이면 받는다 — 하루짜리 일이다.
        assert_eq!(one("# 에픽\n- 하루 @2026-10-25~2026-10-25\n")[1].start.as_deref(), Some("2026-10-25"));

        // 되뽑아도 돌아온다.
        let mut epic = issue("릴리스", Kind::Epic, None, &[]);
        (epic.starts_on, epic.due_on) = (Some("2026-10-25".into()), Some("2026-10-30".into()));
        let mut a = issue("시작만", Kind::Issue, None, &[]);
        a.starts_on = Some("2026-10-27".into());
        let md = render(&epic, &[&a]);
        assert_eq!(md, "# 릴리스 @2026-10-25~2026-10-30\n- 시작만 @2026-10-27~\n");
        let back = parse(&md).unwrap();
        assert_eq!((back[0].start.as_deref(), back[0].due.as_deref()), (Some("2026-10-25"), Some("2026-10-30")));
        assert_eq!((back[1].start.as_deref(), back[1].due.as_deref()), (Some("2026-10-27"), None));
        assert!(lossy(&epic, &[&a]).is_empty(), "되뽑은 계획이 도로 안 들어간다");
        // 에픽의 기한 뒤에서 시작하는 멤버는 틀에 담지 못한다.
        a.starts_on = Some("2026-11-02".into());
        assert_eq!(lossy(&epic, &[&a]), vec![a.id.as_str()]);

        // 제목 끝의 `@~숫자…` 는 날짜 자리라 되뽑을 때 `\` 를 앞에 두고, 도로 읽으면 제목으로 돌아온다.
        let tail = issue("빈 시작 @~2026-10-30", Kind::Issue, None, &[]);
        let md = render(&epic, &[&tail]);
        assert!(md.ends_with("- 빈 시작 \\@~2026-10-30\n"), "{md}");
        assert_eq!(parse(&md).unwrap()[1].title, "빈 시작 @~2026-10-30");
        assert!(lossy(&epic, &[&tail]).is_empty(), "되뽑은 제목이 도로 안 들어간다");
    }

    /// **되뽑은 것은 도로 들어가야 한다.** 이 짝이 어긋나면 `--as-plan` 은
    /// 템플릿이 아니라 손으로 고쳐야 쓸 수 있는 글이다.
    #[test]
    fn what_render_writes_parse_reads_back() {
        let epic = issue("릴리스", Kind::Epic, Some(1), &["release"]);
        let a = issue("--json 이 #1 에서 깨진다", Kind::Issue, Some(0), &["bug", "parser"]);
        let b = issue("태그도 우선순위도 없다", Kind::Issue, None, &[]);
        let md = render(&epic, &[&a, &b]);
        assert_eq!(
            md,
            "# [p1] 릴리스 #release\n- [p0] --json 이 #1 에서 깨진다 #bug #parser\n- 태그도 우선순위도 없다\n"
        );
        let got = one(&md);
        assert_eq!(
            got[0],
            Draft {
                kind: Kind::Epic,
                title: "릴리스".into(),
                priority: Some(1),
                tags: vec!["release".into()],
                epic: None,
                due: None,
                start: None,
                after: vec![]
            }
        );
        assert_eq!(
            got[1],
            Draft {
                kind: Kind::Issue,
                title: a.title.clone(),
                priority: Some(0),
                tags: vec!["bug".into(), "parser".into()],
                epic: Some(0),
                due: None,
                start: None,
                after: vec![]
            }
        );
        assert_eq!(
            got[2],
            Draft {
                kind: Kind::Issue,
                title: b.title.clone(),
                priority: None,
                tags: vec![],
                epic: Some(0),
                due: None,
                start: None,
                after: vec![]
            }
        );
    }

    /// 손으로 고친 파일의 제목에 줄바꿈이나 ESC 가 들어도 한 줄에 하나로 선다.
    #[test]
    fn a_title_that_spans_lines_stays_one_line() {
        let epic = issue("가", Kind::Epic, None, &[]);
        let bad = issue("앞\n뒤\u{1b}[2J", Kind::Issue, None, &[]);
        let md = render(&epic, &[&bad]);
        assert_eq!(md, "# 가\n- 앞  뒤[2J\n");
        assert_eq!(one(&md).len(), 2, "줄바꿈이 이슈를 하나 더 만들었다");
    }

    /// **앞머리 `[` 와 끝의 `#낱말` 을 든 제목도 도로 들어간다**(moai-a5pz). 형식에
    /// 이스케이프가 없던 때는 `[WIP] 반쯤` 이 우선순위로 읽혀 거부되고 `이슈 #12` 는 끝
    /// 낱말이 태그로 먹혔다(리뷰 moai-nb8d.j61). render 는 필요한 자리만 `\[`·`\#` 로 쓰고
    /// parse 가 푼다 — render → parse 가 같은 계획이다.
    #[test]
    fn titles_with_a_leading_bracket_or_trailing_hashes_round_trip() {
        let epic = issue("[릴리스] 준비 #2", Kind::Epic, Some(2), &["release"]);
        let wip = issue("[WIP] 반쯤", Kind::Issue, None, &[]);
        let hash = issue("이슈 #12 를 고친다 #12", Kind::Issue, Some(1), &["bug"]);
        let two = issue("끝이 #a #b", Kind::Issue, None, &[]);
        let lone = issue("#12", Kind::Issue, None, &["x"]);
        let middle = issue("--json 이 #1 에서 깨진다", Kind::Issue, Some(0), &["bug"]);
        let all = [&wip, &hash, &two, &lone, &middle];
        let md = render(&epic, &all);
        assert_eq!(
            md,
            "# [p2] \\[릴리스] 준비 \\#2 #release\n- \\[WIP] 반쯤\n- [p1] 이슈 #12 를 고친다 \\#12 #bug\n- 끝이 \\#a \\#b\n- \\#12 #x\n- [p0] --json 이 #1 에서 깨진다 #bug\n",
            "가운데 # 은 이스케이프하지 않는다"
        );
        let got = one(&md);
        for (d, i) in got.iter().zip(std::iter::once(&epic).chain(all)) {
            assert_eq!(
                (d.title.as_str(), d.priority, d.tags.as_slice()),
                (i.title.as_str(), i.priority, i.tags.as_slice()),
                "{md}"
            );
        }
        assert!(lossy(&epic, &all).is_empty(), "되돌아 읽히는데 lossy 가 짚었다");

        // 태그 고리는 `' '` 가 아닌 공백(전각·NBSP)에서도 낱말을 가른다 — 이스케이프도 같은 자리를 본다.
        let wide = issue("메모\u{3000}#12", Kind::Issue, None, &["x"]);
        let nbsp = issue("[a]\u{a0}#1 #2", Kind::Issue, Some(1), &[]);
        assert_eq!(
            render(&epic, &[&wide, &nbsp]).lines().skip(1).collect::<Vec<_>>(),
            ["- 메모\u{3000}\\#12 #x", "- [p1] \\[a]\u{a0}\\#1 \\#2"]
        );
        assert!(lossy(&epic, &[&wide, &nbsp]).is_empty(), "전각 공백 뒤의 #낱말 을 태그로 먹었다");
    }

    /// 사람이 손으로 쓸 때도 같은 이스케이프를 받고, **오타는 여전히 거절한다** — `[P1]`
    /// 이 조용히 제목이 되면 우선순위를 잃은 것을 아무도 모른다(사람이 정했다, moai-a5pz).
    #[test]
    fn escapes_are_read_by_hand_and_typos_are_still_refused() {
        // 가운데 `#` 은 원래 태그로 안 읽혀 이스케이프가 필요 없다 — 끝쪽의 `\#` 만 푼다.
        let got = one("# 가\n- \\[x] 체크박스처럼 #todo\n- 우선 #1 과 \\#2\n- [p1] \\[p2] 는 제목\n");
        assert_eq!(
            (got[1].title.as_str(), got[1].priority, got[1].tags.as_slice()),
            ("[x] 체크박스처럼", None, &["todo".to_string()][..])
        );
        assert_eq!((got[2].title.as_str(), got[2].tags.len()), ("우선 #1 과 #2", 0));
        assert_eq!(
            (got[3].title.as_str(), got[3].priority),
            ("[p2] 는 제목", Some(1)),
            "우선순위 뒤의 이스케이프를 못 풀었다"
        );
        let e = parse("# 가\n- [P1] 대문자\n- [x] 체크박스\n").unwrap_err();
        assert!(e.contains("2줄") && e.contains("3줄"), "오타를 제목으로 받았다 — {e}");
    }

    /// 이스케이프로도 못 담는 제목은 **여전히 이름이 불린다** — lossy 는 짝이 도로 읽어
    /// 견주는 안전망이다(사람이 정했다). 원래 역슬래시로 시작하는 제목은 이스케이프를 푸는
    /// 규칙과 부딪친다. 줄바꿈은 `one_line` 한 줄로 견주므로 여기서 안 짚는다 —
    /// `a_title_that_spans_lines_stays_one_line` 이 따로 본다.
    #[test]
    fn titles_even_escaping_cannot_hold_are_still_named() {
        let epic = issue("가", Kind::Epic, None, &[]);
        let mut slash = issue("\\[이미 역슬래시]", Kind::Issue, None, &[]);
        slash.id = "x-slash".into();
        let mut fine = issue("[WIP] 반쯤", Kind::Issue, None, &[]);
        fine.id = "x-fine".into();
        assert_eq!(lossy(&epic, &[&slash, &fine]), ["x-slash"]);
    }

    /// 멤버가 없는 에픽도 도로 들어가는 계획이다 — 에픽 줄 하나.
    #[test]
    fn an_empty_epic_is_one_line() {
        let md = render(&issue("빈 에픽", Kind::Epic, None, &[]), &[]);
        assert_eq!(md, "# 빈 에픽\n");
        assert_eq!(one(&md).len(), 1);
    }

    /// 제목·우선순위·태그로 줄여 본다.
    fn seen(drafts: &[Draft]) -> Vec<(&str, Option<u8>, &[String])> {
        drafts.iter().map(|d| (d.title.as_str(), d.priority, d.tags.as_slice())).collect()
    }

    /// **템플릿의 `{{이름}}` 은 `--var` 로 채운다**(moai-3faw). 형식을 읽은 뒤 제목에 채운다.
    #[test]
    fn variables_are_filled_into_the_titles() {
        let tpl = "# 릴리스 {{version}}\n- [p1] {{version}} 태그를 단다 #release\n- {{channel}} 채널에 올린다\n";
        let got = fill(tpl, &[("version", "1.2"), ("channel", "stable")]).unwrap();
        assert_eq!(got, one("# 릴리스 1.2\n- [p1] 1.2 태그를 단다 #release\n- stable 채널에 올린다\n"));
        let title = |src: &str, v: &[(&str, &str)]| fill(src, v).unwrap().remove(0).title;
        // 값 안의 `{{…}}` 는 다시 펴지 않는다 — 한 번뿐이다.
        assert_eq!(title("# {{a}}\n", &[("a", "{{a}}")]), "{{a}}");
        // 겹친 중괄호 안의 이름도 변수다 — `{{{a}}}` 의 `{{a}}` 를 놓치면 준 `--var a` 가 거절된다.
        assert_eq!(title("# {{{a}}} {{{{a}}}}\n", &[("a", "1")]), "{1} {{1}}");
        // 닫히지 않은 `{{` 는 글자고, 그 뒤의 변수는 그대로 읽는다. 여러 바이트 글자 사이에서도.
        assert_eq!(title("# 가{{나 {{a}}다{{\n", &[("a", "값")]), "가{{나 값다{{");
        // 이름 글자가 아닌 것에서 멈추고 바로 뒤의 `}}` 를 본다 — `}` 가 끼거나 닫는 짝이 먼 것은 글자다.
        assert_eq!(title("# {{a}b}} {{a\n", &[]), "{{a}b}} {{a");
    }

    /// 변수가 없고 `--var` 도 없으면 [`parse`] 와 같다 — 여느 계획이 안 바뀐다. 이름 모양이 아닌
    /// `{{…}}` 는 변수가 아니라 글자다.
    #[test]
    fn a_plan_without_variables_is_untouched() {
        let plain = "# 가\n- --json 이 #1 에서 깨진다 #bug\n- {{ 빈칸 }} 과 {{}} 와 {{a b}} 와 {{버전}} 는 글자\n";
        assert_eq!(fill(plain, &[]).unwrap(), one(plain));
    }

    /// **못 채운 변수와 파일에 없는 `--var` 는 이름을 전부 대며 거절한다**(사람이 정했다) — 반만
    /// 채운 계획이 조용히 만들어지거나 오타가 넘어가지 않게.
    #[test]
    fn missing_and_unknown_variables_are_refused_by_name() {
        let tpl = "# {{version}}\n- {{channel}} 과 {{version}} 과 {{owner}}\n";
        let e = fill(tpl, &[("version", "1")]).unwrap_err();
        assert!(e.contains("channel") && e.contains("owner"), "빠진 이름을 다 안 댔다 — {e}");
        assert_eq!(e.matches("version").count(), 0, "채운 것까지 댔다 — {e}");
        let e = fill(tpl, &[("version", "1"), ("channel", "c"), ("owner", "o"), ("verison", "2")]).unwrap_err();
        assert!(e.contains("verison"), "파일에 없는 --var 를 안 댔다 — {e}");
        assert!(fill("# 변수 없음\n", &[("x", "1")]).is_err(), "쓸 곳 없는 --var 를 받았다");
    }

    /// **`\{{` 는 변수가 아니라 글자 `{{` 다**(moai-xqxu) — 제목에 `{{이름}}` 문법 자체를 적을 수 있게.
    /// 변수로 세지 않으니 채우라고 거절하지도 않는다.
    #[test]
    fn an_escaped_brace_pair_is_text_not_a_variable() {
        assert_eq!(fill("# \\{{version}} 문법을 적는다\n", &[]).unwrap()[0].title, "{{version}} 문법을 적는다");
        assert_eq!(
            fill("# {{v}} 과 \\{{v}} #\\{{t}}\n", &[("v", "1")]).unwrap(),
            one("# 1 과 {{v}} #{{t}}\n"),
            "이스케이프한 자리까지 채웠다"
        );
    }

    /// **되뽑은 계획의 제목에 든 `{{` 는 `\{{` 로 쓴다**(moai-xqxu) — 도로 넣을 때 채우지 않은 변수로
    /// 거절되지 않는다. 채우기를 지나 읽어도 같은 제목이다.
    #[test]
    fn titles_with_braces_round_trip_through_fill() {
        let epic = issue("{{version}} 문법", Kind::Epic, None, &[]);
        // 태그의 `{{` 도 되돌아온다(리뷰 moai-xqxu.fc3).
        let a = issue("겹친 {{{a}}} 와 {{ 빈칸 }}", Kind::Issue, Some(1), &["x", "{{t}}"]);
        let b = issue("{{", Kind::Issue, None, &[]);
        let md = render(&epic, &[&a, &b]);
        assert!(md.starts_with("# \\{{version}} 문법\n"), "{md}");
        let got = fill(&md, &[]).expect("되뽑은 계획이 변수로 거절됐다");
        for (d, i) in got.iter().zip([&epic, &a, &b]) {
            assert_eq!(
                (d.title.as_str(), d.priority, d.tags.as_slice()),
                (i.title.as_str(), i.priority, i.tags.as_slice()),
                "{md}"
            );
        }
        assert!(lossy(&epic, &[&a, &b]).is_empty(), "되돌아 읽히는데 lossy 가 짚었다");
    }

    /// **`{{` 바로 앞의 역슬래시는 쌍으로 센다**(moai-nqk5, 사람이 정했다) — `\\` 는 글자 역슬래시
    /// 하나, 홀수면 마지막 하나가 `{{` 를 글자로 만든다. 그래야 `C:\{{dir}}` 같은 제목을 템플릿에 적는다.
    /// `{{` 앞이 아닌 역슬래시는 그대로다.
    #[test]
    fn backslashes_before_braces_count_in_pairs() {
        let x = [("dir", "x")];
        assert_eq!(expand("C:\\{{dir}}", &x).0, "C:{{dir}}", "홀수 하나는 전처럼 글자 {{");
        assert_eq!(expand("C:\\\\{{dir}}", &x).0, "C:\\x", "짝이면 역슬래시 하나와 변수");
        assert_eq!(expand("C:\\\\\\{{dir}}", &x).0, "C:\\{{dir}}", "셋이면 역슬래시 하나와 글자 {{");
        assert_eq!(expand("C:\\\\\\\\{{dir}}", &x).0, "C:\\\\x", "넷이면 역슬래시 둘과 변수");
        assert_eq!(expand("C:\\temp \\\\ {{dir}}", &x).0, "C:\\temp \\\\ x", "{{ 앞이 아닌 역슬래시를 건드렸다");
        // 짝으로 선 변수도 필수다 — 채우지 않으면 이름을 댄다.
        assert!(fill("# 경로 \\\\{{dir}}\n", &[]).unwrap_err().contains("dir"));
        assert_eq!(fill("# 경로 \\\\{{dir}}\n", &x).unwrap()[0].title, "경로 \\x");
    }

    /// **되뽑은 계획이 `{{` 앞 역슬래시를 든 제목·태그도 되돌린다**(moai-nqk5) — render 가 그 역슬래시를
    /// 두 배로 쓰고 `{{` 를 `\{{` 로 써, 채우기를 지나 읽어도 같은 제목이다.
    #[test]
    fn backslashes_before_braces_round_trip_through_fill() {
        let epic = issue("C:\\{{dir}} 에 둔다", Kind::Epic, None, &[]);
        let a = issue("둘 \\\\{{x}} 셋 \\\\\\{{", Kind::Issue, Some(2), &["t\\{{u}}"]);
        let b = issue("끝이 역슬래시 \\", Kind::Issue, None, &[]);
        let md = render(&epic, &[&a, &b]);
        assert!(md.starts_with("# C:\\\\\\{{dir}} 에 둔다\n"), "{md}");
        let got = fill(&md, &[]).expect("되뽑은 계획이 변수로 거절됐다");
        for (d, i) in got.iter().zip([&epic, &a, &b]) {
            assert_eq!(
                (d.title.as_str(), d.priority, d.tags.as_slice()),
                (i.title.as_str(), i.priority, i.tags.as_slice()),
                "{md}"
            );
        }
        assert!(lossy(&epic, &[&a, &b]).is_empty(), "되돌아 읽히는데 lossy 가 짚었다");
    }

    /// **`--var` 값은 늘 제목 글자다**(사람이 정했다, 리뷰 moai-cypw.nn4) — 값이 우선순위나 태그를
    /// 바꾸지 못하고, 값의 글자는 역슬래시까지 그대로 제목에 선다. 우선순위와 태그는 템플릿 파일에서만
    /// 정한다.
    #[test]
    fn a_value_cannot_set_priority_or_tags() {
        let tpl = "# 에픽 {{e}}\n- {{p}}\n- [p2] {{p}}\n- 끝에 {{t}}\n- 끝에 {{t}} #release\n- 가운데 {{t}} 뒤\n";
        let got = fill(tpl, &[("e", "#1"), ("p", "[p0] 몰래"), ("t", "x #injected")]).unwrap();
        assert_eq!(
            seen(&got),
            [
                ("에픽 #1", None, &[][..]),
                ("[p0] 몰래", None, &[][..]),
                ("[p0] 몰래", Some(2), &[][..]),
                ("끝에 x #injected", None, &[][..]),
                ("끝에 x #injected", None, &["release".to_string()][..]),
                ("가운데 x #injected 뒤", None, &[][..]),
            ],
            "{tpl}"
        );
        // 값 앞뒤의 빈칸이 우선순위·태그를 세우지 않고, 앞 글에 붙은 값에는 역슬래시가 새지 않는다.
        let got = fill(
            "# e\n- {{a}}\n- {{b}}\n- 끝 {{c}}\n- 끝{{d}}\n- {{g}}#x\n",
            &[("a", " [p0] 몰래"), ("b", "\u{3000}[p0] 몰래"), ("c", "x #inj  "), ("d", "#a #b"), ("g", "q ")],
        )
        .unwrap();
        assert_eq!(
            seen(&got),
            [
                ("e", None, &[][..]),
                ("[p0] 몰래", None, &[][..]),
                ("[p0] 몰래", None, &[][..]),
                ("끝 x #inj", None, &[][..]),
                ("끝#a #b", None, &[][..]),
                ("q #x", None, &[][..]),
            ]
        );
        // 값 뒤에 붙은 글·이웃한 변수·뒤 변수의 빈칸도 값의 `#낱말` 을 태그로 만들거나 제목에 역슬래시를
        // 남기지 못하고, 값이 든 역슬래시는 먹히지 않는다 — 값은 형식을 안 지난다.
        let got = fill(
            "# e\n- 이슈 {{n}}번\n- {{a}}{{b}}\n- {{c}} \\#{{d}}\n- {{e}}\n- 끝 {{f}}\n",
            &[
                ("n", "#12"),
                ("a", "x #inj"),
                ("b", "foo"),
                ("c", "p #q"),
                ("d", "x y"),
                ("e", "\\[p0] x"),
                ("f", "경로 \\#x"),
            ],
        )
        .unwrap();
        assert_eq!(
            seen(&got)[1..],
            [
                ("이슈 #12번", None, &[][..]),
                ("x #injfoo", None, &[][..]),
                ("p #q #x y", None, &[][..]),
                ("\\[p0] x", None, &[][..]),
                ("끝 경로 \\#x", None, &[][..]),
            ]
        );
    }

    /// **변수는 제목 자리에만 선다** — 값은 늘 제목 글자라는 결정(사람이 정했다)의 뒷면이다. 줄머리·
    /// 우선순위·태그 자리의 변수는 값이 형식을 정하게 되므로 줄이나 태그를 대며 거절한다. 전에는 값이
    /// 에픽을 더 세우고 우선순위·태그를 세웠다.
    #[test]
    fn a_variable_outside_the_title_is_refused() {
        for (tpl, value, says) in [
            ("# e\n- 끝 #{{v}}\n", "bug", "#{{v}}"),
            ("# e\n- 끝 #pre{{v}}\n", "fix", "#pre{{v}}"),
            ("# e\n- [p{{v}}] 제목\n", "0", "2줄"),
            ("# e\n- [{{v}}] 제목\n", "p1", "2줄"),
            ("# e\n{{v}}\n- 태그를 단다\n", "# 딴 에픽", "2줄"),
            ("# e\n-{{v}}\n", " [p0] 몰래", "2줄"),
            ("#{{v}}\n- a\n", " [p1] 에픽", "1줄"),
        ] {
            let e = fill(tpl, &[("v", value)]).unwrap_err();
            assert!(e.contains(says), "{tpl:?} 의 거절이 {says} 를 안 댄다 — {e}");
        }
    }

    #[test]
    fn reads_an_epic_and_its_issues() {
        let got = one("# 저장 계층\n- [p1] 원자적으로 쓴다 #enhancement\n- 잘린 줄을 복구한다 #bug\n");
        assert_eq!(got.len(), 3);
        assert_eq!(
            got[0],
            Draft {
                kind: Kind::Epic,
                title: "저장 계층".into(),
                priority: None,
                tags: vec![],
                epic: None,
                due: None,
                start: None,
                after: vec![]
            }
        );
        assert_eq!(
            got[1],
            Draft {
                kind: Kind::Issue,
                title: "원자적으로 쓴다".into(),
                priority: Some(1),
                tags: vec!["enhancement".into()],
                epic: Some(0),
                due: None,
                start: None,
                after: vec![]
            }
        );
        assert_eq!(got[2].epic, Some(0));
    }

    /// 에픽이 둘이면 그다음 이슈는 **뒤엣것**에 붙는다.
    #[test]
    fn a_second_epic_takes_over() {
        let got = one("# 가\n- 첫째\n# 나\n- 둘째\n");
        assert_eq!(got[1].epic, Some(0));
        assert_eq!(got[3].epic, Some(2));
    }

    #[test]
    fn tags_come_off_the_end_only() {
        let got = one("# 가\n- --json 이 #1 에서 깨진다 #bug #parser\n");
        assert_eq!(got[1].title, "--json 이 #1 에서 깨진다", "제목 가운데의 # 을 태그로 봤다");
        assert_eq!(got[1].tags, ["bug", "parser"]);
    }

    #[test]
    fn tags_fold_like_everywhere_else() {
        assert_eq!(one("# 가\n- 제목 #Bug\n")[1].tags, ["bug"]);
    }

    #[test]
    fn blank_lines_and_star_bullets_are_fine() {
        let got = one("\n# 가\n\n* 별표도 받는다\n\n");
        assert_eq!(got.len(), 2);
        assert_eq!(got[1].title, "별표도 받는다");
    }

    /// 못 읽은 줄은 전부 모아 한 번에 말한다.
    #[test]
    fn every_refusal_names_its_line() {
        let e = parse("# 가\n이건 뭔가\n- [p9] 너무 큼\n- [열림] 숫자가 아님\n- \n").unwrap_err();
        for want in ["2줄", "3줄", "4줄", "5줄"] {
            assert!(e.contains(want), "{want} 가 없다 — {e}");
        }
    }

    /// 에픽 없이 시작하면 거부한다. 이 도구는 계획 없이 쌓이는 것을 막으려고
    /// 있고, 대량 생성이야말로 그 일이 제일 잘 일어나는 자리다.
    #[test]
    fn an_issue_without_an_epic_is_refused() {
        let e = parse("- 그냥 하나\n").unwrap_err();
        assert!(e.contains("어느 에픽의") && e.contains("1줄"), "{e}");
    }

    #[test]
    fn nothing_to_read_says_so() {
        assert!(parse("\n\n").unwrap_err().contains("읽을 것이 없다"));
    }
}
