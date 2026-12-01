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
    // 첫 칸을 견준다(moai-4jxv) — 줄 어디에든 `<역할>` 이 나오면 통과하던 것은 오른쪽 칸이나 글 속의 같은 글자에 속는다.
    let cells = first_cells(section(tree.text(MOAI), "## Models"));
    for role in roles {
        if !cells.contains(&format!("`{role}`").as_str()) {
            out.push(format!("moai.md `## Models` has no row for the role `{role}`, which setup-pstack step 5 writes"));
        }
    }
}

/// (Divergences 의 첫 칸, 그 글이 선 upstream 파일, 글). 파일을 대는 것은 같은 글이 다른 파일에 있어도 속지 않으려는 것이다.
const UNQUOTED_DIVERGENCES: &[(&str, &str, &str)] =
    &[
        ("Autopilot-stack, step 1", "pstack/skills/poteto-mode/playbooks/autopilot-stack.md", "do not merge"),
        (
            "Stop list for actions outside the repository",
            "pstack/skills/poteto-mode/worker.md",
            "Stop only for a deploy, deleted data, a force-push to a shared branch, or a message to someone outside the run",
        ),
        (
            "Stop list for actions outside the repository",
            "pstack/skills/poteto-mode/SKILL.md",
            "external actions (team chat, ticket updates, kicking off evals) proceed without asking",
        ),
    ];

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Divergences 의 pstack 칸(둘째 칸)이 upstream 글을 옮겨 인용한 것 — 따옴표 안의 글(moai-4jxv). 동기화로 원문이 바뀌면
/// 그 인용이 사본에 더는 없다는 붉음이 난다. 따옴표 없이 옮긴 것은 `UNQUOTED_DIVERGENCES` 가 맡는다.
fn check_quotes(tree: &Tree, out: &mut Vec<String>) {
    // 인용은 라우터의 플레이북에서 온 것만 센다 — 같은 글이 automations 나 팀 킷 스킬에 있어도 그 줄의 근거는 아니다(moai-4jxv).
    let upstream: String = tree
        .files
        .iter()
        .filter(|(p, _)| p.starts_with(PLAYBOOKS))
        .map(|(_, text)| squash(text))
        .collect::<Vec<_>>()
        .join("\n");
    let mut seen = BTreeSet::new();
    for row in section(tree.text(MOAI), "## Divergences").lines().filter_map(|l| l.strip_prefix("| ")) {
        let mut cells = row.split(" | ");
        let (Some(whereat), Some(theirs)) = (cells.next(), cells.next()) else { continue };
        seen.insert(whereat);
        for (i, quoted) in theirs.split('"').enumerate() {
            // 한 낱말(`"worktree"`)은 코드 값이지 옮겨 인용한 글이 아니다.
            if i % 2 == 1 && quoted.contains(' ') && !upstream.contains(&squash(quoted)) {
                out.push(format!(
                    "Divergences row `{whereat}` quotes \"{quoted}\" as pstack's words, which the pinned copy no longer has"
                ));
            }
        }
    }
    for (whereat, file, phrase) in UNQUOTED_DIVERGENCES {
        if !seen.contains(whereat) {
            out.push(format!("Divergences has no row `{whereat}`, which this test reads for `{phrase}`"));
        } else if !squash(tree.text(file)).contains(&squash(phrase)) {
            out.push(format!(
                "Divergences row `{whereat}` rests on `{phrase}` in `{file}`, which the pinned copy no longer has"
            ));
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
    check_quotes(tree, &mut out);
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

// ---- 글이 대는 명령 ---------------------------------------------------------------------------------------------------
//
// 어댑터와 계획 글이 `moai <명령>` 을 대면 그 명령이 이 바이너리에 있어야 한다(moai-usre.0n0). 명령이 이름을 바꾸거나
// 사라졌는데 글이 그대로면, 글을 읽은 에이전트가 없는 명령을 친다. 명령 뒤에 적힌 `--플래그` 와 `moai pstack show <이름>` 의
// 이름도 같은 까닭으로 본다.

const SPLIT_GUIDE: &str = "src/pstack/guide/split.md";
const PLAYBOOK: &str = "pstack/skills/poteto-mode/playbooks/multi-phase-plan.md";

fn is_command_word(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c == '-') && !w.starts_with('-') && !w.ends_with('-')
}

/// 글이 코드로 적은 `moai ...` 한 곳.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Span {
    /// 앞에서부터 소문자와 `-` 뿐인 낱말(`<id>`·`--json`·`'…'` 앞에서 끊긴다).
    chain: Vec<String>,
    /// 명령 뒤에 적힌 `--플래그`(따옴표 글 앞까지).
    flags: Vec<String>,
    /// 명령 뒤 첫 인자 — `pstack show docs/harness/moai.md` 처럼 낱말 꼴이 아닌 이름을 위해.
    arg: Option<String>,
}

fn starts_item(line: &str) -> bool {
    let t = line.trim_start();
    t.is_empty()
        || t.starts_with("- ")
        || t.starts_with("* ")
        || t.starts_with("| ")
        || t.starts_with('#')
        || t.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// 코드로 적힌 글의 조각들 — 한 줄 코드(`` `moai note` ``)와 울타리 안의 줄. 문장 속의 "moai changes" 는 명령이 아니다.
/// 줄바꿈으로 접힌 한 줄 코드가 읽히도록 같은 문단의 줄은 이어 붙인다.
fn code_segments(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut para = String::new();
    let mut fenced = false;
    let flush = |para: &mut String, out: &mut Vec<String>| {
        out.extend(para.split('`').skip(1).step_by(2).map(str::to_string));
        para.clear();
    };
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            flush(&mut para, &mut out);
            fenced = !fenced;
        } else if fenced {
            out.push(line.trim().to_string());
        } else {
            if starts_item(line) {
                flush(&mut para, &mut out);
            }
            para.push_str(line);
            para.push(' ');
        }
    }
    flush(&mut para, &mut out);
    out
}

