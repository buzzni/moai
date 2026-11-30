// moai 어댑터 `pstack/docs/harness/moai.md` 와 upstream 사본이 어긋나지 않는지 시험한다(moai-usre.g2u).
//
// upstream 의 생성기(`scripts/generate-pstack-harness-trees.mjs`)는 Claude Code 어댑터에 줄이 없는 Cursor 낱말이 스킬
// 글에 나오면 멈춘다 — 이 시험이 그 꼴을 옮긴다. 거기에 moai 의 몫을 더한다: moai 가 덮는 낱말은 moai.md 에도 줄이
// 있어야 하고, 라우터가 대는 플레이북·스킬은 사본에 있어야 하고, setup-pstack 의 역할마다 moai.md `## Models` 에 줄이
// 있어야 한다. "핀을 옮기고 시험을 다시 돈다" 가 고칠 것이 이 시험의 붉은 줄이다.
//
// 검사는 글의 표(`Tree`)를 받는 순수 함수라, 어긋난 사본을 메모리에서 지어 붉어지는지 시험할 수 있다 — 사본 파일은
// MANIFEST 의 sha256 에 묶여 있어 디스크에서는 고칠 수 없다. dev-dependency 는 0개다.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_moai");
const ROUTER: &str = "pstack/skills/poteto-mode/SKILL.md";
const SETUP: &str = "pstack/skills/setup-pstack/SKILL.md";
const CLAUDE: &str = "pstack/docs/harness/claude-code.md";
const MOAI: &str = "pstack/docs/harness/moai.md";
const PLAYBOOKS: &str = "pstack/skills/poteto-mode/playbooks/";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// 트리 경로(`pstack/...`·`cursor-team-kit/...`) → 글. 사본의 마크다운과 moai 의 덧붙임 마크다운만 든다.
#[derive(Clone)]
struct Tree {
    files: BTreeMap<String, String>,
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap()).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if e.file_type().unwrap().is_dir() {
            walk(&e.path(), &rel, out);
        } else if rel.ends_with(".md") {
            out.push((rel, e.path()));
        }
    }
}

impl Tree {
    fn load() -> Tree {
        let mut found = Vec::new();
        walk(&root().join("vendor/cursor-plugins/pstack"), "pstack", &mut found);
        walk(&root().join("vendor/cursor-plugins/cursor-team-kit"), "cursor-team-kit", &mut found);
        let overlay = root().join("src/pstack/overlay");
        if overlay.is_dir() {
            walk(&overlay, "", &mut found);
        }
        let files = found.into_iter().map(|(rel, p)| (rel, std::fs::read_to_string(p).unwrap())).collect();
        Tree { files }
    }

    fn text(&self, path: &str) -> &str {
        self.files.get(path).map(String::as_str).unwrap_or("")
    }

    /// 어긋난 사본을 짓는다 — 글 하나를 고친 복사본.
    fn with(&self, path: &str, edit: impl FnOnce(&str) -> String) -> Tree {
        let mut t = self.clone();
        let new = edit(self.text(path));
        t.files.insert(path.to_string(), new);
        t
    }

    fn without(&self, path: &str) -> Tree {
        let mut t = self.clone();
        t.files.remove(path);
        t
    }
}

// ---- 낱말 찾기 — regex 크레이트 없이 upstream 의 TERMS 를 옮긴다 -----------------------------------------------------

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `needle` 이 앞뒤 경계(`\b`)에 서서 나오는가. 경계가 필요한 쪽만 켠다.
fn find_bounded(text: &str, needle: &str, before: bool, after: bool) -> bool {
    text.match_indices(needle).any(|(i, _)| {
        let b = !before || !text[..i].chars().next_back().is_some_and(is_word);
        let a = !after || !text[i + needle.len()..].chars().next().is_some_and(is_word);
        b && a
    })
}

/// `\bclaude-[a-z]+-\d` 꼴 — 접두어 뒤에 낱말(`family`)과 `-` 와 숫자가 오는가. `grok-\d`·`gpt-\d` 는 낱말이 없다.
fn has_slug(text: &str, prefix: &str, family: bool) -> bool {
    text.match_indices(prefix).any(|(i, _)| {
        if text[..i].chars().next_back().is_some_and(is_word) {
            return false;
        }
        let mut rest = text[i + prefix.len()..].chars().peekable();
        if family {
            let mut n = 0;
            while rest.next_if(|c| c.is_ascii_lowercase()).is_some() {
                n += 1;
            }
            if n == 0 || rest.next() != Some('-') {
                return false;
            }
        }
        rest.next().is_some_and(|c| c.is_ascii_digit())
    })
}

struct Term {
    name: &'static str,
    found: fn(&str) -> bool,
    /// upstream 생성기가 어댑터에서 찾는 글 — claude-code.md 나 moai.md 어느 쪽에든 있어야 한다.
    key: &'static str,
    /// moai 가 덮는 낱말이면 moai.md 에도 있어야 하는 글.
    moai: Option<&'static str>,
}

fn any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| text.contains(n))
}

fn terms() -> Vec<Term> {
    fn t(name: &'static str, found: fn(&str) -> bool, key: &'static str, moai: Option<&'static str>) -> Term {
        Term { name, found, key, moai }
    }
    vec![
        t(
            "`Task`",
            |s| {
                s.contains("`Task`")
                    || ["tool", "subagent", "call"].iter().any(|w| find_bounded(s, &format!("Task {w}"), true, false))
            },
            "`Task`",
            None,
        ),
        t("`AskQuestion`", |s| s.contains("AskQuestion"), "`AskQuestion`", Some("`AskQuestion`")),
        t(
            "todolist",
            |s| {
                let l = s.to_lowercase();
                find_bounded(&l, "todolist", true, true) || find_bounded(&l, "todo list", true, true)
            },
            "todolist",
            Some("todolist"),
        ),
        t("generalPurpose", |s| s.contains("generalPurpose"), "generalPurpose", None),
        t("poteto-agent", |s| s.contains("poteto-agent"), "poteto-agent", Some("`poteto-agent`")),
        t("comment-sicko", |s| s.contains("comment-sicko"), "comment-sicko", Some("`comment-sicko`")),
        t(
            "`readonly: true`",
            |s| any(s, &["readonly: true", "readonly: false", "readonly/Ask"]),
            "`readonly: true`",
            None,
        ),
        t(
            "`environment: \"cloud\"`",
            |s| any(s, &["environment: \"cloud\"", "environment: \"local\""]),
            "`environment: \"cloud\"`",
            Some("`environment: \"cloud\"`"),
        ),
        t("cloud_base_branch", |s| s.contains("cloud_base_branch"), "cloud_base_branch", None),
        t("`run_in_background: true`", |s| s.contains("run_in_background"), "`run_in_background: true`", None),
        t("`resume`", |s| s.contains("`resume`"), "`resume`", None),
        t("`file_attachments`", |s| s.contains("file_attachments"), "`file_attachments`", None),
        t("claude-", |s| has_slug(s, "claude-", true), "claude-", None),
        t("grok-", |s| has_slug(s, "grok-", false), "grok-", None),
        t("gpt-", |s| has_slug(s, "gpt-", false), "gpt-", None),
        t("inherit-parent", |s| s.contains("inherit-parent"), "inherit-parent", Some("inherit-parent")),
        t("pstack-models.mdc", |s| s.contains("pstack-models.mdc"), "pstack-models.mdc", Some("pstack-models.mdc")),
        t(".cursor/skills/", |s| s.contains(".cursor/skills"), ".cursor/skills/", None),
        t("~/.cursor/plugins/", |s| any(s, &[".cursor/plugins", ".cursor-plugin"]), "~/.cursor/plugins/", None),
        t(
            ".cursor/rules/",
            |s| any(s, &[".cursor/rules", "always-applied rule"]),
            ".cursor/rules/",
            Some(".cursor/rules/"),
        ),
        t(
            "agent-transcripts",
            |s| any(s, &["agent-transcripts", ".cursor/projects"]),
            "agent-transcripts",
            Some("agent-transcripts"),
        ),
        t(
            "Cursor-only features",
            |s| {
                any(
                    s,
                    &[
                        "Bugbot",
                        "Cursor automation",
                        "Cursor Automation",
                        "cursor.sh/automations",
                        "cursor.com/automations",
                    ],
                ) || any(s, &["cloud agent", "Cloud agent", "cloud Agent", "Cloud Agent", "built-in PR tool"])
            },
            "Cursor-only features",
            Some("Skipped in moai"),
        ),
        // moai 의 낱말 — upstream 에는 없고, 사본 글이 쓰면 moai 가 답해야 하는 것.
        t("plan file", |s| s.to_lowercase().contains("plan file"), "plan file", Some("plan file")),
        t("decision log", |s| s.to_lowercase().contains("decision log"), "decision log", Some("decision log")),
        t("verdict", |s| s.to_lowercase().contains("verdict"), "verdict", Some("verdict")),
        t("/deslop", |s| s.contains("/deslop"), "/deslop", Some("/deslop")),
        t("control-ui", |s| s.contains("control-ui"), "control-ui", Some("control-ui")),
        t("control-cli", |s| s.contains("control-cli"), "control-cli", Some("control-cli")),
        t("/loop", |s| s.contains("/loop"), "/loop", Some("/loop")),
    ]
}