fn parse_span(seg: &str) -> Option<Span> {
    let mut toks = seg.split_whitespace().peekable();
    // `MOAI_HERE=1 moai …` 처럼 환경 변수가 앞서는 꼴.
    while toks
        .next_if(|t| t.split_once('=').is_some_and(|(k, _)| k.chars().all(|c| c.is_ascii_uppercase() || c == '_')))
        .is_some()
    {}
    if toks.next()? != "moai" {
        return None;
    }
    // `moai -C "<root>" …` 처럼 전역 옵션이 앞서는 꼴.
    while let Some(t) = toks.next_if(|t| t.starts_with('-')) {
        if matches!(t, "-C" | "--dir" | "--user" | "--color") {
            toks.next();
        }
    }
    let mut chain = Vec::new();
    while let Some(w) = toks.next_if(|w| is_command_word(w)) {
        chain.push(w.to_string());
    }
    if chain.is_empty() {
        return None;
    }
    let (mut flags, mut arg) = (Vec::new(), None);
    let mut quote: Option<char> = None;
    for t in toks {
        // 따옴표 안의 글은 건너뛴다 — 닫는 따옴표가 든 낱말까지.
        if let Some(q) = quote {
            if t.ends_with(q) {
                quote = None;
            }
            continue;
        }
        if let Some(q) = t.chars().next().filter(|c| matches!(c, '\'' | '"')) {
            if !(t.len() > 1 && t.ends_with(q)) {
                quote = Some(q);
            }
            continue;
        }
        if let Some(f) = t.strip_prefix("--") {
            let f: String = f.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-').collect();
            if !f.is_empty() {
                flags.push(format!("--{f}"));
            }
        } else if arg.is_none() && !t.starts_with('<') && !t.starts_with('-') {
            arg = Some(t.to_string());
        }
    }
    Some(Span { chain, flags, arg })
}

fn spans(text: &str) -> BTreeSet<Span> {
    code_segments(text).iter().filter_map(|seg| parse_span(seg)).collect()
}

fn command_chains(text: &str) -> BTreeSet<Vec<String>> {
    spans(text).into_iter().map(|s| s.chain).collect()
}