/// 스킬 이름(`pstack/skills/<name>/...` 의 `<name>`) — 스킬 밖의 글은 `None`.
/// cursor-team-kit 의 스킬도 센다 — moai 가 그것을 같은 어댑터로 읽히기 때문이다(upstream 생성기는 pstack 만 훑는다).
fn skill_of(path: &str) -> Option<&str> {
    // 에이전트 글도 센다 — moai 는 그것을 글로 읽히므로, 거기 나온 Cursor 낱말도 줄이 있어야 한다.
    ["pstack/skills/", "cursor-team-kit/skills/", "pstack/agents/"]
        .iter()
        .find_map(|prefix| path.strip_prefix(prefix))?
        .split('/')
        .next()
}

/// moai.md 에서 그 낱말의 줄이 서야 하는 절 — 다른 절에 우연히 나온 글자로 시험이 통과하지 않게 한다.
fn moai_section_of(term: &str) -> &'static str {
    match term {
        "`AskQuestion`" | "Run another pstack skill" => "## Tools",
        "poteto-agent" | "comment-sicko" | "`environment: \"cloud\"`" => "## Subagent fields",
        "inherit-parent" | "pstack-models.mdc" => "## Models",
        ".cursor/rules/" | "/deslop" | "control-ui" | "control-cli" => "## Paths",
        "Cursor-only features" => "## Cursor-only features",
        "/loop" => "## Runtime",
        // todolist, agent-transcripts, plan file, decision log, verdict
        _ => "## Tracker",
    }
}

/// 이 줄이 다른 스킬을 이름으로만 부르는가(`the **name** skill`, `` `/name` ``) — 링크(`(../name/`)가 있으면 아니다.
/// upstream 생성기의 `namesBareSkill` 이다.
fn names_bare_skill(line: &str, skills: &BTreeSet<String>, own: &str) -> bool {
    let mut names: Vec<&str> = Vec::new();
    for part in line.split("the **").skip(1) {
        if let Some((name, rest)) = part.split_once("**")
            && rest.starts_with(" skill")
        {
            names.push(name);
        }
    }
    for part in line.split("`/").skip(1) {
        if let Some((name, _)) = part.split_once('`') {
            names.push(name);
        }
    }
    names.into_iter().any(|n| n != own && skills.contains(n) && !line.contains(&format!("(../{n}/")))
}

const ROUTE_KEY: &str = "Run another pstack skill";

fn check_routes(tree: &Tree, out: &mut Vec<String>) {
    let skills: BTreeSet<String> = tree.files.keys().filter_map(|p| skill_of(p)).map(str::to_string).collect();
    let users: BTreeSet<&str> = tree
        .files
        .iter()
        .filter_map(|(p, text)| {
            let own = skill_of(p)?;
            text.lines().any(|l| names_bare_skill(l, &skills, own)).then_some(own)
        })
        .collect();
    if users.is_empty() {
        return;
    }
    let users = users.into_iter().collect::<Vec<_>>().join(", ");
    let (claude, moai) = (tree.text(CLAUDE), tree.text(MOAI));
    if !claude.contains(ROUTE_KEY) && !moai.contains(ROUTE_KEY) {
        out.push(format!("neither claude-code.md nor moai.md has a row for {ROUTE_KEY}, used by {users}"));
    }
    if !section(moai, moai_section_of(ROUTE_KEY)).contains(ROUTE_KEY) {
        out.push(format!("moai.md `{}` has no row for {ROUTE_KEY}, used by {users}", moai_section_of(ROUTE_KEY)));
    }
}

fn check_terms(tree: &Tree, out: &mut Vec<String>) {
    let (claude, moai) = (tree.text(CLAUDE), tree.text(MOAI));
    for term in terms() {
        let users: BTreeSet<&str> = tree
            .files
            .iter()
            .filter(|(p, text)| skill_of(p).is_some() && (term.found)(text))
            .filter_map(|(p, _)| skill_of(p))
            .collect();
        if users.is_empty() {
            continue;
        }
        let users = users.into_iter().collect::<Vec<_>>().join(", ");
        if !claude.contains(term.key) && !moai.contains(term.key) {
            out.push(format!("neither claude-code.md nor moai.md has a row for {}, used by {users}", term.name));
        }
        if let Some(key) = term.moai {
            let at = moai_section_of(term.name);
            if !section(moai, at).contains(key) {
                out.push(format!("moai.md `{at}` has no row for {} (`{key}`), used by {users}", term.name));
            }
        }
    }
}

// ---- 플레이북·스킬 이름 ------------------------------------------------------------------------------------------------