/// 도움말의 `Commands:` 절이 대는 이름들.
fn listed_commands(help: &str) -> Vec<String> {
    help.lines()
        .skip_while(|l| l.trim_end() != "Commands:")
        .skip(1)
        .take_while(|l| !l.trim().is_empty())
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// 글이 댄 명령 가운데 도움말이 모르는 것, 그 명령에 없는 `--플래그`. `help` 는 `moai <낱말들> --help` 의 stdout 을 주고,
/// 0 으로 안 끝나면 `None`. 하위 명령은 부모의 `Commands:` 절에 있어야 한다 — 절에 없어도 `--help` 가 0 으로 끝나면
/// 별칭이다. 그 절이 없으면 뒤의 낱말은 인자다(`moai show moai`).
fn missing_commands(spans: &BTreeSet<Span>, help: &dyn Fn(&[String]) -> Option<String>) -> Vec<String> {
    let mut out = Vec::new();
    for span in spans {
        let chain = &span.chain;
        let mut deepest = 0; // 도움말이 있다고 확인한 가장 긴 앞부분
        let mut ok = true;
        for k in 1..=chain.len() {
            let Some(parent) = help(&chain[..k - 1]) else {
                out.push(format!(
                    "`moai {}` has no help, so `moai {}` cannot be checked",
                    chain[..k - 1].join(" "),
                    chain.join(" ")
                ));
                ok = false;
                break;
            };
            let subs = listed_commands(&parent);
            if subs.is_empty() {
                break; // 여기서부터는 인자다
            }
            if !subs.iter().any(|s| *s == chain[k - 1]) && help(&chain[..k]).is_none() {
                out.push(format!(
                    "`moai {}` is named, but `moai {}` has no command `{}`",
                    chain.join(" "),
                    chain[..k - 1].join(" "),
                    chain[k - 1]
                ));
                ok = false;
                break;
            }
            deepest = k;
        }
        if !ok {
            continue;
        }
        let text = help(&chain[..deepest]).unwrap_or_default();
        for flag in &span.flags {
            if !lists_flag(&text, flag) {
                out.push(format!(
                    "`moai {}` is named with `{flag}`, which its help does not list",
                    chain[..deepest].join(" ")
                ));
            }
        }
    }
    out
}

/// 도움말이 그 플래그를 낱말로 대는가 — `--from` 이 `--from-file` 에 속지 않는다.
fn lists_flag(help: &str, flag: &str) -> bool {
    help.match_indices(flag)
        .any(|(i, _)| !help[i + flag.len()..].chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '-'))
}

/// `moai pstack show <이름>` 에 글이 대는 이름 — `path` 는 디렉터리와 캐시에만 있는 파일도 받아 `show` 로 풀리지 않는다.
fn pstack_names(spans: &BTreeSet<Span>) -> BTreeSet<String> {
    spans
        .iter()
        .filter(|s| s.chain.len() >= 2 && s.chain[0] == "pstack" && s.chain[1] == "show")
        .filter_map(|s| s.chain.get(2).cloned().or_else(|| s.arg.clone()))
        .collect()
}

fn run_moai(args: &[String]) -> std::process::Output {
    Command::new(BIN)
        .args(args)
        .current_dir(root())
        .env("MOAI_CONFIG", root().join("no-such-config.toml"))
        .env("MOAI_LANG", "en")
        .env("NO_COLOR", "1")
        .env_remove("COLUMNS")
        .env_remove("MOAI_HERE")
        .env_remove("MOAI_ACTOR")
        .output()
        .expect("moai 를 실행하지 못했다")
}

/// `moai <args> --help` 의 stdout. 같은 앞부분은 한 번만 부른다.
fn moai_help(args: &[String]) -> Option<String> {
    static CACHE: std::sync::Mutex<BTreeMap<Vec<String>, Option<String>>> = std::sync::Mutex::new(BTreeMap::new());
    if let Some(hit) = CACHE.lock().unwrap().get(args) {
        return hit.clone();
    }
    let mut full = args.to_vec();
    full.push("--help".into());
    let out = run_moai(&full);
    let got = out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned());
    CACHE.lock().unwrap().insert(args.to_vec(), got.clone());
    got
}