fn kebab(title: &str) -> String {
    let kept: String =
        title.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-').collect();
    kept.split_whitespace().collect::<Vec<_>>().join("-")
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

/// 라우터 `## Playbooks` 의 맨 끝 줄 — 쉼표로 이은 제목들.
fn playbook_names(router: &str) -> Vec<String> {
    let tail = router.split("## Playbooks").nth(1).unwrap_or("");
    let last = tail.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("");
    last.trim().trim_end_matches('.').split(", ").map(kebab).filter(|n| !n.is_empty()).collect()
}

fn check_playbooks(tree: &Tree, out: &mut Vec<String>) {
    let listed = playbook_names(tree.text(ROUTER));
    if listed.is_empty() {
        out.push("the router has no `## Playbooks` list".into());
    }
    for name in &listed {
        if !tree.files.contains_key(&format!("{PLAYBOOKS}{name}.md")) {
            out.push(format!("the router lists the playbook `{name}`, but `{PLAYBOOKS}{name}.md` is not in the copy"));
        }
    }
    for path in tree.files.keys() {
        if let Some(name) = path.strip_prefix(PLAYBOOKS).and_then(|n| n.strip_suffix(".md"))
            && !listed.iter().any(|l| l == name)
        {
            out.push(format!("`{path}` is in the copy, but the router's `## Playbooks` list does not name `{name}`"));
        }
    }
}

/// 라우터가 이름 대는 스킬 — `**<name>**`(소문자와 `-` 뿐인 것)와 `` `/<name>` ``.
fn named_skills(router: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let bold: Vec<&str> = router.split("**").collect();
    for (i, inner) in bold.iter().enumerate() {
        if i % 2 == 1 && is_kebab(inner) {
            names.insert((*inner).to_string());
        }
    }
    for part in router.split("`/").skip(1) {
        if let Some((name, _)) = part.split_once('`')
            && is_kebab(name)
        {
            names.insert(name.to_string());
        }
    }
    names
}

fn skill_exists(tree: &Tree, name: &str) -> bool {
    ["pstack", "cursor-team-kit"].iter().any(|d| tree.files.contains_key(&format!("{d}/skills/{name}/SKILL.md")))
}

/// 원칙 목록의 `- **Title.**` 줄 — 스킬 이름은 `principle-<title>` 이고, 줄이 `**principle-…**` 로 직접 대면 그것이다.
fn principle_names(router: &str) -> Vec<String> {
    let section = router.split("## Principles").nth(1).and_then(|s| s.split("## Autonomy").next()).unwrap_or("");
    section
        .lines()
        .filter_map(|l| l.strip_prefix("- **"))
        .map(|rest| {
            if let Some(tail) = rest.split("**principle-").nth(1) {
                let end = tail.find("**").unwrap_or(tail.len());
                return format!("principle-{}", &tail[..end]);
            }
            let title = rest.split("**").next().unwrap_or("");
            format!("principle-{}", kebab(title.trim_end_matches('.')))
        })
        .collect()
}

fn check_names(tree: &Tree, out: &mut Vec<String>) {
    let router = tree.text(ROUTER);
    for name in named_skills(router) {
        if !skill_exists(tree, &name) {
            out.push(format!(
                "the router names the skill `{name}`, but neither `pstack/skills/` nor `cursor-team-kit/skills/` has it"
            ));
        }
    }
    for name in principle_names(router) {
        if !skill_exists(tree, &name) {
            out.push(format!("the router's Principles list names `{name}`, which is not in `pstack/skills/`"));
        }
    }
}

// ---- 어댑터의 모양 -----------------------------------------------------------------------------------------------------

fn headings(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("## ")).collect()
}

/// 표 줄의 첫 칸. 머리 줄(`Cursor`)과 구분선은 뺀다.
fn first_cells(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|l| l.strip_prefix("| "))
        .filter_map(|l| l.split_once(" | ").map(|(cell, _)| cell))
        .filter(|c| *c != "Cursor" && !c.starts_with("---"))
        .collect()
}

/// moai 가 claude-code.md 의 줄을 덮지 않고 그대로 받는 첫 칸 — 새 줄이 생기면 여기서 정하라는 붉음이 난다.
const INHERITED: &[&str] = &[
    "`Task`",
    "`Grep`, `Glob`",
    "`subagent_type: generalPurpose`",
    "`readonly: true`",
    "`readonly: false`",
    "`environment: \"local\"`",
    "`cloud_base_branch: <b>`",
    "`run_in_background: true`",
    "`resume`",
    "`file_attachments`",
    "`claude-<family>-<version>-<effort>[-fast]`, such as `claude-opus-5-5-xhigh`",
    "A `gemini-*` or other non-Claude slug",
    "`auto` or `inherit-parent`",
    "`.cursor/skills/`, `~/.cursor/skills/`",
    "`~/.cursor/plugins/`, `.cursor-plugin/plugin.json`",
    "Transcripts in `~/.cursor/projects/<slug>/agent-transcripts/`",
];

fn check_adapter(tree: &Tree, out: &mut Vec<String>) {
    let (claude, moai) = (tree.text(CLAUDE), tree.text(MOAI));
    if moai.is_empty() {
        out.push(format!("`{MOAI}` is missing"));
        return;
    }
    let moai_heads = headings(moai);
    for h in headings(claude) {
        if !moai_heads.contains(&h) {
            out.push(format!("moai.md has no `{h}` section, which claude-code.md has"));
        }
    }
    let (claude_cells, moai_cells) = (first_cells(claude), first_cells(moai));
    // 같은 이름의 절 안에서 견준다 — 다른 절(Divergences)에 같은 글자가 있어도 그 절의 줄이 지워지면 붉어진다.
    for h in headings(claude) {
        let here = first_cells(section(moai, h));
        for cell in first_cells(section(claude, h)) {
            if !here.contains(&cell) && !INHERITED.contains(&cell) {
                out.push(format!(
                    "claude-code.md has a row `{cell}` under `{h}` that moai.md neither answers there nor takes as it is — add a row to moai.md or list it in INHERITED"
                ));
            }
        }
    }
    for cell in INHERITED {
        if !claude_cells.contains(cell) {
            out.push(format!("INHERITED lists `{cell}`, which claude-code.md no longer has"));
        }
    }
    for cell in INHERITED {
        if moai_cells.contains(cell) {
            out.push(format!("moai.md answers `{cell}` although INHERITED says moai takes it as it is — drop one"));
        }
    }
}

/// setup-pstack step 5 의 역할 줄 — "Shape:" 뒤 울타리 안의 `<역할>: <값>` 줄.
fn role_lines(setup: &str) -> Vec<String> {
    let fence = setup.split("Shape:").nth(1).and_then(|s| s.split("```").nth(1)).unwrap_or("");
    fence
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("---"))
        .filter_map(|l| l.split_once(": ").map(|(role, _)| role))
        .filter(|role| !matches!(*role, "description" | "alwaysApply"))
        .map(str::to_string)
        .collect()
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let Some(start) = text.find(&format!("\n{heading}\n")) else { return "" };
    let rest = &text[start + 1..];
    let body = &rest[heading.len()..];
    &body[..body.find("\n## ").unwrap_or(body.len())]
}

fn check_roles(tree: &Tree, out: &mut Vec<String>) {
    let roles = role_lines(tree.text(SETUP));
    if roles.is_empty() {
        out.push("setup-pstack has no role lines in its step 5 shape".into());
    }
    let models = section(tree.text(MOAI), "## Models");
    for role in roles {
        if !models.contains(&format!("`{role}`")) {
            out.push(format!("moai.md `## Models` has no row for the role `{role}`, which setup-pstack step 5 writes"));
        }
    }
}

/// 사본이 어댑터와 어긋난 곳 전부. 비어 있으면 어긋남이 없다.
fn drift(tree: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    check_playbooks(tree, &mut out);
    check_names(tree, &mut out);
    check_adapter(tree, &mut out);
    check_terms(tree, &mut out);
    check_routes(tree, &mut out);
    check_roles(tree, &mut out);
    out
}

fn says(problems: &[String], parts: &[&str]) -> bool {
    problems.iter().any(|p| parts.iter().all(|w| p.contains(w)))
}

// ---- 시험 -------------------------------------------------------------------------------------------------------------

#[test]
fn the_pinned_copy_and_the_moai_adapter_agree() {
    let problems = drift(&Tree::load());
    assert!(problems.is_empty(), "the pinned pstack copy drifted from docs/harness/moai.md:\n{}", problems.join("\n"));
}

#[test]
fn the_check_reads_the_things_it_claims_to() {
    // 빈 검사가 통과하는 것을 막는다 — 읽은 것이 실제로 있어야 한다.
    let tree = Tree::load();
    assert_eq!(playbook_names(tree.text(ROUTER)).len(), 22, "the router lists 22 playbooks at this pin");
    assert!(named_skills(tree.text(ROUTER)).len() >= 10);
    assert_eq!(principle_names(tree.text(ROUTER)).len(), 24, "the router lists 24 principles at this pin");
    assert!(role_lines(tree.text(SETUP)).len() >= 9);
    assert!(first_cells(tree.text(CLAUDE)).len() >= 20);
    assert!(
        terms().iter().filter(|t| tree.files.iter().any(|(p, s)| skill_of(p).is_some() && (t.found)(s))).count() >= 20
    );
}

#[test]
fn a_playbook_gone_from_the_copy_is_named() {
    let tree = Tree::load().without("pstack/skills/poteto-mode/playbooks/bug-fix.md");
    let problems = drift(&tree);
    assert!(says(&problems, &["`bug-fix`", "not in the copy"]), "{problems:?}");
}