#[test]
fn every_moai_command_the_texts_name_exists() {
    let tree = Tree::load();
    let split = std::fs::read_to_string(root().join(SPLIT_GUIDE)).unwrap();
    for (name, text) in [("moai.md", tree.text(MOAI).to_string()), ("split.md", split)] {
        let found = spans(&text);
        // 읽은 것이 실제로 있어야 한다 — 빈 목록이 통과하는 것을 막는다.
        assert!(found.len() >= 5, "{name}: read only {} commands", found.len());
        let missing = missing_commands(&found, &moai_help);
        assert!(missing.is_empty(), "{name} names commands or flags this binary lacks:\n{}", missing.join("\n"));
        // 이름을 받는 `pstack show` 는 그 이름이 품은 표에서 풀려야 한다 — 플레이북이 이름을 바꾸면 글이 가리키는 곳이 없어진다.
        for pname in pstack_names(&found) {
            let out = run_moai(&["pstack".into(), "show".into(), pname.clone()]);
            assert!(out.status.success(), "{name} names `moai pstack show {pname}`, which this binary cannot resolve");
        }
    }
    // 어댑터가 대는 명령 몇 개는 못박아 둔다 — 글이 그것을 안 대게 되면 이 시험이 읽는 곳이 어긋난 것이다.
    let chains = command_chains(tree.text(MOAI));
    for want in
        [vec!["split"], vec!["models"], vec!["note"], vec!["watch"], vec!["pstack", "path"], vec!["pstack", "show"]]
    {
        let want: Vec<String> = want.into_iter().map(str::to_string).collect();
        assert!(chains.contains(&want), "moai.md no longer names `moai {}`", want.join(" "));
    }
    // 글이 가리키는 플레이북 경로도 사본에 있어야 한다.
    assert!(tree.files.contains_key(PLAYBOOK), "{PLAYBOOK} is not in the copy");
}

#[test]
fn a_command_that_does_not_exist_is_named() {
    let text = "Run `moai no-such-command --json`, then:\n\n```\nmoai pstack no-such-sub <name>\nMOAI_HERE=1 moai -C \"<root>\" show --no-such-flag <id>\n```\n\nThen `moai pstack\nshow nope-name` and `moai note <id> 'x'`.\nThe moai changes nothing.\nAn alias works: `moai backlog ls`.\n";
    let found = spans(text);
    assert_eq!(found.len(), 6, "{found:#?}");
    let missing = missing_commands(&found, &moai_help);
    assert!(missing.iter().any(|m| m.contains("no-such-command")), "{missing:?}");
    assert!(missing.iter().any(|m| m.contains("pstack") && m.contains("no-such-sub")), "{missing:?}");
    assert!(missing.iter().any(|m| m.contains("--no-such-flag")), "{missing:?}");
    assert_eq!(missing.len(), 3, "{missing:?}"); // `backlog ls` is an alias and a wrapped span is read
    // 접힌 코드의 이름도 읽힌다.
    assert!(pstack_names(&found).contains("nope-name"), "{:?}", pstack_names(&found));
    let out = run_moai(&["pstack".into(), "show".into(), "nope-name".into()]);
    assert!(!out.status.success());
}

/// split.md 가 "Multi-phase plan step N" 으로 대는 걸음이 사본의 플레이북에 있다 — 동기화가 걸음을 세로 쪼개거나 합치면 글의 번호가
/// 엉뚱한 걸음을 가리킨다.
fn cited_steps(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for part in text.split("Multi-phase plan step").skip(1) {
        let head = part.split(')').next().unwrap_or("").split('\n').next().unwrap_or("");
        for w in head.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()) {
            if w.chars().all(|c| c.is_ascii_digit()) || w == "Reply" {
                out.insert(w.to_string());
            }
        }
    }
    out
}