#[test]
fn a_playbook_the_router_does_not_list_is_named() {
    let tree = Tree::load().with("pstack/skills/poteto-mode/playbooks/brand-new.md", |_| "### Brand new\n".into());
    let problems = drift(&tree);
    assert!(says(&problems, &["brand-new.md", "does not name"]), "{problems:?}");
}

#[test]
fn a_skill_the_router_names_but_the_copy_lacks_is_named() {
    let tree = Tree::load().with(ROUTER, |t| format!("{t}\nThen the **no-such-skill** skill.\n"));
    let problems = drift(&tree);
    assert!(says(&problems, &["`no-such-skill`"]), "{problems:?}");
}

#[test]
fn a_cursor_word_with_no_row_names_the_skills_that_use_it() {
    // moai.md 가 줄을 잃으면 그 낱말을 쓰는 스킬이 불린다.
    let tree = Tree::load().with(MOAI, |t| t.replace("agent-transcripts", "transcript-dir"));
    let problems = drift(&tree);
    assert!(says(&problems, &["agent-transcripts", "recall", "show-me-your-work"]), "{problems:?}");
    // upstream 이 새 Cursor 낱말을 스킬에 들이면 어느 어댑터에도 줄이 없다.
    let tree = Tree::load().with("pstack/skills/swarm/SKILL.md", |t| format!("{t}\nPass `grok-5` as the model.\n"));
    let problems = drift(&tree);
    assert!(says(&problems, &["neither", "grok-", "swarm"]), "{problems:?}");
}

#[test]
fn a_new_role_in_setup_pstack_is_named() {
    let tree = Tree::load().with(SETUP, |t| {
        t.replace(
            "swarm workers: claude-opus-5-5-high-fast\n",
            "swarm workers: claude-opus-5-5-high-fast\nnew role: claude-opus-5-5-high-fast\n",
        )
    });
    let problems = drift(&tree);
    assert!(says(&problems, &["`new role`", "## Models"]), "{problems:?}");
}

#[test]
fn a_new_row_in_claude_code_md_is_named() {
    let tree = Tree::load().with(CLAUDE, |t| format!("{t}\n| `NewCursorField` | Omit. |\n"));
    let problems = drift(&tree);
    assert!(says(&problems, &["`NewCursorField`", "INHERITED"]), "{problems:?}");
}

#[test]
fn a_section_claude_code_md_gains_is_named() {
    let tree = Tree::load().with(CLAUDE, |t| format!("{t}\n## Brand-new section\n"));
    let problems = drift(&tree);
    assert!(says(&problems, &["## Brand-new section"]), "{problems:?}");
}

#[test]
fn a_missing_adapter_is_named() {
    let problems = drift(&Tree::load().without(MOAI));
    assert!(says(&problems, &["moai.md", "missing"]), "{problems:?}");
}

#[test]
fn the_sections_follow_claude_code_md_and_add_moais() {
    let moai = Tree::load().text(MOAI).to_string();
    let heads = headings(&moai);
    for h in [
        "## Tools",
        "## Subagent fields",
        "## Models",
        "## setup-pstack",
        "## Paths",
        "## Cursor-only features",
        "## Tracker",
        "## Forge",
        "## Repository rules",
        "## Runtime",
        "## Divergences",
    ] {
        assert!(heads.contains(&h), "moai.md has no `{h}`");
    }
    assert!(moai.starts_with("# pstack in moai\n"));
}