/// 플레이북의 번호 걸음 수 — 걸음이 끼어들거나 쪼개져 번호가 밀리면 글이 대는 번호는 그대로 있어도 엉뚱한 걸음을 가리킨다.
fn step_count(playbook: &str) -> usize {
    (1..).take_while(|n| playbook.contains(&format!("\n{n}. "))).count()
}

fn steps_missing(split: &str, playbook: &str) -> Vec<String> {
    let cited = cited_steps(split);
    let top = cited.iter().filter_map(|n| n.parse::<usize>().ok()).max().unwrap_or(0);
    let mut out: Vec<String> = cited
        .into_iter()
        .filter(
            |n| if n == "Reply" { !playbook.contains("**Reply:**") } else { !playbook.contains(&format!("\n{n}. ")) },
        )
        .collect();
    if step_count(playbook) != top {
        out.push(format!("steps: the playbook has {}, split.md cites up to {top}", step_count(playbook)));
    }
    out
}

#[test]
fn the_steps_split_md_cites_are_in_the_playbook() {
    let tree = Tree::load();
    let split = std::fs::read_to_string(root().join(SPLIT_GUIDE)).unwrap();
    let cited = cited_steps(&split);
    for n in ["1", "2", "3", "4", "5", "Reply"] {
        assert!(cited.contains(n), "split.md no longer cites step {n} of the playbook");
    }
    let missing = steps_missing(&split, tree.text(PLAYBOOK));
    assert!(missing.is_empty(), "split.md cites steps the pinned playbook lacks: {missing:?}");
    // 사본이 걸음을 잃으면 붉다.
    let cut = tree.text(PLAYBOOK).replace("\n5. ", "\n5) ").replace("**Reply:**", "Reply:");
    let missing = steps_missing(&split, &cut);
    assert!(missing.iter().any(|m| m == "5") && missing.iter().any(|m| m == "Reply"), "{missing:?}");
    // 걸음이 끼어들어 번호가 밀려도 붉다.
    let more = tree.text(PLAYBOOK).replace("\n5. ", "\n5. A new step.\n6. ");
    let missing = steps_missing(&split, &more);
    assert!(missing.iter().any(|m| m.starts_with("steps:")), "{missing:?}");
}

#[test]
fn a_role_found_only_outside_the_first_cell_does_not_count() {
    // 역할 이름이 오른쪽 칸에만 나와도 줄이 선 것이 아니다 — 첫 칸을 견준다(moai-4jxv).
    let tree = Tree::load().with(MOAI, |t| t.replace("| `bug-fix` | The same as", "| `bugs` | The same as `bug-fix`:"));
    let problems = drift(&tree);
    assert!(says(&problems, &["`bug-fix`", "## Models"]), "{problems:?}");
}

#[test]
fn a_phrase_divergences_quotes_but_upstream_lost_is_named() {
    let tree = Tree::load()
        .with("pstack/skills/poteto-mode/playbooks/autopilot-full.md", |t| t.replace("never stacked", "kept apart"));
    let problems = drift(&tree);
    assert!(says(&problems, &["Autopilot-full, step 3", "never stacked"]), "{problems:?}");
    let tree = Tree::load()
        .with("pstack/skills/poteto-mode/playbooks/autopilot-stack.md", |t| t.replace("do not merge", "leave it open"));
    let problems = drift(&tree);
    assert!(says(&problems, &["Autopilot-stack, step 1", "do not merge"]), "{problems:?}");
    let tree = Tree::load().with("pstack/skills/poteto-mode/playbooks/opening-a-pr.md", |t| {
        t.replace("Rebase into small, landable commits", "Squash")
    });
    let problems = drift(&tree);
    assert!(says(&problems, &["Opening a PR", "Rebase into small, landable commits"]), "{problems:?}");
    // 그 줄이 Divergences 에서 지워져도 붉다 — 시험이 읽을 줄이 없어진 것이다.
    let tree = Tree::load().with(MOAI, |t| t.replace("| Autopilot-stack, step 1 |", "| Autopilot-stack, step one |"));
    let problems = drift(&tree);
    assert!(says(&problems, &["no row `Autopilot-stack, step 1`"]), "{problems:?}");
}