#[test]
fn the_moai_text_names_the_lines_other_members_write() {
    // 8·9·10 이 이 글의 줄 이름을 그대로 쓴다 — 여기서 이름이 바뀌면 그쪽도 바뀌어야 한다.
    let moai = Tree::load().text(MOAI).to_string();
    for line in [
        "Playbook: <title>",
        "- [ ] <step>",
        "Decision: <phase> | <decision> | <why> | <evidence> | <result>",
        "Verified: <verdict> <head sha> patch-id <id>",
        "Decided alone:",
        "Read <pstack>/skills/poteto-mode/worker.md before anything else.",
        "Read <pstack>/agents/poteto-agent.md and act as it.",
        "Read <pstack>/docs/harness/moai.md.",
        "Skipped in moai: <step>. <reason>.",
    ] {
        assert!(moai.contains(line), "moai.md lost the line `{line}`");
    }
}

#[test]
fn pstack_show_moai_prints_the_overlay_file_byte_for_byte() {
    let want = std::fs::read(root().join("src/pstack/overlay/pstack/docs/harness/moai.md")).unwrap();
    let dir = std::env::temp_dir().join(format!(
        "moai-pstack-adapter-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let run = |args: &[&str]| {
        Command::new(BIN)
            .args(args)
            .current_dir(&dir)
            .env("MOAI_CONFIG", dir.join("no-such-config.toml"))
            .env("MOAI_LANG", "en")
            .env("NO_COLOR", "1")
            .output()
            .expect("moai 를 실행하지 못했다")
    };
    let show = run(&["pstack", "show", "moai"]);
    let ls = run(&["pstack", "ls", "pstack/docs/harness"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(show.status.success(), "{}", String::from_utf8_lossy(&show.stderr));
    assert_eq!(show.stdout, want, "`moai pstack show moai` differs from the overlay file");
    let ls = String::from_utf8_lossy(&ls.stdout).into_owned();
    assert!(ls.contains("pstack/docs/harness/moai.md") && ls.contains("overlay"), "{ls}");
}

#[test]
fn a_word_in_the_wrong_section_does_not_count() {
    // `/deslop` 이 Paths 에서 사라지면 다른 절에 같은 글자가 남아도 붉어진다.
    let tree = Tree::load()
        .with(MOAI, |t| t.replace("`/deslop`, `control-ui`, `control-cli` from", "the cursor-team-kit tools from"));
    let problems = drift(&tree);
    assert!(says(&problems, &["`## Paths`", "/deslop"]), "{problems:?}");
}

#[test]
fn losing_the_row_for_running_another_skill_is_named() {
    let tree = Tree::load().with(MOAI, |t| t.replace("Run another pstack skill", "Run a different pstack skill"));
    let problems = drift(&tree);
    assert!(says(&problems, &["Run another pstack skill", "`## Tools`"]), "{problems:?}");
    // claude-code.md 가 새 첫 칸을 갖는 일과는 따로, 이름만 부르는 줄이 실제로 있다.
    let t = Tree::load();
    let skills: BTreeSet<String> = t.files.keys().filter_map(|p| skill_of(p)).map(str::to_string).collect();
    assert!(names_bare_skill("Then run the **swarm** skill.", &skills, "arena"));
    assert!(!names_bare_skill("Then run [swarm](../swarm/SKILL.md) the **swarm** skill.", &skills, "arena"));
}

#[test]
fn a_cursor_word_in_a_team_kit_skill_is_read_too() {
    let tree = Tree::load().with("cursor-team-kit/skills/deslop/SKILL.md", |t| format!("{t}\nAsk with AskQuestion.\n"));
    let tree = tree.with(MOAI, |t| t.replace("`AskQuestion`", "`AskNothing`"));
    let problems = drift(&tree);
    assert!(says(&problems, &["AskQuestion", "deslop"]), "{problems:?}");
}

#[test]
fn a_row_moved_to_another_section_does_not_count() {
    // Bugbot 의 줄이 Cursor-only features 에서 지워져도 Divergences 의 같은 글자가 대신하지 못한다.
    let tree =
        Tree::load().with(MOAI, |t| t.replace("| Bugbot | With forge `github`", "| Bugbots | With forge `github`"));
    let problems = drift(&tree);
    assert!(says(&problems, &["`Bugbot`", "## Cursor-only features"]), "{problems:?}");
}
