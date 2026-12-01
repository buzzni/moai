//! `.claude/` 에 플러그인을 심고 `claude` 에 등록한다. 심은 것을 보이고 걷어낸다.
//!
//! **지우지 않는다.** 심은 것을 고칠 때도 덮어쓰기만 한다 — 돌고 있는 세션이
//! 물고 있는 훅 파일을 지우면 그 세션의 도구 호출이 전부 막힌다. 실제로 한 번
//! 그렇게 잠겼고, 껍데기를 만들 도구조차 그 훅에 막혀 세션을 다시 여는 것
//! 말고는 길이 없었다. **밖에서 심은 것을 안에서 걷어내지 않는다** — 걷어낼
//! 때도 `claude` 의 등록만 걷고 파일은 남긴다. moai 가 제 손으로 고치는 사람의
//! 설정은 옛 판이 커밋된 설정에 적은 선언을 걷는 [`Undeclare`] 하나다.
//!
//! **하나뿐인 예외는 이 판이 더는 안 심는 스킬 디렉터리다**([`leftovers`], moai-six5.1xz). `install` 이 제 트리를
//! 다시 심을 때, 옛 판이 같은 트리에 심었고 moai 가 심은 꼴 그대로인 것만 걷는다 — 훅 파일이 아니라 세션이 물고
//! 있지 않고, 남겨 두면 에이전트가 걷힌 명령을 배운다. 사람의 파일이 하나라도 든 디렉터리는 그대로 두고 한 줄로 댄다.
//!
//! `claude` 를 못 찾아도 파일은 심는다. 등록만 사람이 한 줄 치면 된다 —
//! 절반을 해 놓고 아무 말 없이 실패하는 것이 제일 나쁘다.

use super::{Ctx, Fail, R};
use crate::cli::{Agent, Scope};
use crate::i18n::{fill, say};
use crate::skill;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 세 명령이 같이 보는 자리.
struct Place {
    root: PathBuf,
    dir: PathBuf,
    market: String,
    prefix: String,
    exe: String,
    /// PATH 에서 찾아지는 `moai` — 훅이 이름으로 적혔을 때 실제로 불리는 것.
    on_path: Option<PathBuf>,
    files: Vec<(PathBuf, String)>,
    /// 심을 수 있는 스킬의 글 전부 — 두 트리가 이 한 벌에서 저마다 고른다([`skill::picked`]). 부르는 자리마다
    /// [`skill::skills`] 를 다시 지으면 `guide` 의 글 넷을 명령 한 번에 몇 벌씩 짓는다.
    all: Vec<skill::Skill>,
    /// `files` 를 지은 스킬의 `all` 속 자리 — `status` 가 훅이 부르는 다른 실행 파일로 같은 트리를 다시 지을 때 고른 것을
    /// 다시 고르지 않는다. 자리로 드는 것은 `all` 을 빌린 참조를 같은 구조체에 둘 수 없어서다.
    selected: Vec<usize>,
    /// Claude 의 트리에 심는 선택 스킬 이름 — `all` 에서 고른 스킬로(moai-3r7l), `files` 가 그것으로
    /// 지어진다. 심을 선택 스킬은 지금 그 트리에 심긴 것에 고른 것을 더하고 뺀 것이다([`Pick::kept`]).
    optional: Vec<&'static str>,
    /// 걷으라고 했지만 사람의 파일이 들어 그대로 심는 Claude 의 트리의 선택 스킬([`Pick::kept`]).
    held: Vec<Held>,
    /// 커밋된 매니페스트(`plugin.json`)를 읽었는가 — `status` 의 `written` 이다. 철자를 잇는 읽기([`kept`])와 같은
    /// 읽기라, 심는 길([`write_committed`])이 거절하는 자리(체크아웃 밖을 가리키는 링크, 보통 파일이 아닌 것)를 심겼다고
    /// 하지 않는다.
    written: bool,
}

/// `install --with`·`--without` 으로 고른 선택 스킬(moai-3r7l.5ja) — `uninstall --only` 와 `init --with` 도 이것으로
/// 건넨다. 둘 다 비면 맨 `install` 이다: 지금 심긴 것만 다시 심는다([`skill::kept`]).
#[derive(Default)]
pub struct Pick {
    pub with: Vec<String>,
    pub without: Vec<String>,
}

impl Pick {
    /// 이번에 심을 선택 스킬과, 걷으라고 했지만 못 걷어 그대로 심는 것([`Held`]) — 스킬 자리 `skills` 에 지금 심긴
    /// 것([`optional_in`])에서 센다.
    ///
    /// **못 걷는 걷기는 안 걷은 것이다**(2026-10-10 사용자 결정, 리뷰 moai-3r7l.4qq) — `--without`(`uninstall --only`)으로
    /// 뺀 스킬의 디렉터리에 사람의 파일이 들면 moai 는 그것을 안 지우고([`ours`]), 그 안의 moai 의 `SKILL.md` 도 남아
    /// Claude 는 그 스킬을 그대로 읽는다. 그것을 심는 셈에서 빼던 판은 `plugin.json` 을 그것 없이 써 `skill status` 가
    /// 낡았다고 했고, `--json` 의 `planted` 는 `[]`, 사람의 줄은 "안 심겼다" 였으며, 다음 맨 `install` 이 도로 심었다.
    /// 그래서 **트리를 짓기 전에** 재어 심는 셈에 남기고, 옮길 파일은 한 줄로 댄다.
    fn kept(&self, skills: &Path, root: &Path, ruled: &[&'static str]) -> (Vec<&'static str>, Vec<Held>) {
        let (mut with, without) = self.names();
        // 저장소의 규칙이 심으라는 스킬([`ruled`]) — `--with` 와 같은 길을 타고, `--without` 이 이긴다.
        with.extend(ruled);
        let planted = optional_in(skills, root);
        let held: Vec<Held> =
            planted.iter().filter(|p| without.contains(p)).filter_map(|name| Held::of(skills, name, root)).collect();
        let without: Vec<&str> = without.into_iter().filter(|w| !held.iter().any(|h| h.name == *w)).collect();
        (skill::kept(&planted, &with, &without), held)
    }

    fn names(&self) -> (Vec<&str>, Vec<&str>) {
        (self.with.iter().map(String::as_str).collect(), self.without.iter().map(String::as_str).collect())
    }

    /// 고른 이름이 서는가 — **무엇을 읽거나 쓰기 전에** 잰다. 늘 심는 이름·모르는 이름·`--with` 와 `--without` 에 함께
    /// 든 이름은 거절하고, 거절문이 고를 수 있는 이름을 댄다.
    /// `init --with` 의 이름은 [`Pick::check`] 와 같되, 규칙이 심는 진입 스킬([`skill::ENTRY`])은 거절한다 — init 은 `--with` 를
    /// [`skill::OPTIONAL`] 의 칸에만 건네 그 이름이 말없이 버려진다(리뷰 moai-usre.svc.bvp). 심는 길은 `[split] rule` 과
    /// `skill install --with` 다.
    pub(crate) fn check_boxes(&self, lang: crate::i18n::Lang) -> R<()> {
        self.check(lang)?;
        let Some(name) = self.with.iter().find(|w| w.as_str() == skill::ENTRY) else { return Ok(()) };
        let names = skill::OPTIONAL.iter().map(|o| o.name).collect::<Vec<_>>().join(", ");
        let said = fill(say(lang, "skill.pick_unknown"), &[("name", &crate::text::one_line(name)), ("names", &names)]);
        Err(Fail::coded(said, crate::fail::code::BAD_INPUT))
    }

    pub(crate) fn check(&self, lang: crate::i18n::Lang) -> R<()> {
        let (with, without) = self.names();
        let Some(why) = skill::misnamed(&with, &without) else { return Ok(()) };
        let names = skill::optional_names().collect::<Vec<_>>().join(", ");
        let (text, name) = match why {
            skill::Misnamed::Core(n) => (say(lang, "skill.pick_core"), n),
            skill::Misnamed::Unknown(n) => (say(lang, "skill.pick_unknown"), n),
            skill::Misnamed::Both(n) => (say(lang, "skill.pick_both"), n),
        };
        let said = fill(text, &[("name", &crate::text::one_line(name)), ("names", &names)]);
        Err(Fail::coded(said, crate::fail::code::BAD_INPUT))
    }
}

/// 이 저장소의 규칙이 심으라고 이르는 스킬(moai-usre.svc) — `[split] rule` 이 `pstack` 으로 풀리면 진입 스킬이다. 규칙은 저장소마다
/// 풀고(저장소가 권하고 사용자가 이긴다) 탈은 안 댄다([`super::split::rule`]). 기본 규칙에서는 비어 출력이 그대로다.
fn ruled(ctx: &Ctx, repo: &crate::store::Repo) -> Vec<&'static str> {
    match super::split::rule(ctx, repo) {
        crate::user_config::SplitRule::Pstack => vec![skill::ENTRY],
        crate::user_config::SplitRule::Default => Vec::new(),
    }
}

fn place(ctx: &Ctx, pick: &Pick, plant_ruled: bool) -> R<Place> {
    let repo = super::open_repo(ctx)?;
    let ruled = if plant_ruled { ruled(ctx, &repo) } else { Vec::new() };
    // **선 체크아웃에 심는다**(리뷰 moai-71ht.jlh) — 트래커만 루트로 옮겨 간다(`Repo::here`).
    // `repo.root` 로 심던 판은 워크트리에서 친 `skill install` 이 루트의 `.claude/` 를 고쳐,
    // 이 가지에서 고친 훅은 이 가지에서 한 번도 안 돌고 남의 체크아웃만 더럽혔다.
    let root = repo.here().to_path_buf();
    let current = std::env::current_exe().map_err(|e| Fail::new(e.to_string()))?;
    // **푼 자리는 여기서 한 번 짓는다**(리뷰 moai-gu5m.ke0) — 부른 철자를 믿을지([`invoked`])와 PATH 의
    // `moai` 가 이 파일인지([`skill::exe_name`])를 같은 값으로 가른다. `which` 도 푼 자리를 내니, 둘을
    // 글자로 견주면 자리로 견준 것이다. `skill` 은 글만 짓는 모듈이라 파일 시스템을 거기서 안 본다.
    let resolved = crate::path::real(&current);
    let on_path = which("moai");
    let dir = root.join(skill::DIR);
    // 커밋된 매니페스트다([`read_committed`]) — 못 읽으면 처음 심는 것처럼 부른 철자다.
    let planted = read_committed(&dir.join(".claude-plugin/plugin.json"), &root).ok();
    let spelling = kept(planted.as_deref(), &resolved).unwrap_or_else(|| invoked(current, &resolved));
    let exe = skill::exe_name(&spelling, &resolved, on_path.as_deref());
    let prefix = repo.config.prefix.clone();
    // **누구인지 묻지 않는다.** 심는 것은 이력이 남는 일이 아니라 설정이다.
    let all = skill::skills();
    let (kept, held) = pick.kept(&dir.join("skills"), &root, &ruled);
    let skills = skill::picked(&all, &kept);
    let files = skill::tree(&prefix, &root, &exe, skills.iter().copied());
    let optional = optional_of(&skills);
    let selected = all
        .iter()
        .enumerate()
        .filter_map(|(i, skill)| skills.iter().any(|s| std::ptr::eq(*s, skill)).then_some(i))
        .collect();
    Ok(Place {
        dir,
        market: skill::market(&prefix, &root),
        written: planted.is_some(),
        root,
        prefix,
        exe,
        on_path,
        files,
        all,
        selected,
        optional,
        held,
    })
}

/// 이 체크아웃에 이미 심긴 훅의 철자 — **같은 파일이면 그것을 잇는다**(사용자 결정 2026-10-03, 리뷰
/// moai-gu5m.ke0 3번).
///
/// 부른 철자만 따르면 같은 파일을 다른 철자로 불러 심을 때마다(`/tmp/cargo-target/…` 를 바로, 루트에
/// 건 `./moai` 링크로) 커밋된 `plugin.json` 의 철자가 바뀌어 diff 가 다시 났다. 판도 철자를 따라 바뀌는데
/// `status` 는 같은 파일이라 아무 말을 안 하니, 그 diff 는 예고 없이 섰다. 다른 파일이거나 처음 심을 때만
/// [`invoked`] 의 부른 철자다.
///
/// 심긴 철자도 [`skill::spelled`] 를 지난다 — 훅 한 줄에 못 적는 철자, 프로세스마다 다른 자리, 상대
/// 철자는 잇지 않는다.
fn kept(planted: Option<&str>, resolved: &Path) -> Option<PathBuf> {
    let hooked = skill::hook_exe(planted?)?;
    skill::spelled(Some(Path::new(&hooked)), None).filter(|p| crate::path::real(p) == resolved)
}

/// 훅에 적을 이 실행 파일의 철자 — **부른 철자다**(moai-gu5m, 사용자 결정 2026-10-03).
///
/// `current_exe` 는 리눅스에서 `/proc/self/exe` 라 링크가 다 풀린 값이다. `target/` 이
/// `/tmp/cargo-target/<이름>` 으로 가는 링크인 체크아웃에서(moai-c5xo) 그 값을 적으면, 루트에서 친
/// `skill install` 이 커밋된 `plugin.json` 을 `/tmp/…` 로 바꿔 작업 트리에 diff 가 남고, 훅 철자를
/// 글자로 견주는 `skill status` 는 같은 바이너리를 "훅이 부르는 것과 다르다" 고 했다.
///
/// **`argv[0]` 은 같은 파일일 때만 믿는다** — 그 값은 부른 쪽 마음대로라 제 자리를 대지 못한다.
/// [`skill::spelled`] 가 낸 철자가 푼 자리에서 `current_exe` 의 자리(`resolved`)와 갈리면 `current_exe` 를
/// 그대로 쓴다.
///
/// **상대 철자는 명령을 친 자리에 붙인다**([`crate::store::invoked_dir`], 리뷰 moai-gu5m.ke0) — 커널은 그
/// 철자를 `-C` 가 옮기기 전의 자리에서 찾았다. `main` 이 `-C` 를 따른 뒤의 자리에 붙이던 판은 없는 자리를
/// 짚어 늘 푼 철자로 떨어졌다 — 규약이 권하는 `moai -C <dir>` 꼴에서 `/tmp/…` 가 그대로 돌아왔다. 그 자리는
/// getcwd 라 링크가 풀려 있다 — 안 푸는 것은 `argv[0]` 이 적은 조각이다.
fn invoked(current: PathBuf, resolved: &Path) -> PathBuf {
    let argv0 = std::env::args_os().next().map(PathBuf::from);
    let cwd = crate::store::invoked_dir();
    match skill::spelled(argv0.as_deref(), cwd.as_deref()) {
        Some(spelled) if crate::path::real(&spelled) == resolved => spelled,
        _ => current,
    }
}

/// 고른 에이전트를 심을 자리로 푼 것(moai-xs2h.ylx).
struct Chosen {
    /// Claude 의 플러그인을 심고 `claude` 에 등록하는가.
    claude: bool,
    /// [`skill::AGENTS_DIR`] 를 읽으려고 고른 에이전트 — 비면 그 자리를 안 심는다.
    shared: Vec<&'static str>,
    /// `auto` 가 PATH 에서 찾은 에이전트. `auto` 를 안 줬으면 `None` 이다.
    found: Option<Vec<&'static str>>,
}

/// `auto` 가 PATH 에서 찾는 것 — 에이전트와 그 실행 파일(사용자 결정 2026-10-04). Antigravity 의 CLI 는 `agy` 다.
/// 훅 한 줄과 `status` 가 이미 쓰는 [`which`] 로 묻는다 — 저장소의 표식(`.codex/` 등)은 새 저장소에 없어, 그것으로
/// 고르면 Codex 를 쓰는 사람이 처음 부를 때 아무것도 못 받는다.
const ON_PATH: [(Agent, &str); 3] = [(Agent::Claude, "claude"), (Agent::Codex, "codex"), (Agent::Antigravity, "agy")];

impl Chosen {
    /// **안 주면 `claude` 하나다**(사용자 결정 2026-10-04) — 지금 부르는 사람에게는 아무것도 안 바뀐다. `auto` 가
    /// 아무것도 못 찾아도 `claude` 다. 되풀이한 값은 하나로 접힌다.
    fn of(agents: &[Agent]) -> Chosen {
        let found: Option<Vec<Agent>> = agents
            .contains(&Agent::Auto)
            .then(|| ON_PATH.iter().filter(|(_, bin)| which(bin).is_some()).map(|(a, _)| *a).collect());
        let mut picked: Vec<Agent> = agents.iter().copied().filter(|a| *a != Agent::Auto).collect();
        picked.extend(found.iter().flatten());
        if picked.is_empty() {
            picked.push(Agent::Claude);
        }
        let named = |all: &[Agent]| -> Vec<&'static str> {
            [Agent::Claude, Agent::Codex, Agent::Antigravity]
                .into_iter()
                .filter(|a| all.contains(a))
                .map(Agent::as_str)
                .collect()
        };
        Chosen {
            claude: picked.contains(&Agent::Claude),
            shared: named(&picked).into_iter().filter(|a| *a != Agent::Claude.as_str()).collect(),
            found: found.as_deref().map(named),
        }
    }

    /// `--json` 의 `agents` — 고른 것 전부, 늘 같은 차례로.
    fn names(&self) -> Vec<&'static str> {
        self.claude.then_some(Agent::Claude.as_str()).into_iter().chain(self.shared.iter().copied()).collect()
    }

    /// `auto` 가 무엇을 찾았는지 한 줄 — `auto` 를 안 줬으면 없다. 고른 까닭이 화면에 없으면, PATH 가 다른 기계에서
    /// 같은 명령이 다른 것을 심는 것이 설명되지 않는다. `install` 과 `uninstall` 이 같은 줄을 내므로 "심는다" 를
    /// 말하지 않는다 — 걷는 자리에서 "claude 로 심는다" 가 섰다.
    fn found_line(&self, lang: crate::i18n::Lang) -> Option<String> {
        self.found.as_ref().map(|found| match found.is_empty() {
            true => say(lang, "skill.auto_none").to_string(),
            false => fill(say(lang, "skill.auto_found"), &[("agents", &found.join(", "))]),
        })
    }
}

/// 트리를 그 자리에 쓴다. **덮어쓰기만 한다**(이 모듈 머리). 커밋된 트리 셋 — [`skill::AGENTS_DIR`]·Claude 의
/// 플러그인([`skill::DIR`], moai-ml0d.izy)·두 에이전트의 훅 파일([`HookFile`]) — 이 모두 이 하나로 쓴다. 읽는
/// 짝은 [`read_committed`] 다. 임시 파일을 갈아끼우니([`crate::store::write_staged`]) 쓰려고 열지 않아 그 자리에 선
/// FIFO 앞에서 멈추지 않고(보통 파일이 아닌 자리는 그 자리를 대며 거절한다), 링크는 체크아웃 안을 가리킬 때만 따라간다.
/// 갈아끼우는 `rename` 은 그 이름이 비는 틈을 안 남겨, 지우지 않는다는 이 모듈의 약속도 그대로다.
///
/// **트리를 다 잰 뒤에 첫 파일을 쓴다**([`measure`], moai-dj4j.ug2). 파일마다 쓰는 그때 재던 판은 트리가
/// `skills/**` 를 `plugin.json` 앞에 두어, 매니페스트가 거절되면 새 스킬 글이 옛 매니페스트 밑에 선 채 거절문은
/// "nothing is written" 이라 했다(리뷰 moai-ml0d.que 8번 — 다섯 파일이 바뀌었다). `install` 이 고른 트리를 미리 다 재도
/// 여기서 한 번 더 잰다 — 앞 트리를 쓴 것이 뒤 트리의 자리를 바꿀 수 있다(커밋된 링크가 한 트리에서 다른 트리로 가면).
///
/// **임시 파일은 `.moai/` 에 먼저 짓는다**(moai-dj4j.rs4) — 대상 곁에 지으면 `open_tmp` 와 `rename` 사이에서 죽은
/// 쓰기가 `SKILL.md.tmp.<pid>.<n>` 을 `.claude/moai-plugin/**`·`.agents/skills/**`·`.codex/` 에 남겼고, 무시하는 줄도
/// 치우는 자도 없어 `git add -A` 가 그것을 담았다(리뷰 moai-ml0d.que 9번). 옛 선언을 걷는 커밋된 설정([`Undeclare`])도
/// 같은 쓰는 자를 지난다.
fn write_committed(dir: &Path, files: &[(PathBuf, String)], root: &Path) -> R<()> {
    measure(dir, files, root)?;
    for (path, body) in files {
        let at = dir.join(path);
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Fail::new(format!("{}: {e}", parent.display())))?;
        }
        crate::store::write_staged(&at, body.as_bytes(), root)?;
    }
    Ok(())
}

/// 트리의 자리를 다 잰다 — **아무것도 안 쓰고 안 짓는다**(moai-dj4j.ug2). [`write_committed`] 가 거절할 자리를 여기서
/// 먼저 만난다: 체크아웃 밖이나 `.git` 에 닿는 디렉터리, 지을 수 없는 디렉터리([`unbuildable`]), 그리고 파일마다
/// [`crate::store::measure_inside`] 가 거절하는 자리(밖을 가리키는 링크, 보통 파일이 아닌 것, 락). `install` 은 고른 트리를
/// 다 이것으로 잰 뒤에 첫 파일을 쓰고, `--dry-run` 도 같은 자로 재 진짜 실행이 거절할 트리를 약속하지 않는다. 디스크가
/// 차거나 권한이 없어 실패하는 쓰기는 여기서 못 본다 — 그것은 쓰는 그때 멈춘다.
///
/// **디렉터리를 짓기 전에 잰다**(리뷰 moai-xs2h.dir) — `create_dir_all` 은 가운데 링크를 그대로 따라가, 받은
/// 저장소가 커밋한 `.agents -> <밖>` 하나로 체크아웃 밖에 `skills/moai/references/` 를 지은 뒤에야
/// `write_atomic_inside` 가 파일을 거절했다. 파일만 막고 디렉터리는 밖에 남기면 "체크아웃 안에서만 링크를 따른다"
/// (moai-4oab) 가 반쪽이다.
fn measure(dir: &Path, files: &[(PathBuf, String)], root: &Path) -> R<()> {
    for (path, _) in files {
        let at = dir.join(path);
        if let Some(parent) = at.parent() {
            if let Some(landed) = outside(parent, root) {
                return Err(Fail::new(format!(
                    "{} points at {}, outside {} — nothing is written there. A directory the repository holds is \
                     followed only inside it: replace the link with a directory",
                    parent.display(),
                    crate::text::one_line(&landed.display().to_string()),
                    root.display()
                )));
            }
            if let Some(stuck) = unbuildable(parent) {
                return Err(Fail::new(format!(
                    "{} is not a directory, and {} goes under it — nothing is written. Move it aside, or replace it \
                     with a directory",
                    stuck.display(),
                    at.display()
                )));
            }
        }
        crate::store::measure_inside(&at, root)?;
    }
    Ok(())
}

/// `create_dir_all(dir)` 이 멈출 자리 — `dir` 과 그 조상 가운데 **있는 가장 깊은 것**이 디렉터리가 아니면(보통 파일,
/// FIFO, 끊긴 링크, 고리, 파일을 가리키는 링크) 그 자리다(리뷰 moai-dj4j.n9y). 재지 않던 판은 [`outside`] 와
/// [`crate::store::measure_inside`] 를 다 지나, 앞 트리와 앞 파일을 쓴 뒤에 `File exists` 로 멈췄고 연습은 0 으로 끝났다
/// — 끊긴 링크는 받은 사람의 기계에 없는 자리를 가리키는 커밋된 링크(`-> /home/<남>/…`)가 흔한 꼴이고, [`outside`] 는
/// 그 링크를 못 풀어 안으로 읽는다. 있는지는 링크를 안 따라 재고(끊긴 링크도 서 있다), 디렉터리인지는 따라 잰다 — 안의
/// 디렉터리를 가리키는 링크 밑에는 지을 수 있다. 권한으로 못 짓는 자리는 못 본다 — 그것은 쓰는 그때 멈춘다.
fn unbuildable(dir: &Path) -> Option<&Path> {
    dir.ancestors().find(|a| std::fs::symlink_metadata(a).is_ok()).filter(|a| !a.is_dir())
}

/// `dir` 이 링크를 다 푼 뒤 체크아웃 `root` 밖이나 그 `.git/` 안에 닿으면 그 자리 — 안이면 `None` 이다. 아직 없는
/// 조각은 있는 조상까지 풀고 붙인다([`crate::path::real_prefix`]) — 짓기 전의 자리를 재는 것이라 끝이 없어도 된다.
fn outside(dir: &Path, root: &Path) -> Option<PathBuf> {
    let landed = crate::path::real_prefix(&crate::path::lexical(dir));
    match landed.strip_prefix(crate::path::real(root)) {
        Ok(rest) if !crate::held::into_git(rest) => None,
        _ => Some(landed),
    }
}

/// 스킬을 고른 에이전트들에 심는다(moai-xs2h.ylx). Codex·Antigravity 는 [`skill::AGENTS_DIR`] 에 파일을 쓰는 것으로
/// 끝난다 — 등록이 없다. Claude 는 지금까지와 같다([`claude_install`]).
///
/// **`--scope` 는 Claude 의 등록 범위다.** Claude 를 안 고르고 준 범위는 아무것도 안 바꾸니 한 줄로 그렇게 말한다 —
/// 안 말하면 `--scope user` 로 모든 저장소에 심었다고 믿는다. 막지는 않는다.
///
/// **선택 스킬은 `pick` 이 고른다**(moai-3r7l.5ja) — 트리마다 (지금 심긴 것 ∪ `--with`) − `--without` 을 심는다. 뺀 것은
/// 이 판이 안 심는 다른 스킬처럼 [`leftovers`] 가 걷는다 — moai 의 파일만 든 디렉터리만이다. 고른 이름은 무엇을 읽기
/// 전에 잰다([`Pick::check`]).
pub fn install(ctx: &Ctx, scope: Option<Scope>, agents: &[Agent], pick: &Pick, dry_run: bool) -> R<Vec<String>> {
    plant_trees(ctx, scope, false, agents, pick, dry_run)
}

/// Claude 의 등록을 어떻게 맞추는가 — `install` 은 그 범위에 등록하고, `uninstall --only` 는 이미 선 등록만 새 판으로
/// 올린다([`refresh`], moai-3r7l.xr1).
#[derive(Clone, Copy)]
enum Reg<'a> {
    At(&'a str),
    Refresh,
}

/// [`install`] 과 `uninstall --only` 의 몸통 — 트리를 다 재고, 쓰고, 걷고, Claude 의 등록을 `refresh` 에 따라 맞춘다.
/// 두 명령이 이 하나를 지나 `--only` 가 `install --without` 과 같은 길이 된다.
fn plant_trees(
    ctx: &Ctx,
    scope: Option<Scope>,
    refresh: bool,
    agents: &[Agent],
    pick: &Pick,
    dry_run: bool,
) -> R<Vec<String>> {
    pick.check(ctx.lang())?;
    let chosen = Chosen::of(agents);
    let place = place(ctx, pick, !refresh)?;
    let root = place.root.clone();
    // 선택 스킬은 **트리마다** 그 트리에 지금 심긴 것으로 잰다(moai-3r7l) — Claude 의 트리에 심긴 것이 `.agents` 에 서는
    // 까닭이 아니다. 지금 선택 스킬은 다 Claude 에만 서지만, 아닌 것이 오면 같은 셈으로 선다.
    let shared_dir = root.join(skill::AGENTS_DIR);
    let (shared_kept, shared_held) = match chosen.shared.is_empty() {
        true => (Vec::new(), Vec::new()),
        false => pick.kept(&shared_dir, &root, &[]),
    };
    let shared_skills = skill::picked(&place.all, &shared_kept);
    // `.agents` 에 이번 실행 뒤 심겨 있을 선택 스킬 — 그 트리가 심는 것만이다. `shared_kept` 는 `--with` 와 그 자리의 머리를
    // 들어 Claude 에만 서는 스킬까지 든다: 그것을 `agents_optional.planted` 로 내던 판은 `.agents` 에 없는 `moai-tmux` 를
    // 심었다고 했고, 같은 이름을 `removed` 에도 냈다(리뷰 moai-3r7l).
    let shared_optional: Vec<&'static str> =
        shared_skills.iter().filter(|s| !s.claude_only && skill::is_optional(s.name)).map(|s| s.name).collect();
    // 그 트리가 심는 것만 붙든다 — Claude 에만 서는 스킬은 `.agents` 의 트리가 애초에 안 심는다.
    let shared_held: Vec<Held> = shared_held.into_iter().filter(|h| shared_optional.contains(&h.name)).collect();
    // **`uninstall --only` 은 걷는 명령이다**(리뷰 moai-3r7l) — 심긴 트리만 다시 심고, 없던 트리와 훅 파일은 새로 안 짓는다.
    // 다 심던 판은 아무것도 안 심긴 저장소에서 플러그인 한 벌을, `--agent codex` 면 `.agents/skills` 와 `.codex/hooks.json`
    // 까지 지었다. Claude 의 트리는 커밋된 매니페스트를 읽었을 때(`written`) 심긴 것이다.
    let shared = (!chosen.shared.is_empty())
        .then(|| skill::agents_tree(shared_skills.iter().copied()))
        .filter(|files| !refresh || files.iter().any(|(p, _)| std::fs::symlink_metadata(shared_dir.join(p)).is_ok()))
        .map(|files| (shared_dir.clone(), files));
    let claude = chosen.claude && (!refresh || place.written);
    // 걷는 명령이 건너뛴 트리 — 사람의 줄이 "moai 의 것이 없다" 로 댄다.
    let skipped: Vec<PathBuf> = [
        (refresh && !chosen.shared.is_empty() && shared.is_none()).then(|| shared_dir.clone()),
        (chosen.claude && !claude).then(|| place.dir.clone()),
    ]
    .into_iter()
    .flatten()
    .collect();
    // 남의 훅 파일은 안 쓰고 한 줄로 댄다([`HookFile`]) — 쓸 것은 없거나 moai 의 것인 파일뿐이다. 걷는 명령은 훅 파일을
    // 안 쓴다.
    let mut hooks: Vec<(HookFile, HookState)> = HookFile::chosen(&root, &place.exe, &chosen)
        .into_iter()
        .filter(|_| !refresh)
        .map(|h| {
            let state = h.state(&root);
            (h, state)
        })
        .collect();
    let due: Vec<(PathBuf, String)> =
        hooks.iter().filter(|(_, state)| state.due()).map(|(h, _)| h.file(&root)).collect();
    // **고른 트리를 다 잰 뒤에 첫 파일을 쓴다**(moai-dj4j.ug2, 리뷰 moai-ml0d.que 6·7번). `.agents`·훅 파일을 쓰고 나서
    // Claude 의 트리가 거절되던 판은 `Err` 하나로 끝나 앞서 쓴 절반의 보고(`agents_files`·`hooks`, Codex 의 `/hooks`
    // 줄)를 잃었다. 연습도 같은 자로 잰다 — 이름 겹침만 재던 연습은 진짜 실행이 거절할 트리에도 등록을 약속하고 0 으로
    // 끝났다. 거절되면 아무것도 안 썼고 `claude` 도 안 불렀다. 재는 차례는 아래 쓰는 차례와 같다.
    if let Some((dir, files)) = &shared {
        measure(dir, files, &root)?;
    }
    measure(&root, &due, &root)?;
    if claude {
        measure(&place.dir, &place.files, &root)?;
    }
    // Claude 를 안 고르고 `--with`·`--without` 으로 댄 Claude 에만 서는 스킬 — 어느 트리도 그것을 안 심고 안 걷는다(아래
    // 사람의 줄). `--without` 을 안 세던 판은 `--agent codex --without moai-tmux` 가 0 으로 끝나 걷었다고 믿게 했다.
    let stranded = |names: &[String]| -> Vec<&'static str> {
        match chosen.claude {
            true => Vec::new(),
            false => place
                .all
                .iter()
                .filter(|s| s.claude_only && names.iter().any(|w| w == s.name))
                .map(|s| s.name)
                .collect(),
        }
    };
    let (stranded_with, stranded_without) = (stranded(&pick.with), stranded(&pick.without));
    // 옛 판이 커밋해 둔 marketplace.json 이 있으면 한 줄로 이른다(moai-r2nn.bb6) - 이 판은 그것을 커밋하지 않는 기계마다의
    // 파일로 다루니, 심으면 이 체크아웃의 이름으로 덮여 diff 가 선다. 막지 않는다.
    let market_tracked = (chosen.claude && !refresh).then(|| tracked_market(&root, &place.dir)).flatten();
    // **이 판이 안 심는 moai 의 스킬 디렉터리는 걷는다**(moai-six5.1xz) — 쓰기가 다 된 뒤에 걷는다([`write_then_sweep`]).
    // Claude 의 트리는 [`claude_install`] 이 제 트리를 쓴 뒤 등록 앞에서 걷는다 — 까닭은 거기 있다.
    let mut shared_left: Vec<Leftover> = shared
        .as_ref()
        .map(|(dir, files)| leftovers(dir, &planted_names(files, ""), &shared_kept, &root))
        .unwrap_or_default();
    let reg = match refresh {
        true => Reg::Refresh,
        false => Reg::At(scope.unwrap_or(Scope::Local).as_str()),
    };
    let (mut json, claude) =
        write_then_sweep(shared.as_ref(), &mut shared_left, &mut hooks, &root, dry_run, || match claude {
            true => claude_install(ctx, place, reg, dry_run),
            false => Ok((serde_json::json!({ "dry_run": dry_run }), Vec::new())),
        })?;

    if ctx.json {
        if let Some(o) = json.as_object_mut() {
            o.insert("agents".into(), serde_json::json!(chosen.names()));
            o.insert("found".into(), serde_json::json!(chosen.found));
            o.insert("agents_dir".into(), serde_json::json!(shared.as_ref().map(|(d, _)| d.display().to_string())));
            let listed: Vec<String> =
                shared.iter().flat_map(|(_, f)| f.iter().map(|(p, _)| p.display().to_string())).collect();
            o.insert("agents_files".into(), serde_json::json!(listed));
            // 커밋돼 있는 옛 marketplace.json 의 자리(저장소 뿌리부터) - 없으면 `null`.
            o.insert("market_tracked".into(), serde_json::json!(market_tracked));
            let left: Vec<serde_json::Value> = shared_left.iter().map(Leftover::json).collect();
            o.insert("agents_leftovers".into(), serde_json::json!(left));
            // `.agents` 의 선택 스킬 — Claude 의 트리의 것은 머리의 `optional` 이다([`optional_json`]).
            o.insert("agents_optional".into(), optional_json(&shared_optional, &shared_held, &shared_left));
            // Claude 를 안 골라 아무 트리도 안 받은 `--with`·`--without` 의 Claude 에만 서는 스킬 — 사람의 줄
            // (`optional_claude_only`)을 기계에도 준다(리뷰 moai-3r7l.4qq). **늘 서는 배열이다.**
            let claude_only: Vec<&str> =
                skill::optional_names().filter(|n| stranded_with.contains(n) || stranded_without.contains(n)).collect();
            o.insert("claude_only".into(), serde_json::json!(claude_only));
            // 쓰기 **전의** 상태다 — `missing`·`stale` 이면 (연습이 아닐 때) 이번에 썼고, `foreign` 은 안 썼다.
            let hooked: Vec<serde_json::Value> = hooks
                .iter()
                .map(|(h, state)| {
                    serde_json::json!({
                        "agent": h.agent.as_str(),
                        "path": h.path.display().to_string(),
                        "was": state.as_str(),
                        "written": !dry_run && state.due(),
                    })
                })
                .collect();
            o.insert("hooks".into(), serde_json::json!(hooked));
        }
        return super::json_line(&json);
    }

    let lang = ctx.lang();
    let mut out: Vec<String> = chosen.found_line(lang).into_iter().collect();
    // **Claude 에만 서는 스킬을 Claude 없이 고르면 한 줄로 댄다** — 안 말하면 `--agent codex --with moai-tmux` 가 0 으로
    // 끝나 심었다고 믿는다. 막지는 않는다(`--scope` 와 같은 셈).
    out.extend(stranded_with.iter().map(|n| fill(say(lang, "skill.optional_claude_only"), &[("name", n)])));
    out.extend(stranded_without.iter().map(|n| fill(say(lang, "skill.optional_claude_only_without"), &[("name", n)])));
    out.extend(skipped.iter().map(|d| fill(say(lang, "skill.agents_nothing"), &[("dir", &d.display().to_string())])));
    if let Some((dir, files)) = &shared {
        let at = dir.display().to_string();
        if dry_run {
            out.push(fill(say(lang, "skill.agents_plan"), &[("dir", &at)]));
            out.extend(plan_lines(lang, files));
        } else {
            out.push(fill(say(lang, "skill.agents_planted"), &[("dir", &at)]));
        }
        out.extend(shared_held.iter().map(|h| h.line(lang)));
        out.extend(shared_left.iter().map(|l| l.line(lang)));
        if scope.is_some() && !chosen.claude {
            out.push(fill(say(lang, "skill.scope_is_claudes"), &[("dir", &at)]));
        }
        for (h, state) in &hooks {
            out.extend(h.said(&root, *state, dry_run, lang));
        }
        if chosen.claude {
            out.push(String::new());
        }
    }
    if let Some(at) = &market_tracked {
        let command = format!(
            "git -C {} rm --cached -- {}",
            crate::text::shell_word(&root.display().to_string()),
            crate::text::shell_word(at)
        );
        out.push(fill(say(lang, "skill.market_tracked"), &[("path", at), ("command", &command)]));
    }
    out.extend(claude);
    Ok(out)
}

/// 커밋돼 있는 `marketplace.json` 의 자리(저장소 뿌리부터, `/` 철자) - git 이 추적하지 않거나 git 이 아니면 `None`.
fn tracked_market(root: &Path, dir: &Path) -> Option<String> {
    let at = dir.join(".claude-plugin").join(skill::MARKET_FILE);
    let rel = crate::path::slashed(&at.strip_prefix(root).ok()?.display().to_string(), cfg!(windows));
    let out =
        crate::git::command().args(["ls-files", "--error-unmatch", "--", &rel]).current_dir(root).output().ok()?;
    out.status.success().then_some(rel)
}

/// `install` 의 쓰는 걸음 — `.agents` 의 트리, 훅 파일, 그다음 Claude 의 걸음(`claude`)을 차례로 하고, **그것이 다 `Ok`
/// 일 때만** `.agents` 의 남은 디렉터리를 걷는다(리뷰 moai-ybns.451.ng7). 연습이면 아무것도 안 쓰고 안 걷는다.
///
/// - **Claude 보다 먼저 쓴다** — Claude 의 걸음은 `claude` 를 불러 반쪽으로 끝날 수 있고(비영), 파일 쓰기는 거기에 안
///   기댄다. 훅 파일도 같은 까닭이다(moai-u5wr.kov). 못 쓰면 `claude` 를 부르기 전에 멈춘다
/// - **훅 파일은 쓰기 바로 앞에서 다시 판정한다**(리뷰 moai-dj4j.n9y) — `install` 의 판정 뒤에 `.agents` 트리 한 벌을
///   fsync 하며 쓰는 동안 사람이 그 파일에 제 훅을 적었으면 이제 남의 것이라 안 쓴다. 판정한 그대로 쓰던 판은 그 틈이 파일
///   하나에서 트리 한 벌로 넓어져 사람의 훅을 말없이 덮었다. 잰 파일만 쓰고, 다시 판정한 상태가 보고의 `was` 다
/// - **걷는 것은 맨 끝이다.** `.agents` 를 쓴 바로 뒤에 걷던 판은 뒤의 쓰기(훅 파일의 `EACCES`, 꽉 찬 디스크 — [`measure`]
///   가 못 보는 실패)가 멈추면 맨 `Err` 하나로 끝나, 이미 지운 디렉터리를 아무 데도 안 댔다 — `--json` 에도
///   `agents_leftovers` 가 없었고, 다시 부르면 `[]` 였다. 지운 것은 보고가 서는 길에서만 지운다
fn write_then_sweep<T>(
    shared: Option<&(PathBuf, Vec<(PathBuf, String)>)>,
    shared_left: &mut [Leftover],
    hooks: &mut [(HookFile, HookState)],
    root: &Path,
    dry_run: bool,
    claude: impl FnOnce() -> R<T>,
) -> R<T> {
    if !dry_run {
        if let Some((dir, files)) = shared {
            write_committed(dir, files, root)?;
        }
        for (h, state) in hooks.iter_mut().filter(|(_, state)| state.due()) {
            *state = h.state(root);
            if state.due() {
                write_committed(root, &[h.file(root)], root)?;
            }
        }
    }
    let done = claude()?;
    if !dry_run {
        shared_left.iter_mut().for_each(|l| l.remove(root));
    }
    Ok(done)
}

/// 연습이 심을 파일마다 내는 줄 — 두 트리가 같은 꼴로 선다.
fn plan_lines<'a>(lang: crate::i18n::Lang, files: &'a [(PathBuf, String)]) -> impl Iterator<Item = String> + 'a {
    files.iter().map(move |(path, body)| {
        let n = body.lines().count().to_string();
        format!("  {:<44} {}", path.display(), fill(say(lang, "skill.plan_lines"), &[("n", &n)]))
    })
}

/// Claude 의 플러그인을 심고 등록한다. `--json` 이면 값만, 아니면 사람의 줄만 낸다 — 고른 에이전트를 함께 싣는
/// 것은 [`install`] 이다.
///
/// **`Reg::Refresh` 는 새 등록을 세우지 않는다**(moai-3r7l.xr1) — `uninstall --only` 가 스킬 하나를 걷고 이미 선 등록만
/// 새 판으로 올린다([`refresh`]). 옛 판이 곁에 깐 것을 걷는 일([`retire`])도 안 한다 — 그 일은 등록하는 `install` 의 몫이고,
/// 스킬 하나를 걷는 명령이 남의 플러그인까지 걷으면 친 사람이 바란 것보다 넓다.
fn claude_install(ctx: &Ctx, place: Place, reg: Reg, dry_run: bool) -> R<(serde_json::Value, Vec<String>)> {
    let Place { root, dir, market, exe, files, optional, held, .. } = place;
    let skills_dir = dir.join("skills");
    let mut left = leftovers(&skills_dir, &planted_names(&files, "skills"), &optional, &root);
    // **같은 이름이 남의 저장소를 가리키면 등록하지 않는다.** 덮어쓰면 그
    // 저장소의 규칙이 이쪽에 걸린다 — 조용히 엉뚱해지는 쪽이라 더 나쁘다.
    // 연습도 같은 답을 낸다. 진짜 실행이 건너뛸 등록을 연습이 약속하면 안 된다.
    let clash = clash_of(&market, &dir);
    // **옛 판이 곁에 깐 것을 걷는다**(moai-vtfu). 설치는 등록하기 **전의** 장부로 잰다 — 등록이 설치본을 새
    // 판으로 바꾸면 그 범위의 moai 가 옛 판이라는 표식([`teaches_retired`])이 사라지고, 이번 `--scope` 로 처음
    // 서는 범위가 섞인다. 이름이 남의 저장소를 가리키면 `uninstall` 처럼 아무것도 안 부른다. 이번 `--scope` 밖에서
    // 옛 판으로 선 moai 는 걷기 전에 새 판으로 올린다([`Lift`]).
    let target = format!("moai@{market}");
    let installs = installs_here(&target, &root);
    let mut retiring = match (&clash, reg) {
        (None, Reg::At(scope)) => retire(&root, &target, &installs, Some(scope)),
        _ => Retired::default(),
    };
    // 새 판으로 올릴 범위 — `Reg::Refresh` 일 때만 선다. 장부에 이 저장소의 moai 가 선 범위다([`installs_here`]).
    let refreshing: Vec<String> = match reg {
        Reg::Refresh => scopes_of(&installs).into_iter().map(str::to_string).collect(),
        Reg::At(_) => Vec::new(),
    };
    let scope = match reg {
        Reg::At(scope) => Some(scope),
        Reg::Refresh => None,
    };

    if dry_run {
        if ctx.json {
            return Ok((
                serde_json::json!({
                    "dir": dir.display().to_string(),
                    "market": market,
                    "scope": scope,
                    "refreshed": refreshing,
                    "exe": exe,
                    "dry_run": true,
                    "files": files.iter().map(|(p, _)| p.display().to_string()).collect::<Vec<_>>(),
                    "blocked_by": clash.as_ref().map(|p| p.display().to_string()),
                    "lifted": retiring.lifted_json(),
                    "retired": retiring.json(),
                    "undeclared": retiring.undeclared_json(),
                    "settings_unread": retiring.unread_json(ctx.lang()),
                    "kept": retiring.kept,
                    "leftovers": left.iter().map(Leftover::json).collect::<Vec<_>>(),
                    "optional": optional_json(&optional, &held, &left),
                }),
                Vec::new(),
            ));
        }
        let lang = ctx.lang();
        let mut out = vec![fill(say(lang, "skill.plan_head"), &[("dir", &dir.display().to_string())])];
        out.extend(plan_lines(lang, &files));
        out.extend(optional_line(lang, &optional));
        out.extend(held.iter().map(|h| h.line(lang)));
        out.extend(left.iter().map(|l| l.line(lang)));
        out.push(String::new());
        match (&clash, scope) {
            (Some(other), _) => out.push(fill(
                say(lang, "skill.plan_register_skipped"),
                &[("market", &market), ("at", &other.display().to_string())],
            )),
            (None, Some(scope)) => out.push(fill(
                say(lang, "skill.plan_register"),
                &[("cmd", &format!("claude plugin install moai@{market} --scope {scope} -y"))],
            )),
            (None, None) if refreshing.is_empty() => out.push(say(lang, "skill.refresh_nowhere").to_string()),
            (None, None) => out.extend(
                refreshing
                    .iter()
                    .map(|s| fill(say(lang, "skill.plan_refresh"), &[("cmd", &shown(&update_argv(&target, s)))])),
            ),
        }
        for lift in &retiring.lifts {
            out.push(fill(say(lang, "skill.plan_lift"), &[("cmd", &lift.shown())]));
        }
        for step in &retiring.steps {
            out.push(fill(say(lang, "skill.plan_retire"), &[("cmd", &step.shown())]));
        }
        out.extend(retiring.undeclare.iter().map(|u| fill(say(lang, "skill.plan_retire"), &[("cmd", &u.what(lang))])));
        out.extend(retiring.left_lines(lang));
        return Ok((serde_json::Value::Null, out));
    }

    // **심는 파일은 덮어쓰기만 한다.** 이 판이 안 심는 스킬 디렉터리만 쓴 뒤에 걷는다([`leftovers`]) — Claude Code 는
    // 디렉터리 마켓플레이스의 스킬을 이 트리 그 자리에서 읽어(세션의 "Base directory for this skill" 이
    // `<체크아웃>/.claude/moai-plugin/skills/<이름>` 이다), 남은 디렉터리는 다음 세션에 그대로 스킬로 선다. 등록 앞에서
    // 걷는 것은 `plugin install`·`update` 가 캐시에 뜨는 사본에도 안 실리게 하려는 것뿐이다 — 세션은 그 사본의 스킬을
    // 안 읽고, 판(내용의 해시)이 정하는 것은 `plugin update` 가 새 판을 알아보는 때다. 쓰는 자는 `.agents` 와 같다
    // ([`write_committed`], moai-ml0d.izy) — 맨 `create_dir_all`·`fs::write` 로 쓰던 판은 받은 저장소가 커밋한
    // `.claude-plugin/plugin.json -> ~/.bashrc` 하나로 그 파일을 플러그인 JSON 으로 통째로 덮었다.
    write_committed(&dir, &files, &root)?;
    left.iter_mut().for_each(|l| l.remove(&root));

    // **`--json` 보다 먼저 푼다** — 아래 두 갈래가 다 이것을 쓴다. 기계 출력으로 빠지는 판은
    // 이 글들을 안 지으므로 값이 새지 않는다(`register` 의 걸음 이름은 사람 화면에만 선다).
    let lang = ctx.lang();
    let steps = match &clash {
        Some(other) => vec![(
            fill(say(lang, "skill.market_taken"), &[("market", &market), ("at", &other.display().to_string())]),
            false,
        )],
        None => match scope {
            Some(scope) => register(lang, &root, &dir, &market, scope, known_at(&market).is_some()),
            None => refresh(lang, &root, &market, &refreshing, known_at(&market).is_some()),
        },
    };

    // **등록이 안 됐으면 비영으로 끝낸다.** 파일은 심었어도 훅은 안 선다 —
    // `uninstall` 이 같은 반쪽 상태를 실패로 끝내는 것과 같은 셈이다. 종료 코드만
    // 보는 쪽이 "심었다" 로 읽으면 규칙 없이 세션이 돈다.
    let registered = steps.iter().all(|(_, ok)| *ok);
    if !registered {
        super::note_partial();
    }
    // **옛 판이 곁에 깐 것을 걷는 일은 등록과 따로 센다**(사용자 결정, moai-vtfu.dvk). 못 걷어도 moai 의
    // 훅은 선다 — 종료 코드는 등록 결과만 따른다. 하나가 실패해도 다음 것을 부르고, 못 걷은 것은 손으로 칠
    // 줄로 낸다. **등록이 안 됐으면 부르지 않는다**(사용자 결정 둘째 판) — 그때는 플러그인을 부르라는 옛 moai
    // 사본이 그대로 실려 있다. `uninstall` 이 moai 를 다 못 걷으면 안 부르는 것과 같은 셈이고, 설치본이 옛
    // 판으로 남으니 다시 부르면 또 걷는다. 이번 `--scope` 밖의 옛 판 범위는 걷기 전에 올리고, 못 올린 범위는
    // 안 걷는다([`Retired::call`]). 올리기도 걷기처럼 종료 코드를 안 바꾼다.
    if registered {
        retiring.call(&root);
    }

    if ctx.json {
        return Ok((
            serde_json::json!({
                "dry_run": false,
                "dir": dir.display().to_string(),
                "market": market,
                "scope": scope,
                "refreshed": refreshing,
                "exe": exe,
                "files": files.iter().map(|(p, _)| p.display().to_string()).collect::<Vec<_>>(),
                "registered": registered,
                // **못 한 까닭을 기계에도 준다.** 사람 출력에만 적어 두면 스크립트는
                // `registered: false` 만 보고 무엇을 해야 할지 모른다.
                "blocked_by": clash.as_ref().map(|p| p.display().to_string()),
                "lifted": retiring.lifted_json(),
                "retired": retiring.json(),
                "undeclared": retiring.undeclared_json(),
                "settings_unread": retiring.unread_json(ctx.lang()),
                "kept": retiring.kept,
                "leftovers": left.iter().map(Leftover::json).collect::<Vec<_>>(),
                "optional": optional_json(&optional, &held, &left),
            }),
            Vec::new(),
        ));
    }

    let mut out = vec![fill(say(lang, "skill.planted"), &[("dir", &dir.display().to_string())])];
    out.extend(optional_line(lang, &optional));
    out.extend(held.iter().map(|h| h.line(lang)));
    out.extend(left.iter().map(|l| l.line(lang)));
    out.push(fill(say(lang, "skill.hook_call"), &[("cmd", &format!("{exe} hook <event>"))]));
    for (what, ok) in &steps {
        out.push(format!("  {} {what}", if *ok { "·" } else { "!" }));
    }
    for lift in &retiring.lifts {
        out.push(match lift.ok {
            Some(true) => fill(say(lang, "skill.lifted"), &[("scope", &lift.scope)]),
            Some(false) => fill(say(lang, "skill.lift_failed"), &[("scope", &lift.scope), ("cmd", &lift.shown())]),
            None => format!("  - {}{}", lift.shown(), say(lang, "skill.step_not_called")),
        });
    }
    for step in &retiring.steps {
        out.push(match step.ok {
            Some(true) => fill(say(lang, "skill.retired"), &[("id", step.id), ("scope", &step.scope)]),
            Some(false) => fill(say(lang, "skill.retire_failed"), &[("id", step.id), ("cmd", &step.shown())]),
            // 등록이 안 됐거나 그 범위를 못 올려 안 불렀다 — `uninstall` 이 같은 판에 내는 줄과 같다.
            None => format!("  - {}{}", step.shown(), say(lang, "skill.step_not_called")),
        });
    }
    out.extend(retiring.undeclare.iter().map(|u| u.line(lang)));
    out.extend(retiring.left_lines(lang));
    if registered && scope.is_none() && steps.is_empty() {
        // 어디에도 등록이 없다 — 파일만 고쳤다. 등록을 세우는 것은 `install` 이다.
        out.push(say(lang, "skill.refresh_nowhere").to_string());
    } else if registered {
        out.push(String::new());
        out.push(say(lang, "skill.reopen_claude").to_string());
    } else if clash.is_some() {
        // **하지 말라던 것을 일러 주지 않는다.** 여기서 `marketplace add` 를
        // 내면, 시킨 대로 한 사람이 남의 저장소 등록을 이쪽으로 돌려놓는다 —
        // 이 가드가 막으려던 바로 그 일이다.
        out.push(String::new());
        // `--scope` 를 바꿔 보라고 하지 않는다 — 이름은 기계 하나에서 전역이라,
        // 어느 범위로 심어도 같은 자리에서 걸려 아무것도 안 바뀐다.
        out.push(fill(say(lang, "skill.market_drop_first"), &[("market", &market)]));
        out.push(say(lang, "skill.market_one_place").to_string());
    } else if let (None, false) = (scope, refreshing.is_empty()) {
        out.push(String::new());
        out.push(say(lang, "skill.refresh_by_hand").to_string());
        out.extend(refreshing.iter().map(|s| format!("  {}", shown(&update_argv(&target, s)))));
    } else if let Some(scope) = scope {
        out.push(String::new());
        out.push(say(lang, "skill.register_by_hand").to_string());
        // **절대 경로를 낸다.** 저장소 뿌리를 기준으로 한 `./.claude/moai-plugin` 은
        // 하위 디렉터리에서 부른 사람이 그 자리에서 치면 없는 디렉터리를 가리킨다.
        // 빈칸 든 경로를 그대로 내면 친 줄이 인자 둘로 갈린다 — 따옴표로 싼다.
        out.push(format!(
            "  claude plugin marketplace add {} --scope {scope}",
            crate::text::shell_word(&dir.display().to_string())
        ));
        out.push(format!("  claude plugin install moai@{market} --scope {scope} -y"));
    }
    Ok((serde_json::Value::Null, out))
}

/// 무엇이 어디 심겼는지 보인다. **읽기만 하고, 무엇이 어긋나도 0 이다.**
///
/// 어긋남을 비영 종료로 알리면 에이전트가 이것을 "실패" 로 읽는다 —
/// `moai status` 가 아무것도 막지 않는 것과 같은 까닭이다.
pub fn status(ctx: &Ctx) -> R<Vec<String>> {
    let Place { root, dir, market, prefix, exe, on_path, files, all, selected, optional, written, .. } =
        place(ctx, &Pick::default(), false)?;
    let market_file = dir.join(".claude-plugin").join(skill::MARKET_FILE);
    let market_missing = written && !market_file.is_file();
    let want = skill::version_in(&files).unwrap_or_default();
    let listed = known_at(&market);
    let clash = listed.clone().filter(|other| !crate::user_config::same_dir(other, &dir));
    let installs = installs_here(&format!("moai@{market}"), &root);
    let claude = which("claude").is_some();
    let git_bash = git_bash_here();
    // 실제로 불리는 것은 `claude` 가 복사해 간 매니페스트다. **복사본이 사라진
    // 설치**(캐시를 치운 뒤)는 훅이 아예 안 실리므로, 판이 맞아도 따로 짚는다.
    let copies: Vec<Option<String>> = installs
        .iter()
        .map(|i| std::fs::read_to_string(Path::new(&i.install_path).join(".claude-plugin/plugin.json")).ok())
        .collect();
    let hooks: Vec<Option<String>> = copies.iter().map(|m| m.as_deref().and_then(skill::hook_exe)).collect();
    // **판은 그 설치의 훅이 부르는 실행 파일로 견준다.** 판에는 훅 명령이 들어가,
    // 지금 부른 moai 의 자리로 견주면 내용이 같아도 판이 달라 보인다 — 복사본이나
    // `cargo run` 으로 부른 것만으로 "다시 심는다" 가 떴고, 시킨 대로 하면 훅이 그
    // 복사본을 부르게 바뀌었다.
    let wants: Vec<String> = hooks
        .iter()
        .map(|h| match h.as_deref() {
            Some(h) if h != exe => {
                skill::version_in(&skill::tree(&prefix, &root, h, selected.iter().map(|&i| &all[i])))
                    .unwrap_or_default()
            }
            _ => want.clone(),
        })
        .collect();
    let hooked = hooks.iter().flatten().next().cloned();
    let hook_path = hooked.as_deref().and_then(|h| runs(h, on_path.as_deref()));
    let stale = stale_copies(&installs);
    let shared = Shared::read(&root, &all);
    // **Claude 의 트리에 남은 디렉터리도 댄다**(moai-h64l.2zi) — `.agents` 만 대던 판은 `install` 이 [`claude_install`] 에서
    // 걷는 것과 걷지 못해 남기는 것(`Foreign`)을 아무 화면도 안 댔다. 자는 `install` 과 하나다 — 같은 트리에서 이름을 읽는다.
    let claude_left = leftovers(&dir.join("skills"), &planted_names(&files, "skills"), &optional, &root);
    // Claude 는 위의 `claude` 줄이 이미 댄다 — 여기는 `.agents/skills` 를 읽는 둘이다.
    let others: Vec<(&str, bool)> =
        ON_PATH.iter().filter(|(a, _)| *a != Agent::Claude).map(|(_, bin)| (*bin, which(bin).is_some())).collect();
    // 두 에이전트의 훅 파일(moai-u5wr.kov) — Claude 의 훅은 위의 플러그인 줄들이 댄다.
    let hook_files = HookFile::all(&root, &exe);
    // 파일마다 한 번 읽는다 — 상태와, 그 파일의 줄이 부르는 실행 파일([`HookFile::seen_calling`]).
    let hook_seen: Vec<(HookState, Option<String>)> = hook_files.iter().map(|h| h.seen_calling(&root)).collect();
    // 이름으로 부르는 줄이 PATH 의 어떤 moai 를 부르는가(moai-r2nn.yxz) — 현재인 파일만 본다. 없거나 남의 파일이면 그 줄이 먼저 말한다.
    // **디스크의 줄이 부르는 것으로 가른다** — `seen` 은 다른 moai 로 심은 파일도 `Current` 로 읽으니, 지금 부른 `exe` 로
    // 가르면 커밋된 `moai` 줄을 워크트리의 빌드로 볼 때 PATH 에 moai 가 없어도 말이 없었다.
    let by_name: Vec<ByName> = hook_seen
        .iter()
        .map(|seen| match seen {
            (HookState::Current, Some(line)) => {
                ByName::of(line, &exe, on_path.as_deref(), |a, b| crate::path::real(a) == crate::path::real(b))
            }
            _ => ByName::Unused,
        })
        .collect();

    if ctx.json {
        let rows: Vec<_> = installs
            .iter()
            .zip(copies.iter().zip(&wants))
            .map(|(i, (copy, want))| {
                serde_json::json!({
                    "scope": i.scope,
                    "version": i.version,
                    "project": i.project,
                    "install_path": i.install_path,
                    "current": i.version == *want,
                    "copy_found": copy.is_some(),
                })
            })
            .collect();
        return super::json_line(&serde_json::json!({
            "dir": dir.display().to_string(),
            "written": written,
            "market_missing": market_missing,
            "market": market,
            "listed": listed.as_ref().map(|p| p.display().to_string()),
            "blocked_by": clash.as_ref().map(|p| p.display().to_string()),
            "want_version": want,
            "exe": exe,
            "installs": rows,
            "hook_exe": hooked,
            "hook_exe_found": hooked.as_ref().map(|_| hook_path.is_some()),
            "hook_exe_path": hook_path.as_ref().map(|p| p.display().to_string()),
            "stale_copies": stale,
            "claude": claude,
            // Windows 에서만 선다 — Claude Code 가 훅을 돌릴 Git Bash(moai-cj4a). 그 밖에서는 `null`, 못 찾으면
            // `{"found":false,"path":null}`.
            "git_bash": git_bash.as_ref().map(|p| serde_json::json!({ "found": p.is_some(), "path": p.as_ref().map(|p| p.display().to_string()) })),
            // Claude 의 트리에 남은 디렉터리 — `install --json` 의 머리 `leftovers` 와 같은 자리·같은 꼴이다(머리의 `dir` 이
            // Claude 의 트리다). **늘 서는 배열이다.**
            "leftovers": claude_left.iter().map(Leftover::json).collect::<Vec<_>>(),
            "agents": shared.json(&others),
            "hooks": hook_files
                .iter()
                .zip(hook_seen.iter().zip(&by_name))
                .map(|(h, ((state, _), named))| {
                    let mut v = serde_json::json!({
                        "agent": h.agent.as_str(),
                        "path": h.path.display().to_string(),
                        "state": state.as_str(),
                    });
                    // 줄이 이름으로 PATH 의 moai 를 부를 때만 선다 — 그 밖에서는 키가 없다.
                    if let Some(found) = named.json() {
                        v["path_moai"] = found;
                    }
                    v
                })
                .collect::<Vec<_>>(),
        }));
    }

    let lang = ctx.lang();
    let mark = |ok: bool| if ok { "·" } else { "!" };
    // 줄 하나 — `  <글리프> <이름 칸><나머지>`. **이름 칸은 표시 폭으로 맞춘다**([`label`]).
    let row = |ok: bool, name: &str, rest: &str| format!("  {} {}{rest}", mark(ok), label(name));
    let mut out = vec![format!("moai skill — {}", dir.display())];
    let market_row = say(lang, "skill.row_market");
    out.push(match (&listed, &clash) {
        (_, Some(other)) => row(
            false,
            market_row,
            &fill(say(lang, "skill.market_elsewhere"), &[("market", &market), ("at", &other.display().to_string())]),
        ),
        (Some(_), None) => row(true, market_row, &fill(say(lang, "skill.market_listed"), &[("market", &market)])),
        (None, _) => row(false, market_row, &fill(say(lang, "skill.market_unlisted"), &[("market", &market)])),
    });
    // **등록이 남의 자리를 가리키면 다시 심으라고 하지 않는다.** `install` 은 그때
    // 등록을 건너뛰어, 시킨 대로 해도 아무것도 안 바뀐다 — 어느 줄에서 일러 주든
    // 같은 덫이다. 빠져나갈 길은 이 한 줄에만 댄다.
    if clash.is_some() {
        out.push(fill(say(lang, "skill.market_escape_here"), &[("market", &market)]));
    }
    if market_missing {
        out.push(fill(say(lang, "skill.market_missing"), &[("path", &market_file.display().to_string())]));
    }
    let install_row = say(lang, "skill.row_install");
    if installs.is_empty() {
        // 막힌 자리에서는 심으라고 하지 않는다 — 위의 한 줄이 빠져나갈 길을 이미 댔다.
        let said = match clash.is_some() {
            true => say(lang, "skill.no_install"),
            false => say(lang, "skill.no_install_plant"),
        };
        out.push(row(false, install_row, said));
    }
    for (i, (copy, want)) in installs.iter().zip(copies.iter().zip(&wants)) {
        let current = i.version == *want;
        let found = copy.is_some();
        let advice = if clash.is_some() {
            String::new()
        } else {
            fill(say(lang, "skill.install_advice"), &[("scope", &i.scope)])
        };
        let head = fill(say(lang, "skill.install_at"), &[("scope", &i.scope), ("version", &i.version)]);
        let tail = if !found {
            fill(say(lang, "skill.install_copy_gone"), &[("at", &i.install_path), ("advice", &advice)])
        } else if current {
            String::new()
        } else {
            fill(say(lang, "skill.install_stale"), &[("want", want), ("advice", &advice)])
        };
        out.push(row(current && found, install_row, &format!("{head}{tail}")));
    }
    let hook_row = say(lang, "skill.row_hook");
    if let Some(hook) = &hooked {
        out.push(match &hook_path {
            Some(path) if path.as_os_str() == hook.as_str() => row(true, hook_row, hook),
            Some(path) => row(true, hook_row, &format!("{hook} → {}", path.display())),
            None => row(false, hook_row, &format!("{hook}  {}", say(lang, "skill.hook_unrunnable"))),
        });
        // **자리로 견준다**(moai-gu5m). `exe` 는 [`invoked`] 가 고른 부른 철자라, 같은 파일을 링크 너머의
        // 다른 철자로 부르면 글자만 갈린다 — 그때 "다른 moai" 라고 하면 거짓이다. 글자가 같으면 자리도
        // 같고, 어느 한쪽이 안 도는 자리면 글자로만 가른다.
        let same = *hook == exe
            || matches!((&hook_path, runs(&exe, on_path.as_deref())),
                (Some(there), Some(here)) if crate::path::real(there) == crate::path::real(&here));
        if !same {
            out.push(fill(say(lang, "skill.hook_is_another_moai"), &[("exe", &exe)]));
        }
    }
    let claude_said = match claude {
        true => say(lang, "skill.claude_on_path"),
        false => say(lang, "skill.claude_off_path"),
    };
    out.push(row(claude, "claude", claude_said));
    if let Some(found) = &git_bash {
        out.push(match found {
            Some(p) => row(true, "git bash", &p.display().to_string()),
            None => row(false, "git bash", say(lang, "skill.git_bash_missing")),
        });
    }
    if stale > 0 {
        // **치우지 않는다.** 캐시는 `claude` 의 것이고, 돌고 있는 세션이 그중
        // 하나를 물고 있을 수 있다. 수만 비춘다.
        out.push(fill(say(lang, "skill.stale_copies"), &[("n", &stale.to_string())]));
    }
    // 걷을 꼴이 있을 때만 머리 한 줄로 고칠 명령을 댄다 — 사람의 것이 든 꼴(`Foreign`)은 제 줄이 까닭까지 댄다.
    if claude_left.iter().any(|l| l.state == Left::Planned) {
        out.push(say(lang, "skill.claude_leftover").to_string());
    }
    out.extend(claude_left.iter().map(|l| l.status_line(lang)));
    // **Claude 의 줄 밑에 `.agents` 한 줄과 그것을 읽는 둘의 PATH 줄**(사용자 결정 2026-10-04).
    let shared_row = say(lang, "skill.row_agents");
    // **파일 수는 파일만 센다** — 걷을 디렉터리만 남은 자리에서 "파일 1개가 다르다" 고 하면 다른 파일이 없는데 그 수를
    // 댄다. 그 디렉터리는 아래 줄이 이름째 댄다.
    out.push(match (shared.planted, shared.stale.len(), shared.due()) {
        (false, _, _) => row(false, shared_row, say(lang, "skill.agents_missing")),
        (true, 0, 0) => row(true, shared_row, say(lang, "skill.agents_current")),
        (true, 0, _) => row(false, shared_row, say(lang, "skill.agents_leftover")),
        (true, n, _) => row(false, shared_row, &fill(say(lang, "skill.agents_stale"), &[("n", &n.to_string())])),
    });
    // **남은 디렉터리는 이름과 까닭을 댄다**(moai-9s9s.v0y) — `install` 이 사람의 것이 든 디렉터리를 남기면(`Foreign`) 그
    // 안의 `SKILL.md` 가 걷힌 명령을 계속 가르치는데, 위 줄은 "지금 판" 이라 아무 화면도 그것을 안 댔다.
    out.extend(shared.left.iter().map(|l| l.status_line(lang)));
    for (h, ((state, _), named)) in hook_files.iter().zip(hook_seen.iter().zip(&by_name)) {
        let (ok, said) = h.row(*state, &root, lang);
        let (ok, said) = match named {
            ByName::Missing => (false, fill(say(lang, "skill.hooks_path_missing"), &[("exe", &exe)])),
            ByName::Other(found) => (
                false,
                fill(say(lang, "skill.hooks_path_other"), &[("found", &found.display().to_string()), ("exe", &exe)]),
            ),
            _ => (ok, said),
        };
        out.push(row(ok, h.label(), &said));
    }
    for (bin, on) in &others {
        let said = match on {
            true => say(lang, "skill.on_path"),
            false => say(lang, "skill.not_on_path"),
        };
        out.push(row(*on, bin, said));
    }
    Ok(out)
}

/// [`skill::AGENTS_DIR`] 가 지금 판의 글과 같은가(moai-xs2h.v2n) — `status` 가 Codex·Antigravity 의 자리를 대는 값.
struct Shared {
    dir: PathBuf,
    /// 지금 판과 다르거나 없는 파일 — 그 자리부터의 상대 경로.
    stale: Vec<String>,
    /// 심을 파일 가운데 하나라도 서 있는가 — 없으면 "안 심겼다" 고, 있는데 다르면 "낡았다" 다.
    planted: bool,
    /// 이 판이 안 심는 moai 의 스킬 디렉터리([`leftovers`], moai-9s9s.v0y) — `install` 이 걷는 꼴(`Left::Planned`)은
    /// 낡은 것으로 세고, 사람의 것이 든 꼴(`Left::Foreign`)은 `install` 이 영영 남기니 낡았다고 안 하고 한 줄로 댄다.
    left: Vec<Leftover>,
}

impl Shared {
    /// **보통 파일만, 체크아웃 안에서만 읽는다**(`held::read_inside`). 그 자리는 이 판 전의 `status` 가 한 번도 안 열던
    /// 곳이라, 거기 선 FIFO 하나가 읽기를 멈춰 세우면 아무것도 안 막는다던 명령이 멈춘다. 못 읽은 파일은 낡은 것으로
    /// 센다 — 보통 파일이면 다시 심어 갈아끼우고, 보통 파일이 아닌 자리는 다시 심는 길이 그 자리를 대며 멈춘다
    /// ([`write_committed`]).
    ///
    /// 바라는 트리는 `install` 이 이 자리에 심을 그 트리다 — 늘 심는 것과 지금 여기 심긴 선택 스킬([`optional_in`],
    /// moai-3r7l.h36). 일부러 뺀 선택 스킬은 어긋남이 아니다.
    fn read(root: &Path, all: &[skill::Skill]) -> Shared {
        let dir = root.join(skill::AGENTS_DIR);
        let home = crate::held::Home::of(root);
        let mut stale = Vec::new();
        let mut planted = false;
        let kept = optional_in(&dir, root);
        let tree = skill::agents_tree(skill::picked(all, &kept));
        for (path, body) in &tree {
            let at = dir.join(path);
            planted |= std::fs::symlink_metadata(&at).is_ok();
            if !crate::held::read_inside(&at, &home).is_ok_and(|text| planted_as(&text, body)) {
                stale.push(path.display().to_string());
            }
        }
        // 견주는 이름은 `install` 이 걷는 자와 같다 — 심는 트리에서 읽는다([`planted_names`]).
        let left = leftovers(&dir, &planted_names(&tree, ""), &kept, root);
        Shared { dir, stale, planted, left }
    }

    /// `install` 이 고칠 것의 수 — 다른 파일과, 걷을 남은 디렉터리. **`skills_stale` 알림([`stale_trees`])과 같은 자다** —
    /// 걷을 디렉터리 하나만 남은 자리에서 알림은 "낡았다" 고 하는데 이 줄이 "지금 판" 이라고 하면 둘이 갈린다.
    fn due(&self) -> usize {
        self.stale.len() + self.left.iter().filter(|l| l.state == Left::Planned).count()
    }

    /// `--json` 의 `agents` — 자리·상태(`current`·`stale`·`missing`)·낡은 파일·남은 디렉터리·PATH 에 선 둘.
    /// `leftovers` 는 **늘 서는 배열이다** — 비었으면 남은 것이 없다.
    fn json(&self, others: &[(&str, bool)]) -> serde_json::Value {
        let state = match (self.planted, self.due()) {
            (false, _) => "missing",
            (true, 1..) => "stale",
            (true, 0) => "current",
        };
        let mut v = serde_json::json!({
            "dir": self.dir.display().to_string(),
            "state": state,
            "stale": self.stale,
            "leftovers": self.left.iter().map(Leftover::json).collect::<Vec<_>>(),
        });
        for (bin, on) in others {
            v[*bin] = serde_json::json!(on);
        }
        v
    }
}

/// Codex·Antigravity 의 훅 파일 하나(moai-u5wr.kov) — 그 에이전트, 자리, 지금 판의 글.
///
/// **moai 가 통째로 쓴 파일만 다시 쓴다**([`skill::hooks_are_ours`]) — 사람이 제 훅을 적어 둔 파일을 갈아엎으면 그
/// 사람의 훅이 말없이 사라진다. 그 자리는 손대지 않고 한 줄로 댄다. 지우지도 않는다(이 모듈 머리).
struct HookFile {
    agent: Agent,
    dialect: crate::cli::Dialect,
    path: PathBuf,
    want: String,
}

/// 훅 줄이 PATH 의 `moai` 를 이름으로 부르는데 그 이름이 가리키는 것이 어떤가(moai-r2nn.yxz).
#[derive(Debug, PartialEq)]
enum ByName {
    /// 이름으로 안 부른다 — 이 줄은 실행 파일의 자리를 적었다.
    Unused,
    /// PATH 의 `moai` 가 지금 부른 그 파일이다.
    Same,
    /// PATH 에 `moai` 가 없다 — 셸이 `not found`·`is not recognized` 를 내고 `|| exit 0` 이 삼켜 규칙이 말없이 꺼진다.
    Missing,
    /// PATH 의 `moai` 가 다른 파일이다.
    Other(PathBuf),
}

impl ByName {
    /// `--json` 의 `path_moai` — 이름으로 안 부르면 `None`(키가 없다).
    fn json(&self) -> Option<serde_json::Value> {
        match self {
            ByName::Unused => None,
            ByName::Same => Some(serde_json::json!({ "found": true, "path": null, "same": true })),
            ByName::Missing => Some(serde_json::json!({ "found": false, "path": null, "same": false })),
            ByName::Other(p) => {
                Some(serde_json::json!({ "found": true, "path": p.display().to_string(), "same": false }))
            }
        }
    }

    /// `line` 은 **디스크의 훅 파일이 부르는 실행 파일**([`skill::planted_exe`])이다 — 그것이 `moai` 면 그 줄은 PATH 의
    /// `moai` 를 부른다. 두 길로 그렇게 된다: agy 의 따옴표 없는 줄이 빈칸·`%`·`&` … 든 자리를 이름으로 물린 것
    /// (`skill::portable_exe`)과, PATH 의 moai 가 제 바이너리인 기계에서 심어 커밋한 줄(이 저장소의 것이 그렇다).
    /// **지금 부른 moai(`exe`)로 가르지 않는다** — [`HookFile::seen`] 은 다른 moai 로 심은 파일도 `Current` 로 읽어, 그
    /// 판에 `exe` 로 가르면 디스크에 없는 줄을 잰다. `exe` 는 PATH 의 것과 견줄 쪽일 뿐이다 — 그것이 이름(`moai`)이면
    /// [`skill::exe_name`] 이 PATH 의 것을 이 파일로 읽은 판이라 같다고 본다. 같은 파일인지는 `same_file` 이 가른다.
    fn of(line: &str, exe: &str, on_path: Option<&Path>, same_file: impl Fn(&Path, &Path) -> bool) -> ByName {
        if line != "moai" {
            return ByName::Unused;
        }
        match on_path {
            None => ByName::Missing,
            Some(_) if exe == "moai" => ByName::Same,
            Some(p) if same_file(p, Path::new(exe)) => ByName::Same,
            Some(p) => ByName::Other(p.to_path_buf()),
        }
    }
}

/// 훅 파일이 지금 어떤가.
#[derive(Debug, Clone, Copy, PartialEq)]
enum HookState {
    Missing,
    Current,
    /// moai 가 쓴 파일인데 지금 판과 다르다 — 다시 쓴다.
    Stale,
    /// moai 가 안 쓴 파일이다(못 읽는 자리도 여기다) — 안 건드린다.
    Foreign,
}

impl HookState {
    fn as_str(self) -> &'static str {
        match self {
            HookState::Missing => "missing",
            HookState::Current => "current",
            HookState::Stale => "stale",
            HookState::Foreign => "foreign",
        }
    }

    /// `install` 이 쓸 상태인가 — 없거나 moai 의 것인데 낡았다.
    fn due(self) -> bool {
        matches!(self, HookState::Missing | HookState::Stale)
    }
}

impl HookFile {
    /// 두 에이전트의 훅 파일 — Codex 는 [`skill::CODEX_HOOKS`], Antigravity 는 [`skill::AGENTS_HOOKS`] 다.
    fn all(root: &Path, exe: &str) -> Vec<HookFile> {
        use crate::cli::Dialect;
        vec![
            HookFile {
                agent: Agent::Codex,
                dialect: Dialect::Codex,
                path: root.join(skill::CODEX_HOOKS),
                want: skill::codex_hooks(exe),
            },
            HookFile {
                agent: Agent::Antigravity,
                dialect: Dialect::Antigravity,
                path: root.join(skill::AGENTS_HOOKS),
                want: skill::antigravity_hooks(exe),
            },
        ]
    }

    /// 고른 에이전트의 것만 — **스킬과 달리 에이전트마다 따로다.** 스킬은 한 자리를 둘이 함께 읽지만 훅 파일은
    /// 저마다의 것이라, `--agent codex` 가 Antigravity 의 훅까지 심으면 안 부른 에이전트에 규칙이 선다.
    fn chosen(root: &Path, exe: &str, chosen: &Chosen) -> Vec<HookFile> {
        HookFile::all(root, exe).into_iter().filter(|h| chosen.shared.contains(&h.agent.as_str())).collect()
    }

    /// **보통 파일만, 체크아웃 안에서만 읽는다**([`read_committed`], [`Shared::read`] 와 같은 까닭). 못 읽는 자리는
    /// moai 의 것이 아니다 — 다시 쓰는 길도 그 자리를 거절한다([`write_committed`]). **뜻으로 견준다**
    /// ([`skill::same_hooks`]) — agy 가 제 꼴로 다시 쓴 파일을 낡았다고 하면 다시 심을 때마다 커밋된 파일이 흔들린다.
    fn state(&self, root: &Path) -> HookState {
        self.judged(root).0
    }

    /// [`HookFile::state`] 와 읽은 글 — moai 의 파일일 때만 글이 선다.
    fn judged(&self, root: &Path) -> (HookState, Option<String>) {
        if std::fs::symlink_metadata(&self.path).is_err() {
            return (HookState::Missing, None);
        }
        match read_committed(&self.path, root).ok() {
            Some(text) if text == self.want || skill::same_hooks(&text, &self.want) => (HookState::Current, Some(text)),
            Some(text) if skill::hooks_are_ours(self.dialect, &text) => (HookState::Stale, Some(text)),
            _ => (HookState::Foreign, None),
        }
    }

    /// `status` 가 대는 상태 — **낡았는지는 그 파일이 부르는 moai 로 견준다**(리뷰 moai-u5wr.e74). Claude 의 줄이 설치본의
    /// 훅이 부르는 파일로 견주는 것과 같은 까닭이다(`status` 의 `wants`): 지금 부른 moai 로 견주던 판은 워크트리의 빌드나
    /// `cargo run` 으로 부른 것만으로 멀쩡한 두 파일을 "다시 심는다" 고 했고, 시킨 대로 심으면 커밋된 훅이 그 빌드를 부르게
    /// 바뀌었다 — 워크트리를 걷는 날 그 줄이 `|| exit 0` 으로 말없이 꺼지고, Codex 는 `/hooks` 에서 다시 믿어 달라고 한다.
    /// `install` 은 이것을 안 쓴다 — 심는 것은 늘 지금 부른 moai 다(Claude 의 `install` 과 같다).
    fn seen(&self, root: &Path) -> HookState {
        self.seen_calling(root).0
    }

    /// [`HookFile::seen`] 와, 디스크의 그 파일이 부르는 실행 파일([`skill::planted_exe`]) — moai 의 파일일 때만 선다.
    /// `status` 가 파일을 한 번만 읽고 [`ByName`] 을 그 줄로 가르는 데 쓴다.
    fn seen_calling(&self, root: &Path) -> (HookState, Option<String>) {
        let (state, text) = self.judged(root);
        let calls = text.as_deref().and_then(skill::planted_exe);
        let state = match (state, text.as_deref(), calls.as_deref()) {
            (HookState::Stale, Some(text), Some(exe)) if skill::same_hooks(text, &self.written_for(exe)) => {
                HookState::Current
            }
            (state, ..) => state,
        };
        (state, calls)
    }

    /// 이 에이전트의 훅 파일을 `exe` 로 지은 글.
    fn written_for(&self, exe: &str) -> String {
        match self.dialect {
            crate::cli::Dialect::Codex => skill::codex_hooks(exe),
            _ => skill::antigravity_hooks(exe),
        }
    }

    /// 저장소 뿌리부터의 상대 자리 — 화면에 댄다.
    fn shown(&self, root: &Path) -> String {
        self.path.strip_prefix(root).unwrap_or(&self.path).display().to_string()
    }

    /// 심을 파일 — 저장소 뿌리부터의 자리와 지금 판의 글. 쓰는 것은 `install` 이 다른 트리와 함께 잰 뒤에 한다
    /// ([`write_committed`]) — 없거나 moai 의 것일 때만이다([`HookState::due`]).
    fn file(&self, root: &Path) -> (PathBuf, String) {
        (self.path.strip_prefix(root).unwrap_or(&self.path).to_path_buf(), self.want.clone())
    }

    /// `install` 이 내는 줄 — 심었는지, 그대로인지, 남의 것이라 안 썼는지. Codex 에는 믿어 달라는 한 줄을 붙인다.
    fn said(&self, root: &Path, state: HookState, dry_run: bool, lang: crate::i18n::Lang) -> Vec<String> {
        let (agent, path) = (self.agent.as_str(), self.shown(root));
        let args = [("agent", agent), ("path", path.as_str())];
        let head = match (state, dry_run) {
            (HookState::Foreign, _) => fill(say(lang, "skill.hooks_foreign"), &args),
            (HookState::Current, _) => fill(say(lang, "skill.hooks_current"), &args),
            (_, true) => fill(say(lang, "skill.hooks_plan"), &args),
            (_, false) => fill(say(lang, "skill.hooks_planted"), &args),
        };
        let trust = (self.agent == Agent::Codex && state != HookState::Foreign)
            .then(|| say(lang, "skill.codex_trust").to_string());
        std::iter::once(head).chain(trust).collect()
    }

    /// `status` 의 한 줄 — `state` 는 [`HookFile::seen`] 이 댄 것이다(부르는 쪽이 파일을 한 번만 읽게 받는다).
    fn row(&self, state: HookState, root: &Path, lang: crate::i18n::Lang) -> (bool, String) {
        let (agent, path) = (self.agent.as_str(), self.shown(root));
        let args = [("agent", agent), ("path", path.as_str())];
        match state {
            HookState::Current => (true, fill(say(lang, "skill.hooks_row_current"), &args)),
            HookState::Stale => (false, fill(say(lang, "skill.hooks_row_stale"), &args)),
            HookState::Missing => (false, fill(say(lang, "skill.hooks_row_missing"), &args)),
            HookState::Foreign => (false, fill(say(lang, "skill.hooks_row_foreign"), &args)),
        }
    }

    /// `status` 의 이름 칸 — 실행 파일 이름으로 댄다(그 아래 PATH 줄과 같은 낱말).
    fn label(&self) -> &'static str {
        match self.agent {
            Agent::Codex => "codex hooks",
            _ => "agy hooks",
        }
    }
}

/// 이름 칸을 **표시 폭**으로 맞춘다(moai-uzgp). 한글은 한 글자가 두 칸이라 `{:<14}` 로 맞추면
/// 말마다 이 표가 어긋난다 — `text::width` 가 CLI 표와 탐색기가 함께 쓰는 자다.
fn label(what: &str) -> String {
    const WIDE: usize = 14;
    format!("{what}{}", " ".repeat(WIDE.saturating_sub(crate::text::width(what))))
}

/// 고른 에이전트에서 심은 것을 걷는다. **파일은 남긴다** — Claude 는 `claude` 의 등록만 걷고([`claude_uninstall`]),
/// Codex·Antigravity 는 걷을 등록이 없어 손으로 지울 자리를 찍기만 한다(moai-xs2h.v2n, 이 모듈 머리의 "지우지 않는다").
///
/// **고르지 않은 자리에 moai 의 스킬이 남았으면 한 줄로 댄다.** `--agent codex` 로 심은 사람이 맨 `uninstall` 을 부르면
/// Claude 쪽은 "걷을 것이 없다" 고 끝나는데, 그 줄만으로는 `.agents/skills` 가 그대로라는 것이 안 보인다.
///
/// **`only` 를 주면 그 선택 스킬만 걷는다**(2026-10-10 사용자 결정, moai-3r7l.xr1) — `install --without <이름>` 의 다른
/// 이름이고 같은 길([`plant_trees`])을 지난다: 그 디렉터리를 걷고 플러그인을 다시 심는다. 등록과 다른 스킬은 그대로다.
/// 다른 것은 등록 하나다 — 이 저장소의 moai 가 이미 선 범위만 새 판으로 올리고([`refresh`]), 어디에도 없으면 파일만
/// 고친다. 스킬 하나를 걷는 명령이 없던 등록을 세우면 안 된다. 늘 심는 이름은 `--without` 과 같은 한 줄로 거절한다.
pub fn uninstall(ctx: &Ctx, agents: &[Agent], only: &[String], dry_run: bool) -> R<Vec<String>> {
    if !only.is_empty() {
        let pick = Pick { with: Vec::new(), without: only.to_vec() };
        return plant_trees(ctx, None, true, agents, &pick, dry_run);
    }
    let chosen = Chosen::of(agents);
    let place = place(ctx, &Pick::default(), false)?;
    let shared = place.root.join(skill::AGENTS_DIR);
    // moai 가 심는 이름만 댄다 — 그 자리의 다른 스킬은 남의 것이다. **그 자리가 링크로 체크아웃 밖에 닿으면 아무것도
    // 안 댄다**([`outside`]) — moai 는 거기 심지 않으므로(`write_committed`) 거기 선 것은 남의 것이고, 낸 `rm -r` 은 그
    // 링크를 지나 밖의 디렉터리를 지운다.
    let left: Vec<PathBuf> = match outside(&shared, &place.root) {
        Some(_) => Vec::new(),
        // 걷은 스킬(`moai-work`, `.agents` 의 감독)도 댄다 — 옛 판이 심어 둔 그 디렉터리도 moai 의 것이다([`skill::EVER_PLANTED`]).
        None => skill::EVER_PLANTED
            .iter()
            .map(|(n, _)| shared.join(n))
            .filter(|p| std::fs::symlink_metadata(p).is_ok())
            .collect(),
    };
    // 고른 에이전트의 훅 파일 가운데 **moai 가 쓴 것만** 댄다(moai-u5wr.kov) — 남의 훅이 든 파일을 지우라고 하면 그
    // 사람의 훅이 같이 사라진다.
    let root = place.root.clone();
    let hooks_left: Vec<HookFile> = HookFile::chosen(&root, &place.exe, &chosen)
        .into_iter()
        .filter(|h| matches!(h.state(&root), HookState::Current | HookState::Stale))
        .collect();
    let (mut json, claude) = match chosen.claude {
        true => claude_uninstall(ctx, place, dry_run)?,
        false => (serde_json::json!({ "dry_run": dry_run }), Vec::new()),
    };

    if ctx.json {
        if let Some(o) = json.as_object_mut() {
            o.insert("agents".into(), serde_json::json!(chosen.names()));
            o.insert("found".into(), serde_json::json!(chosen.found));
            let left: Vec<String> = left.iter().map(|p| p.display().to_string()).collect();
            o.insert("agents_left".into(), serde_json::json!(left));
            let hooks: Vec<String> = hooks_left.iter().map(|h| h.path.display().to_string()).collect();
            o.insert("hooks_left".into(), serde_json::json!(hooks));
        }
        return super::json_line(&json);
    }

    let lang = ctx.lang();
    let at = shared.display().to_string();
    let mut out: Vec<String> = chosen.found_line(lang).into_iter().collect();
    if !chosen.shared.is_empty() {
        if left.is_empty() {
            out.push(fill(say(lang, "skill.agents_nothing"), &[("dir", &at)]));
        } else {
            out.push(say(lang, "skill.agents_by_hand").to_string());
            out.extend(left.iter().map(|p| format!("  rm -r {}", crate::text::shell_word(&p.display().to_string()))));
        }
        for h in &hooks_left {
            out.push(fill(say(lang, "skill.hooks_by_hand"), &[("agent", h.agent.as_str())]));
            out.push(format!("  rm {}", crate::text::shell_word(&h.path.display().to_string())));
        }
        if chosen.claude {
            out.push(String::new());
        }
    }
    out.extend(claude);
    if chosen.shared.is_empty() && !left.is_empty() {
        out.push(fill(say(lang, "skill.agents_left_hint"), &[("dir", &at)]));
    }
    Ok(out)
}

/// `claude` 에서 이 저장소의 등록을 걷어낸다. **파일은 남긴다.** `--json` 이면 값만, 아니면 사람의 줄만 낸다.
fn claude_uninstall(ctx: &Ctx, place: Place, dry_run: bool) -> R<(serde_json::Value, Vec<String>)> {
    let Place { root, dir, market, .. } = place;
    let clash = clash_of(&market, &dir);
    let target = format!("moai@{market}");
    let installs = installs_here(&target, &root);
    let scopes = scopes_of(&installs);

    // **남의 등록이면 아무것도 부르지 않는다.** 같은 이름이 다른 저장소를
    // 가리키는데 걷으면, 그 저장소의 규칙이 말없이 사라진다.
    let mut plan: Vec<Vec<String>> = Vec::new();
    // `plan` 의 앞 몇 걸음이 moai 플러그인을 범위마다 걷는 것인가 — 뒤는 마켓플레이스 지우기다.
    let mut unplug = 0;
    // 옛 판이 곁에 깐 것을 걷는 걸음과, 사용자 범위라 두고 가는 것([`retire`]).
    let mut retiring = Retired::default();
    if clash.is_none() {
        for &scope in &scopes {
            plan.push(argv(&["plugin", "uninstall", &target, "--scope", scope]));
        }
        unplug = plan.len();
        if known_at(&market).is_some() {
            // 범위를 안 주면 모든 범위에서 걷는다.
            plan.push(argv(&["plugin", "marketplace", "remove", &market]));
        }
        // **moai 를 걷는 그 설치로 잰다** — 장부를 다시 읽어 재던 판은 두 읽기 사이에 `claude` 가 장부를
        // 고쳐 쓰면(옆 세션의 `skill install --scope user`) moai 를 안 걷는 범위의 것까지 걷을 수 있었다.
        retiring = retire(&root, &target, &installs, None);
    }
    let claude = which("claude").is_some();
    let mut steps: Vec<(String, bool)> = Vec::new();
    if !dry_run && claude {
        for a in &plan {
            let ok = run(&root, a);
            steps.push((shown(a), ok));
            // **실패하면 멈춘다.** 플러그인을 못 걷은 채 마켓플레이스를 지우면
            // 걷을 이름이 사라진 설치가 남고, 그때는 도구로 되돌릴 길이 없다.
            if !ok {
                break;
            }
        }
    }
    // **옛 판이 곁에 깐 것은 moai 의 걸음과 따로 센다**([`install`] 과 같은 셈). moai 플러그인을 다 걷었으면 부르고 —
    // 마켓플레이스 지우기가 실패했어도 부른다. 다시 부르면 moai 의 설치로 범위를 재는데 그때는 그 설치가 이미
    // 없다 — 하나가 실패해도 다음 것을 부르고, 실패는 moai 의 결과를 뒤집지 않는다. 못 걷은 것은 손으로 칠 줄로
    // 낸다. moai 플러그인을 못 걷었으면 안 부른다 — 다시 부르면 남은 moai 설치로 범위를 재어 함께 걷는다.
    let unplugged = !dry_run && claude && steps.len() >= unplug && steps[..unplug].iter().all(|(_, ok)| *ok);
    if unplugged {
        retiring.call(&root);
    }
    let failed = steps.iter().any(|(_, ok)| !ok) || clash.is_some() || (!dry_run && !claude && !plan.is_empty());
    if failed {
        super::note_partial();
    }

    if ctx.json {
        return Ok((
            serde_json::json!({
                "dry_run": dry_run,
                "dir": dir.display().to_string(),
                "market": market,
                "planned": plan.iter().map(|a| shown(a)).collect::<Vec<_>>(),
                "steps": steps.iter().map(|(c, ok)| serde_json::json!({"command": c, "ok": ok})).collect::<Vec<_>>(),
                "removed": !dry_run && !failed && !plan.is_empty(),
                "blocked_by": clash.as_ref().map(|p| p.display().to_string()),
                "claude": claude,
                "retired": retiring.json(),
                "undeclared": retiring.undeclared_json(),
                "settings_unread": retiring.unread_json(ctx.lang()),
                "kept": retiring.kept,
            }),
            Vec::new(),
        ));
    }

    let lang = ctx.lang();
    if let Some(other) = &clash {
        let out = vec![
            fill(say(lang, "skill.remove_elsewhere"), &[("market", &market), ("at", &other.display().to_string())]),
            say(lang, "skill.remove_elsewhere_there").to_string(),
        ];
        return Ok((serde_json::Value::Null, out));
    }
    if plan.is_empty() {
        return Ok((serde_json::Value::Null, vec![fill(say(lang, "skill.nothing_to_remove"), &[("market", &market)])]));
    }
    if dry_run || !claude {
        let mut out = vec![match dry_run {
            true => say(lang, "skill.plan_calls").to_string(),
            false => say(lang, "skill.no_claude_by_hand").to_string(),
        }];
        out.extend(plan.iter().map(|a| format!("  {}", shown(a))));
        out.extend(retiring.steps.iter().map(|step| format!("  {}", step.shown())));
        out.extend(retiring.undeclare.iter().map(|u| format!("  {}", u.what(lang))));
        out.extend(retiring.left_lines(lang));
        return Ok((serde_json::Value::Null, out));
    }
    // 한 걸음이라도 실패했으면 "걷었다" 고 말하지 않는다 — 종료 코드만 비영이고
    // 첫 줄이 성공이면 사람은 첫 줄을 믿는다.
    let mut out = vec![match failed {
        true => fill(say(lang, "skill.removed_partly"), &[("market", &market)]),
        false => fill(say(lang, "skill.removed"), &[("market", &market)]),
    }];
    let failed_tail = say(lang, "skill.step_failed");
    let skipped_tail = say(lang, "skill.step_not_called");
    for (cmd, ok) in &steps {
        out.push(format!("  {} {cmd}{}", if *ok { "·" } else { "!" }, if *ok { "" } else { failed_tail }));
    }
    for a in &plan[steps.len()..] {
        out.push(format!("  - {}{skipped_tail}", shown(a)));
    }
    // 안 부른 걸음(`ok` 가 없다)은 moai 를 다 못 걷어 안 부른 것이다.
    for step in &retiring.steps {
        out.push(match step.ok {
            Some(true) => format!("  · {}", step.shown()),
            Some(false) => format!("  ! {}  {}", step.shown(), say(lang, "skill.step_failed_retry")),
            None => format!("  - {}{skipped_tail}", step.shown()),
        });
    }
    out.extend(retiring.undeclare.iter().map(|u| u.line(lang)));
    out.extend(retiring.left_lines(lang));
    out.push(String::new());
    out.push(say(lang, "skill.reopen_to_finish").to_string());
    // **트리가 링크로 체크아웃 밖에 닿으면 남긴 파일로 대지 않는다**([`outside`]) — moai 는 거기 심지 않으므로
    // ([`write_committed`]) 거기 선 것은 남의 것이고, 그 자리(`.claude/moai-plugin/`)를 지우면 링크를 지나 밖을 지운다.
    // `uninstall` 이 `.agents` 를 대지 않는 것과 같은 셈이다.
    if outside(&dir, &root).is_none() {
        out.push(fill(say(lang, "skill.files_left"), &[("dir", skill::DIR)]));
    }
    Ok((serde_json::Value::Null, out))
}

fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

fn shown(args: &[String]) -> String {
    format!("claude {}", args.join(" "))
}

/// PATH 에서 찾아지는 그 이름. 훅에 이름을 적어도 되는지, `claude` 를 부를 수
/// 있는지를 이것이 정한다.
#[cfg(unix)]
fn which(name: &str) -> Option<PathBuf> {
    let out = Command::new("sh").args(["-c", "command -v -- \"$1\"", "sh", name]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let found = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!found.is_empty()).then(|| crate::path::real(Path::new(&found)))
}

/// 유닉스가 아닌 판의 [`which`] — 물을 `sh` 가 없으니 `PATH` 를 제 손으로 훑는다([`super::find_on_path`]).
#[cfg(not(unix))]
fn which(name: &str) -> Option<PathBuf> {
    super::find_on_path(name).map(|p| crate::path::real(&p))
}

/// 훅이 부르는 것이 **실제로 도는 파일.** 이름이면 PATH 에서 찾은 것이고, 경로면
/// 실행할 수 있을 때만 그 자리다.
///
/// 실행할 수 있는가는 [`super::runnable`] 하나가 답한다 — `is_file` 만 보던 판은 실행 권한이
/// 빠진 파일을 "있다" 고 했다. 이름으로 적힌 훅은
/// 찾은 자리를 **함께 보인다** — PATH 의 `moai` 가 남의 moai 여도 훅은 돈다.
///
/// **훅 줄의 앞문과 같은 셈은 아니다**(리뷰 moai-j4ie). 그쪽은 `command -v` 로 묻는데 그 답이
/// 껍데기마다 다르다 — dash 는 있는지만, bash 는 `access(X_OK)` 까지 본다. 여기는 늘 뒤엣것으로
/// 재고, 훅 줄은 그 갈림을 `[ -e ]` 로 메워 두 껍데기에서 같은 자리로 온다(`skill::command`).
fn runs(exe: &str, on_path: Option<&Path>) -> Option<PathBuf> {
    if exe.contains('/') {
        let path = Path::new(exe);
        super::runnable(path).then(|| path.to_path_buf())
    } else if exe == "moai" {
        on_path.map(Path::to_path_buf)
    } else {
        which(exe)
    }
}

/// `claude` 가 플러그인 장부를 두는 자리. **`claude` 가 보는 곳을 그대로 본다** —
/// `CLAUDE_CODE_PLUGIN_CACHE_DIR`, 없으면 `CLAUDE_CONFIG_DIR/plugins`, 없으면
/// `~/.claude/plugins`. `HOME` 만 보던 판은 설정 디렉터리를 옮긴 사람에게 "걷어낼
/// 것이 없다" 고 말하고 0 으로 끝났다 — 훅은 그대로 살아 있는데.
fn plugins_dir() -> Option<PathBuf> {
    let set = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    set("CLAUDE_CODE_PLUGIN_CACHE_DIR")
        .or_else(|| set("CLAUDE_CONFIG_DIR").map(|d| d.join("plugins")))
        .or_else(|| claude_home_here(|k| std::env::var_os(k)).map(|h| h.join(".claude/plugins")))
}

/// 이 플랫폼의 [`claude_home_from`] — `cfg!(windows)` 를 여기 하나에 둬 시험이 플랫폼의 갈래까지 잰다(`home_here` 와 같은
/// 까닭이다).
fn claude_home_here(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    claude_home_from(env, cfg!(windows))
}

/// `claude` 의 집 — **`claude` 가 고르는 차례를 따른다**(리뷰 moai-j9gv.4s3). `claude` 는 `os.homedir()` 로 집을 찾고,
/// 그 자(libuv `uv_os_homedir`)는 Windows 에서 `USERPROFILE` 을 보고 `HOME` 은 안 본다. moai 제 설정의 집
/// ([`crate::user_config::home_from`], `HOME` 이 먼저)으로 찾던 판은 `HOME` 이 따로 선 Windows — 도메인 계정의 Git
/// Bash 가 `HOMEDRIVE`+`HOMEPATH` 로 `HOME=H:\` 를 세운다 — 에서 `claude` 가 안 쓰는 장부를 읽어 "걷어낼 것이 없다"
/// 고 0 으로 끝났다. 유닉스에서는 둘 다 `HOME` 이다. `windows` 는 리눅스에서 그 갈래를 재려고 받는다.
///
/// **하나만 다르다** — `USERPROFILE` 마저 없는 Windows 에서 `claude` 는 계정의 프로필 자리(`GetUserProfileDirectoryW`)로
/// 가지만 moai 는 그 물음을 안 하고 moai 의 집([`crate::user_config::home_from`])으로 물러선다. 환경을 걷어 낸 판에만 서는
/// 자리라 그 값은 묻지 않는다.
fn claude_home_from(env: impl Fn(&str) -> Option<std::ffi::OsString>, windows: bool) -> Option<PathBuf> {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    windows.then(|| set("USERPROFILE")).flatten().or_else(|| crate::user_config::home_from(&env, windows))
}

/// Claude Code 가 Windows 에서 훅을 돌릴 Git Bash(moai-cj4a) — Windows 가 아니면 `None`(줄이 안 선다), Windows 에서
/// 못 찾으면 `Some(None)` 이다. Git Bash 가 없으면 Claude Code 는 훅을 PowerShell 로 띄우고, 심긴 POSIX 줄은 거기서
/// 못 돈다 — 규칙 다섯이 조용히 꺼지니 `status` 가 댄다. 막지는 않는다.
fn git_bash_here() -> Option<Option<PathBuf>> {
    git_bash_from(cfg!(windows), |k| std::env::var_os(k), || which("git"), |p| p.is_file())
}

/// [`git_bash_here`] 의 몸통 — `windows` 와 환경·`git` 찾기·파일 확인을 받아 리눅스에서도 잰다. **Claude Code 가 찾는
/// 차례를 따른다**: `CLAUDE_CODE_GIT_BASH_PATH` 가 서 있으면 그것 하나(없는 파일이면 못 찾은 것) → PATH 의 `git.exe` 가 선 디렉터리의
/// 윗 디렉터리 `bin\bash.exe`(`Git\cmd\git.exe` → `Git\bin\bash.exe`), 같은 디렉터리의 `bash.exe` →
/// `%ProgramFiles%\Git\bin\bash.exe`.
fn git_bash_from(
    windows: bool,
    env: impl Fn(&str) -> Option<std::ffi::OsString>,
    git: impl Fn() -> Option<PathBuf>,
    is_file: impl Fn(&Path) -> bool,
) -> Option<Option<PathBuf>> {
    if !windows {
        return None;
    }
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    // **준 값이 틀리면 다음으로 안 넘어간다**(리뷰 moai-cj4a.zpz) — Claude Code 는 그 변수가 없는 파일을 가리키면 거기서
    // 멈춘다고 읽었다. 다음 후보로 넘어가 `·` 를 대면 사람은 고칠 것을 못 본다. 틀린 경고가 틀린 안심보다 싸다.
    if let Some(given) = set("CLAUDE_CODE_GIT_BASH_PATH") {
        return Some(is_file(&given).then_some(given));
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(dir) = git().as_deref().and_then(Path::parent) {
        candidates.extend(dir.parent().map(|up| up.join("bin").join("bash.exe")));
        candidates.push(dir.join("bash.exe"));
    }
    candidates.extend(set("ProgramFiles").map(|pf| pf.join("Git").join("bin").join("bash.exe")));
    Some(candidates.into_iter().find(|p| is_file(p)))
}

/// `claude` 의 장부 하나. **읽기만** 한다. 쓰는 것은 `claude` 의 몫이다.
fn ledger(name: &str) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(plugins_dir()?.join(name)).ok()?;
    serde_json::from_str(&text).ok()
}

/// 이 이름의 마켓플레이스가 이미 가리키고 있는 자리.
fn known_at(market: &str) -> Option<PathBuf> {
    let all = ledger("known_marketplaces.json")?;
    let at = all.get(market)?.get("installLocation")?.as_str()?;
    Some(PathBuf::from(at))
}

/// 같은 이름이 **남의 자리**를 가리키면 그 자리.
fn clash_of(market: &str, dir: &Path) -> Option<PathBuf> {
    known_at(market).filter(|other| !crate::user_config::same_dir(other, dir))
}

/// 설치 id(`moai@<market>`·옛 판이 곁에 깐 것) 하나의 설치 중 **이 저장소에 드는 것**. `status` 와 걷는
/// 둘(`uninstall`·[`retire`])이 한 자로 잰다.
fn installs_here(id: &str, root: &Path) -> Vec<skill::Install> {
    ledger("installed_plugins.json")
        .map(|l| skill::installs_of(&l, id, |p| crate::user_config::same_dir(Path::new(p), root)))
        .unwrap_or_default()
}

/// 이 저장소 말고 **다른 저장소의 moai**(`moai@<다른 이름>`)가 사용자 범위에 깔려 있는가 — 그러면 사용자
/// 범위의 곁의 것은 그 저장소도 쓴다. 장부를 못 읽으면 모른다 — 두고 가는 쪽으로 읽는다.
fn other_user_moai(target: &str) -> bool {
    let Some(ledger) = ledger("installed_plugins.json") else { return true };
    let Some(plugins) = ledger.get("plugins").and_then(|p| p.as_object()) else { return true };
    plugins.iter().any(|(key, rows)| {
        key.starts_with("moai@")
            && key != target
            && rows
                .as_array()
                .is_some_and(|rows| rows.iter().any(|r| r.get("scope").and_then(|s| s.as_str()) == Some("user")))
    })
}

/// 설치본 곁에 남은 옛 판 디렉터리의 수.
fn stale_copies(installs: &[skill::Install]) -> usize {
    let Some(parent) = installs.first().and_then(|i| Path::new(&i.install_path).parent().map(Path::to_path_buf)) else {
        return 0;
    };
    let live: Vec<&str> = installs.iter().map(|i| i.version.as_str()).collect();
    std::fs::read_dir(parent)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .filter(|e| !live.contains(&e.file_name().to_string_lossy().as_ref()))
                .count()
        })
        .unwrap_or(0)
}

/// 옛 판이 moai 곁에 함께 깔던 한국어 글쓰기 플러그인 둘 — `(설치 id, 옛 판이 더하던 마켓플레이스 저장소)`
/// (moai-lr1s 가 깔았다).
///
/// **이제는 깔지 않고 걷는다**(사용자 결정 moai-vtfu, 2026-10-03). 글은 기본으로 쓰고, moai 가 깐 것은 moai
/// 가 거둔다 — `install` 과 `uninstall` 이 [`retire`] 로 같은 범위를 걷는다. 마켓플레이스(`@` 뒤)는 기계에
/// 두고 간다: `marketplace remove` 는 기계 하나 전체에 걸려, 다른 저장소나 사람이 그것으로 깐 것까지 끊는다.
/// project 범위의 커밋된 설정에 옛 판이 적은 **선언**만 걷는다([`Undeclare`], moai-6ugu).
const RETIRED: [(&str, &str); 2] =
    [("korean-skills@korean-skills", "DaleSeo/korean-skills"), ("humanize-korean@im-not-ai", "epoko77-ai/im-not-ai")];

/// 옛 판의 moai 스킬이 가르치던 글 — 설치본의 `SKILL.md` 에 이것이 있으면 그 설치는 [`RETIRED`] 를 곁에 깐
/// 판이다. v0.1.0 부터 v0.3.0 까지 모든 판의 SKILL.md 가 `korean-skills:humanizer` 를 부르라고 했고, 이 에픽이
/// 그 절을 걷었다(`guide::tests::no_surface_asks_for_the_korean_writing_plugins` 가 새 판에 이 글이 없음을 잰다).
const RETIRED_MARK: &str = "korean-skills:";

/// [`RETIRED`] 를 걷는 걸음 하나 — 무엇을, 어느 범위에서, 그리고 부른 결과.
struct Retire {
    id: &'static str,
    scope: String,
    /// **부르지 않았으면 `None` 이다**(연습, `claude` 가 없거나 moai 를 다 못 걷어 안 부른 `uninstall`).
    /// 결과를 걸음 곁의 목록에 따로 두던 판은 차례로 짝지어, 걸음 하나를 건너뛰는 날이 오면 뒤의 결과가
    /// 모두 남의 id 에 붙을 꼴이었다.
    ok: Option<bool>,
}

impl Retire {
    /// 부를 인자 — 부르는 것과 손으로 칠 줄이 이 하나에서 나온다.
    fn argv(&self) -> Vec<String> {
        argv(&["plugin", "uninstall", self.id, "--scope", &self.scope])
    }

    /// 손으로 칠 한 줄 — 연습과 실패가 같은 글을 낸다.
    fn shown(&self) -> String {
        shown(&self.argv())
    }
}

/// 이번 `--scope` 밖의 범위에 옛 판으로 선 이 저장소의 moai 를 새 판으로 올리는 걸음(사용자 결정 moai-tl3k.jvz) —
/// `install` 만 세우고, 그 범위를 걷기 **전에** 부른다.
///
/// 걷는 문은 "그 범위의 moai 설치본이 옛 판" 이다([`teaches_retired`]). `claude plugin update --scope <범위>` 는
/// 장부의 그 범위 줄만 새 판으로 올려서(claude 2.1.287 로 쟀다), 올리지 않은 범위는 다음 `install` 에서도 옛 판으로
/// 읽혀 그 사이 사람이 손으로 다시 깐 것을 매번 걷었다(리뷰 moai-6ugu.3kw 9번). 올리면 장부가 곧 "옮긴 범위" 의
/// 표식이라 따로 적는 상태가 없다. 이 걸음은 장부만 고치고 커밋된 설정은 안 건드린다(같은 판으로 쟀다).
struct Lift {
    target: String,
    scope: String,
    /// [`Retire::ok`] 와 같다 — 부르지 않았으면 `None`.
    ok: Option<bool>,
}

impl Lift {
    fn argv(&self) -> Vec<String> {
        update_argv(&self.target, &self.scope)
    }

    fn shown(&self) -> String {
        shown(&self.argv())
    }
}

/// 커밋된 설정에서 [`RETIRED`] 의 마켓플레이스 선언 하나를 지우는 걸음(사용자 결정 moai-6ugu.aae) — `claude` 를
/// 안 부르고 moai 가 그 파일을 고친다([`skill::drop_marketplace`] 가 까닭을 든다).
struct Undeclare {
    market: &'static str,
    file: PathBuf,
    /// [`Retire::ok`] 와 같다 — 부르지 않았으면 `None`.
    ok: Option<bool>,
}

impl Undeclare {
    /// 그 파일에서 선언을 지운다. **이미 없으면 이룬 것이다.** 그 파일이 이 마켓의 플러그인을 아직 켜 두었으면
    /// 안 지운다 — 같은 `call` 에서 앞선 `plugin uninstall` 이 실패한 판이고, 선언을 걷으면 켠 플러그인이 출처를
    /// 잃는다. 그래서 계획한 때가 아니라 **지우기 직전에** 다시 읽는다. 읽는 자는 계획할 때와 같다([`read_committed`]) —
    /// 그 사이에 못 읽게 된 파일은 못 지운 것으로 센다.
    fn call(&self, root: &Path) -> bool {
        let Ok(text) = read_committed(&self.file, root) else { return false };
        let Ok(settings) = serde_json::from_str::<serde_json::Value>(&text) else { return false };
        if settings.get("extraKnownMarketplaces").and_then(|m| m.get(self.market)).is_none() {
            return true;
        }
        if !skill::plugins_from(&settings, self.market).is_empty() {
            return false;
        }
        skill::drop_marketplace(&text, self.market)
            .is_some_and(|out| crate::store::write_staged(&self.file, out.as_bytes(), root).is_ok())
    }

    /// 할 일 — 연습이 [`Retire::shown`] 자리에 댄다.
    fn what(&self, lang: crate::i18n::Lang) -> String {
        fill(say(lang, "skill.undeclare_what"), &[("market", self.market), ("file", &self.file.display().to_string())])
    }

    /// 부른 뒤의 줄 — 지웠다·못 지웠다(손으로 지울 자리)·안 불렀다.
    fn line(&self, lang: crate::i18n::Lang) -> String {
        let file = self.file.display().to_string();
        let args = [("market", self.market), ("file", file.as_str())];
        match self.ok {
            Some(true) => fill(say(lang, "skill.undeclared"), &args),
            Some(false) => fill(say(lang, "skill.undeclare_failed"), &args),
            None => format!("  - {}{}", self.what(lang), say(lang, "skill.step_not_called")),
        }
    }
}

/// 걷을 것과, 다른 저장소도 쓰는 줄이라 두고 가는 것.
#[derive(Default)]
struct Retired {
    /// 걷기 전에 올릴 범위 — `install` 만 세운다. `uninstall` 은 moai 를 범위째 걷어 올릴 것이 없다.
    lifts: Vec<Lift>,
    steps: Vec<Retire>,
    /// 커밋된 설정의 선언을 지우는 걸음 — 플러그인 걸음 **뒤에** 부른다.
    undeclare: Vec<Undeclare>,
    /// 사용자 범위라 두고 가는 설치 id — 사람 출력은 손으로 걷는 줄을 함께 댄다.
    kept: Vec<&'static str>,
    /// 문이 열렸는데 못 읽은 커밋된 설정 — 자리와 까닭([`retire`]). 어느 선언이 있는지 몰라 걸음은 안 세우고, 손으로
    /// 볼 자리로 댄다(사용자 결정 2026-10-05, moai-ml0d.que 2번).
    unread: Option<crate::store::Unread>,
}

impl Retired {
    /// 걸음마다 `claude` 를 부르고 결과를 그 걸음에 적는다 — **하나가 실패해도 다음 것을 부른다.** 올리기가 맨
    /// 앞이고 선언 지우기는 맨 뒤다 — `plugin uninstall --scope project` 가 그 파일의 `enabledPlugins` 줄을 걷어야
    /// 선언이 빈다.
    ///
    /// **못 올린 범위는 안 걷는다**(사용자 결정 moai-tl3k.jvz). 그 범위의 moai 는 옛 판 그대로라 다음 `install` 이 같은
    /// 문으로 다시 재어 올리기부터 다시 한다. 걷고 나면 옛 판이 남아, 올리기가 될 때까지 그 사이 다시 깐 것을 매번 걷는다.
    fn call(&mut self, root: &Path) {
        for lift in &mut self.lifts {
            lift.ok = Some(run(root, &lift.argv()));
        }
        let lifts = &self.lifts;
        let stuck = |scope: &str| lifts.iter().any(|l| l.scope == scope && l.ok == Some(false));
        for step in self.steps.iter_mut().filter(|s| !stuck(s.scope.as_str())) {
            step.ok = Some(run(root, &step.argv()));
        }
        // 선언은 늘 project 범위의 것이다([`retire`]) — project 를 못 올렸으면 그것도 안 지운다.
        for step in self.undeclare.iter_mut().filter(|_| !stuck("project")) {
            step.ok = Some(step.call(root));
        }
    }

    /// `--json` 의 `lifted` — 올린 범위마다 명령과 결과. `ok` 는 `retired` 와 같은 셈이다.
    fn lifted_json(&self) -> Vec<serde_json::Value> {
        self.lifts.iter().map(|l| serde_json::json!({"scope": l.scope, "command": l.shown(), "ok": l.ok})).collect()
    }

    /// `--json` 의 `retired` — 걸음마다 명령과 결과. 부르지 않은 걸음은 `ok` 가 `null` 이다.
    fn json(&self) -> Vec<serde_json::Value> {
        self.steps
            .iter()
            .map(|step| serde_json::json!({"id": step.id, "scope": step.scope, "command": step.shown(), "ok": step.ok}))
            .collect()
    }

    /// `--json` 의 `undeclared` — 선언마다 이름·파일·결과. `ok` 는 `retired` 와 같은 셈이다.
    fn undeclared_json(&self) -> Vec<serde_json::Value> {
        self.undeclare
            .iter()
            .map(|u| serde_json::json!({"marketplace": u.market, "file": u.file.display().to_string(), "ok": u.ok}))
            .collect()
    }

    /// `--json` 의 `settings_unread` — 못 읽은 설정의 자리와 까닭. `kind`·`said` 는 `show` 의 `journal_error` 와 같은
    /// 꼴이다(`permission`·`failed`·`outside`). 다 읽었거나 문이 안 열렸으면 `null` 이다.
    fn unread_json(&self, lang: crate::i18n::Lang) -> serde_json::Value {
        self.unread.as_ref().map_or(
            serde_json::Value::Null,
            |u| serde_json::json!({"file": u.at.display().to_string(), "kind": u.kind(), "said": u.said(lang)}),
        )
    }

    /// 사람 손에 두고 가는 것마다 한 줄 — 못 읽은 설정과, 다른 저장소도 쓰는 사용자 범위의 설치. 연습·실행·
    /// `uninstall` 이 같은 글을 낸다.
    fn left_lines(&self, lang: crate::i18n::Lang) -> impl Iterator<Item = String> + '_ {
        let markets: Vec<&str> = RETIRED.iter().map(|(id, _)| market_of(id)).collect();
        let unread = self.unread.as_ref().map(move |u| {
            let file = crate::text::one_line(&u.at.display().to_string());
            fill(
                say(lang, "skill.settings_unread"),
                &[("file", &file), ("why", &u.said(lang)), ("markets", &markets.join(", "))],
            )
        });
        unread
            .into_iter()
            .chain(self.kept.iter().map(move |id| fill(say(lang, "skill.kept_for_others"), &[("id", id)])))
    }
}

/// 장부에 적힌 범위를 한 번씩 — 적힌 차례대로.
///
/// **범위마다 한 번만 부른다.** 장부에 같은 범위 줄이 겹치면 같은 걷기를 두 번 부르고, 둘째는 이미 걷힌
/// 것이라 실패한다 — `uninstall` 에서는 그 실패가 "실패하면 멈춘다" 에 걸려 마켓플레이스가 안 지워진다.
/// 장부는 `claude` 의 것이라 고치지 않고, 읽은 쪽에서 겹침을 걷는다.
fn scopes_of(installs: &[skill::Install]) -> Vec<&str> {
    let mut scopes: Vec<&str> = Vec::new();
    for i in installs {
        if !scopes.contains(&i.scope.as_str()) {
            scopes.push(&i.scope);
        }
    }
    scopes
}

/// 이 설치본이 [`RETIRED`] 를 곁에 깐 옛 판인가 — 설치본(`installPath`)의 moai 스킬이 [`RETIRED_MARK`] 를
/// 가르친다. **설치본을 못 읽으면 아니다** — 걷기는 되돌리기 어려워, 모르는 것은 남기는 쪽으로 읽는다.
fn teaches_retired(install: &skill::Install) -> bool {
    std::fs::read_to_string(Path::new(&install.install_path).join("skills/moai/SKILL.md"))
        .is_ok_and(|text| text.contains(RETIRED_MARK))
}

/// 옛 판이 곁에 깐 것을 걷는 걸음(사용자 결정 moai-vtfu.dvk). `installs` 는 **이 저장소의 moai(`target`)의
/// 설치**고, 부르는 쪽이 저 쓸 값을 그대로 건넨다 — `uninstall` 은 moai 를 걷는 그 설치를, `install` 은
/// 등록하기 전의 설치를. `registering` 은 `install` 이 등록하는 범위다 — 그 밖의 옛 판 범위는 걷기 전에 새 판으로
/// 올린다([`Lift`]). 등록하는 범위는 등록이 올린다. `uninstall` 은 `None` 이다.
///
/// 장부는 누가 깔았는지 안 적으니 셋이 겹칠 때만 "moai 가 깐 것" 으로 읽는다(사용자 결정 둘째 판).
/// - **그 범위에 선 moai 설치본이 옛 판이다**([`teaches_retired`]). 옛 `install` 은 moai 와 같은 범위·자리에
///   깔았다. 새 판으로 한 번 옮겨 간 범위는 다시 안 걷는다 — 그 뒤 사람이 손으로 깐 것을 매 `install` 마다
///   걷던 판을 막는다. `install` 이 걷는 범위는 새 판으로 올라가므로(이번 `--scope` 는 등록이, 그 밖은 [`Lift`]
///   가 올린다) 범위당 한 번이 선다. 빈 데가 하나 있다 — 이번 `--scope` 는 등록이 된 것으로 세는데, `plugin
///   install` 은 이미 선 설치에 0 을 내고 판을 안 올린다(claude 2.1.287 로 쟀다). 거기서 `update` 만 실패하면 그
///   범위는 옛 판인 채 걷히고 다음 `install` 이 또 걷는다. 대가로 걷기가 실패한 채 그 범위가 올라가면 다음
///   `install` 은 다시 안 걷는다 — 손으로 칠 줄은 그때 낸다
/// - **그 범위·자리에 그 플러그인이 서 있다**
/// - **마켓플레이스가 옛 판이 더하던 저장소를 가리킨다**([`skill::market_repo`] — 대소문자와 주소 꼴은 가리지
///   않는다). 다른 출처(포크)를 가리키거나 그 이름을 모르면 걷지 않는다 — 옛 `install` 도 그때는 안 깔았다
///
/// **사용자 범위의 설치는 다른 저장소의 moai 가 사용자 범위에 서 있으면 둔다** — 그 줄은 기계에 하나라 그
/// 저장소의 옛 판도 그것을 함께 깔았다. 가리지 않던 판은 한 저장소의 걷기로 다른 저장소의 두 플러그인까지
/// 지웠다(리뷰 moai-5wk4.76z).
///
/// **옛 판이 선 범위가 project 면 커밋된 `.claude/settings.json` 의 마켓플레이스 선언도 걷는다**(사용자 결정
/// moai-6ugu.aae) — 같은 문 뒤에서, 그 파일에 적힌 출처가 옛 판의 것이고 그 파일이 이 마켓의 다른 플러그인을
/// 안 켜 두었을 때만([`Undeclare`]).
fn retire(root: &Path, target: &str, installs: &[skill::Install], registering: Option<&str>) -> Retired {
    let old: Vec<skill::Install> = installs.iter().filter(|i| teaches_retired(i)).cloned().collect();
    let mut out = Retired::default();
    if old.is_empty() {
        return out;
    }
    let scopes = scopes_of(&old);
    let known = ledger("known_marketplaces.json");
    let shared = other_user_moai(target);
    for (id, repo) in RETIRED {
        let market = market_of(id);
        if !known.as_ref().and_then(|k| skill::market_repo(k, market)).is_some_and(|at| at.eq_ignore_ascii_case(repo)) {
            continue;
        }
        let theirs = installs_here(id, root);
        for scope in &scopes {
            if !theirs.iter().any(|i| i.scope == *scope) {
                continue;
            }
            if *scope == "user" && shared {
                out.kept.push(id);
            } else {
                out.steps.push(Retire { id, scope: scope.to_string(), ok: None });
            }
        }
    }
    // **걷을 것이 없는 옛 판 범위도 올린다** — 안 올리면 문이 열린 채라, 사람이 그 범위에 다시 깐 것을 다음
    // `install` 이 걷는다. 출처가 옛 판의 것이 아니어서 아무것도 안 걷는 판도 같은 셈으로 올린다. **두고 간 것이
    // 있는 사용자 범위는 안 올린다**(리뷰 moai-tl3k.wx7 2번) — 올리면 문이 닫혀, 다른 저장소의 moai 가 빠진 뒤에도
    // 이 저장소가 그 범위를 다시는 안 걷는다. 옛 판으로 두면 그때 한 번 걷는다.
    if let Some(here) = registering {
        out.lifts = scopes
            .iter()
            .filter(|s| **s != here && !(**s == "user" && !out.kept.is_empty()))
            .map(|s| Lift { target: target.to_string(), scope: s.to_string(), ok: None })
            .collect();
    }
    // **project 범위면 커밋된 설정의 선언도 걷는다**(사용자 결정 moai-6ugu.aae). 옛 `install --scope project` 는
    // `marketplace add <저장소> --scope project` 로 그 파일에 선언을 적었고, `plugin uninstall` 은 그것을 남긴다.
    // 출처는 그 파일에 적힌 것으로 잰다. 그 파일이 이 마켓의 플러그인을 켜 두었으면 그것이 이번에 project 에서
    // 걷는 바로 그 플러그인일 때만 걷는다 — 다른 것을 켜 두었으면 그 선언은 이제 그것의 것이다. 못 읽는 파일에는
    // 걸음을 안 세운다 — 어느 출처를 선언했는지 모른다.
    //
    // **없는 파일은 조용히, 있는데 못 읽는 파일은 한 줄로 댄다**(사용자 결정 2026-10-05, 리뷰 moai-ml0d.que 2번).
    // 체크아웃 밖 링크·`.git`·FIFO·권한이 그 자리다. 말없이 넘기면 등록이 이 범위를 새 판으로 올려 문이 닫히고, 다음
    // `install` 도 그 파일을 다시 안 재 — `claude` 는 그 선언을 링크 너머로 계속 읽는데 아무도 그것을 안 댄다. init 이
    // 못 읽는 파일을 자리와 까닭으로 대는 것과 같은 결이다. 글로 적힌 것을 못 푸는 JSON 은 전처럼 조용하다.
    if !scopes.contains(&"project") {
        return out;
    }
    let file = root.join(".claude/settings.json");
    let text = match read_committed(&file, root) {
        Ok(text) => text,
        Err(crate::held::Fell::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => return out,
        Err(fell) => {
            out.unread = Some(crate::store::Unread { root: root.to_path_buf(), at: file, why: fell.into() });
            return out;
        }
    };
    let Ok(settings) = serde_json::from_str::<serde_json::Value>(&text) else { return out };
    for (id, repo) in RETIRED {
        let market = market_of(id);
        if !skill::declared_repo(&settings, market).is_some_and(|at| at.eq_ignore_ascii_case(repo)) {
            continue;
        }
        let going = out.steps.iter().any(|s| s.id == id && s.scope == "project");
        if skill::plugins_from(&settings, market).iter().any(|p| !(going && p == id)) {
            continue;
        }
        out.undeclare.push(Undeclare { market, file: file.clone(), ok: None });
    }
    out
}

/// 스킬 자리 `skills` 에 **지금 심긴** 선택 스킬 — [`skill::OPTIONAL`] 의 차례로(moai-3r7l.ey2). 고른 것은 어디에도 안
/// 적으니(2026-10-10 사용자 결정) 이것이 "고른 것" 의 답이고, `install`·`skill status`·[`stale_trees`]·`init` 이 이 하나로
/// 잰다 — 읽는 자가 둘이면 `install` 이 심는 것과 알림이 바라는 것이 갈린다.
///
/// - **그 이름의 디렉터리에 moai 가 심는 머리의 `SKILL.md` 가 서면 심긴 것이다**([`headed`]) — 머리는 [`ours`] 가 남은
///   디렉터리를 알아보는 그 자다. 곁에 사람의 메모가 있어도 심긴 것이다 — 다시 심는 것은 moai 의 파일을 덮을 뿐이다
/// - **읽는 것은 [`read_committed`] 하나다** — 보통 파일만, 체크아웃 안에서만. 못 읽는 자리는 안 심긴 것으로 읽는다
/// - 그 자리가 링크로 체크아웃 밖에 닿으면([`outside`]) 아무것도 안 심긴 것이다 — moai 는 거기 안 심는다
pub(crate) fn optional_in(skills: &Path, root: &Path) -> Vec<&'static str> {
    if outside(skills, root).is_some() {
        return Vec::new();
    }
    skill::optional_names()
        .filter(|name| read_committed(&skills.join(name).join("SKILL.md"), root).is_ok_and(|text| headed(&text, name)))
        .collect()
}

/// 이 체크아웃의 두 트리 어디든 지금 심긴 선택 스킬 — `init` 의 고르는 상자가 미리 켜 두는 값이다([`optional_in`],
/// moai-3r7l.ocn). 심긴 것을 끈 채 보이면 그대로 Enter 친 사람이 그것을 걷는다.
pub(crate) fn planted_optional(root: &Path) -> Vec<&'static str> {
    let (claude, agents) =
        (optional_in(&root.join(skill::DIR).join("skills"), root), optional_in(&root.join(skill::AGENTS_DIR), root));
    skill::optional_names().filter(|n| claude.contains(n) || agents.contains(n)).collect()
}

/// `--json` 의 `optional`·`agents_optional` — 그 트리에 이번 실행 뒤 심겨 있을 선택 스킬(`planted`)과 이번에 걷는 것
/// (`removed`). 걷는 것은 그 트리의 남은 디렉터리([`leftovers`]) 가운데 선택 스킬이고, 연습이면 걷을 것(`planned`)을,
/// 실행이면 걷은 것(`removed`)을 센다 — 사람의 파일이 들어 남긴 것(`foreign`)은 안 센다. 처지는 곁의 `leftovers` 가 댄다.
///
/// `held` 는 걷으라고 했지만 사람의 파일이 들어 못 걷은 것이다 — 이름·자리·옮길 파일(`files`, 그 디렉터리에서 센 자리)이다.
/// 짓기 전에 잰 것([`Pick::kept`])은 `planted` 에도 서고, 지우기 바로 앞에서야 사람의 것으로 드러난 것([`Leftover::remove`])은
/// 트리가 이미 그것 없이 쓰였으니 `planted` 에 안 선다. **세 배열은 늘 선다.**
fn optional_json(planted: &[&str], held: &[Held], left: &[Leftover]) -> serde_json::Value {
    let removed: Vec<&str> = left
        .iter()
        .filter(|l| skill::is_optional(l.name) && matches!(l.state, Left::Planned | Left::Removed))
        .map(|l| l.name)
        .collect();
    let held: Vec<serde_json::Value> =
        held.iter().chain(left.iter().filter_map(|l| l.held.as_ref())).map(Held::json).collect();
    serde_json::json!({ "planted": planted, "removed": removed, "held": held })
}

/// 걷으라고 했지만 사람의 파일이 들어 못 걷는 선택 스킬 하나 — 그 디렉터리에 moai 의 머리로 선 `SKILL.md` 가 있어 Claude 는
/// 그것을 그대로 스킬로 읽는다([`Pick::kept`]).
struct Held {
    name: &'static str,
    dir: PathBuf,
    /// moai 가 안 쓴 것 — 그 디렉터리에서 센 자리다. 디렉터리 자신이 링크면 빈다(그때는 디렉터리를 댄다).
    files: Vec<PathBuf>,
}

impl Held {
    /// 스킬 자리 `skills` 의 `name` 이 moai 의 머리로 섰는데 moai 가 걷을 꼴이 아니면([`ours`]) 그것이다.
    fn of(skills: &Path, name: &'static str, root: &Path) -> Option<Held> {
        let dir = skills.join(name);
        let known = skill::EVER_PLANTED.iter().find(|(n, _)| *n == name)?.1;
        if ours(&dir, name, known, root).is_some()
            || !read_committed(&dir.join("SKILL.md"), root).is_ok_and(|text| headed(&text, name))
        {
            return None;
        }
        Some(Held { name, files: strangers(&dir, known), dir })
    }

    fn json(&self) -> serde_json::Value {
        let files: Vec<String> = self.files.iter().map(|f| f.display().to_string()).collect();
        serde_json::json!({ "name": self.name, "path": self.dir.display().to_string(), "files": files })
    }

    fn line(&self, lang: crate::i18n::Lang) -> String {
        let dir = crate::text::shell_word(&self.dir.display().to_string());
        let files = match self.files.is_empty() {
            true => dir.clone(),
            false => self
                .files
                .iter()
                .map(|f| crate::text::shell_word(&f.display().to_string()))
                .collect::<Vec<_>>()
                .join(", "),
        };
        fill(say(lang, "skill.optional_held"), &[("name", self.name), ("dir", &dir), ("files", &files)])
    }
}

/// 디렉터리 `dir` 안에서 moai 가 그 스킬에 심던 파일(`known`)도 디렉터리도 아닌 것 — `dir` 에서 센 자리로, 이름 차례로.
/// 링크는 따라가지 않는다. `dir` 자신이 링크면 빈다.
fn strangers(dir: &Path, known: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return found;
    }
    let mut walk = vec![dir.to_path_buf()];
    while let Some(at) = walk.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(dir).unwrap_or(&path).to_path_buf();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => walk.push(path),
                Ok(kind) if kind.is_file() && known.iter().any(|k| rel == Path::new(k)) => {}
                _ => found.push(rel),
            }
        }
    }
    found.sort();
    found
}

/// 그 트리에 심는 선택 스킬을 대는 한 줄 — 없으면 안 선다.
fn optional_line(lang: crate::i18n::Lang, planted: &[&str]) -> Option<String> {
    (!planted.is_empty()).then(|| fill(say(lang, "skill.optional_planted"), &[("names", &planted.join(", "))]))
}

/// 고른 스킬 `skills`([`skill::picked`]) 가운데 선택 스킬의 이름.
fn optional_of(skills: &[&skill::Skill]) -> Vec<&'static str> {
    skills.iter().map(|s| s.name).filter(|n| skill::is_optional(n)).collect()
}

/// `SKILL.md` 의 글 `text` 가 moai 가 스킬 `name` 에 심는 머리로 여는가 — `---` 다음 줄이 `name: <이름>` 이다. 줄 끝은
/// `\r\n` 이어도 된다(`core.autocrlf` 로 받은 체크아웃, [`planted_as`]).
fn headed(text: &str, name: &str) -> bool {
    let mut lines = text.lines();
    lines.next() == Some("---") && lines.next() == Some(format!("name: {name}").as_str())
}

/// 트리 `files`(`under` 밑의 `<이름>/…`)가 심는 스킬 이름 — 같은 이름이 여러 번 설 수 있다(`contains` 로만 쓴다).
fn planted_names<'a>(files: &'a [(PathBuf, String)], under: &str) -> Vec<&'a str> {
    files.iter().filter_map(|(p, _)| p.strip_prefix(under).ok()?.components().next()?.as_os_str().to_str()).collect()
}

/// 옛 판이 심고 이 판은 안 심는 스킬 디렉터리 하나(moai-six5.1xz).
struct Leftover {
    dir: PathBuf,
    /// 그 스킬의 이름과 moai 가 그 안에 심던 파일([`skill::EVER_PLANTED`]) — 지우기 바로 앞에서 이것으로 다시 잰다
    /// ([`Leftover::remove`]).
    name: &'static str,
    known: &'static [&'static str],
    state: Left,
    /// 사람의 것이 들어 남긴 선택 스킬인데 moai 의 머리가 서 있어 Claude 가 그대로 읽는 꼴([`Held::of`]) — 짓기 전에 잰
    /// 것은 [`Pick::kept`] 가 심는 셈에 남기니, 여기 서는 것은 지우기 바로 앞에서야 그렇게 드러난 것(경합)이다.
    held: Option<Held>,
}

/// 남은 디렉터리의 처지 — `--json` 의 `state` 다.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Left {
    /// moai 가 심은 꼴이 아니다([`ours`]) — 손대지 않고 한 줄로 댄다.
    Foreign,
    /// moai 가 심은 꼴이고 아직 안 지웠다 — 연습이 내는 처지다.
    Planned,
    Removed,
    /// 지우다 멈췄다 — 손으로 지울 줄을 낸다.
    Failed,
}

impl Leftover {
    /// `--json` 의 한 칸 — 자리와 처지(`removed`·`failed`·`planned`·`foreign`).
    fn json(&self) -> serde_json::Value {
        let state = match self.state {
            Left::Foreign => "foreign",
            Left::Planned => "planned",
            Left::Removed => "removed",
            Left::Failed => "failed",
        };
        serde_json::json!({ "path": self.dir.display().to_string(), "state": state })
    }

    /// 사람의 한 줄. 연습이면 지울 것을 댄다.
    fn line(&self, lang: crate::i18n::Lang) -> String {
        if let Some(held) = &self.held {
            return held.line(lang);
        }
        let dir = crate::text::shell_word(&self.dir.display().to_string());
        // 선택 스킬은 이 판이 안 심는 것이 아니라 고른 사람이 뺀 것이다(moai-3r7l) — 같은 길로 걷되 까닭을 달리 댄다.
        let text = match (skill::is_optional(self.name), self.state) {
            (false, Left::Foreign) => say(lang, "skill.leftover_foreign"),
            (false, Left::Planned) => say(lang, "skill.leftover_plan"),
            (false, Left::Removed) => say(lang, "skill.leftover_removed"),
            (false, Left::Failed) => say(lang, "skill.leftover_failed"),
            (true, Left::Foreign) => say(lang, "skill.optional_foreign"),
            (true, Left::Planned) => say(lang, "skill.optional_plan"),
            (true, Left::Removed) => say(lang, "skill.optional_removed"),
            (true, Left::Failed) => say(lang, "skill.optional_failed"),
        };
        fill(text, &[("dir", &dir)])
    }

    /// `skill status` 의 한 줄 — 걷을 꼴은 `install` 이 걷는다고 댄다. 나머지는 [`Leftover::line`] 그대로다(`status` 는
    /// 안 지우니 `Foreign` 뿐이다 — 왜 남겼는지까지 그 글이 댄다).
    fn status_line(&self, lang: crate::i18n::Lang) -> String {
        match self.state {
            Left::Planned => format!("  ! {}", self.line(lang)),
            _ => self.line(lang),
        }
    }

    /// 지운다 — 파일을 하나씩, 그 뒤 빈 디렉터리를 깊은 것부터. 통째로 지우지 않는다(`remove_dir_all`).
    ///
    /// - **지우기 바로 앞에서 다시 잰다**([`ours`]) — [`leftovers`] 가 잰 뒤 트리 한 벌을 fsync 하며 쓰는 동안 사람이 그 안에
    ///   파일을 두었으면 이제 남의 것이라 안 지운다. 훅 파일을 쓰기 바로 앞에서 다시 판정하는 것과 같은 까닭이다(리뷰
    ///   moai-dj4j.n9y). 그사이 디렉터리가 통째로 사라졌으면 걷힌 것이다
    /// - **`SKILL.md` 는 다른 파일과 하위 디렉터리가 다 지워진 뒤에야 지운다** — 그것이 이 디렉터리를 moai 의 것으로
    ///   알아보는 머리다. 먼저 지우고 다른 자리에서 멈추면 다음 `install` 이 남은 것을 남의 것으로 읽어 영영 안 걷는다.
    ///   하위 디렉터리를 머리와 같은 걸음에서 지우던 판은 그 `rmdir` 이 실패하면 머리 없는 트리를 남겼다(리뷰
    ///   moai-ybns.451.fbh)
    /// - **머리 다음은 그 디렉터리 하나다.** 그것만 못 지우면(위 디렉터리에 쓸 권한이 없다) 빈 디렉터리가 남는데, [`ours`] 가
    ///   빈 디렉터리만 든 트리를 moai 의 것으로 받아 다음 `install` 이 마저 걷는다
    /// - **다른 파일은 하나가 실패해도 나머지를 다 해 본다.** 그사이 사라진 것은 지운 것으로 친다 — 옆 세션의 `install` 이
    ///   먼저 걷었다
    fn remove(&mut self, root: &Path) {
        if self.state != Left::Planned {
            return;
        }
        if std::fs::symlink_metadata(&self.dir).is_err() {
            self.state = Left::Removed;
            return;
        }
        let Some((files, dirs)) = ours(&self.dir, self.name, self.known, root) else {
            // **잰 뒤에 사람의 파일이 들었다**(리뷰 moai-3r7l.4qq) — 트리는 이미 그것 없이 썼으니 심는 셈에 되돌릴 수 없다.
            // 안 걷었다고, 무엇을 옮기면 걷히는지를 [`Held`] 의 줄로 댄다. 다음 맨 `install` 이 그것을 심긴 것으로 읽어
            // (`optional_in`) 트리와 매니페스트를 도로 맞춘다.
            self.state = Left::Foreign;
            if skill::is_optional(self.name) {
                self.held = self.dir.parent().and_then(|skills| Held::of(skills, self.name, root));
            }
            return;
        };
        let head = self.dir.join("SKILL.md");
        let (heads, rest): (Vec<PathBuf>, Vec<PathBuf>) = files.into_iter().partition(|f| *f == head);
        let gone = |r: std::io::Result<()>| r.is_ok() || r.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        // `dirs` 는 깊은 것부터라 이 디렉터리 자신이 맨 뒤다.
        let (inner, top) = dirs.split_at(dirs.len().saturating_sub(1));
        let mut stuck = rest.iter().filter(|f| !gone(std::fs::remove_file(f))).count();
        // 하위 디렉터리는 깊은 것부터라 하나가 멈추면 그 위도 못 지운다 — 거기서 멈춘다.
        if stuck == 0 && !inner.iter().all(|d| gone(std::fs::remove_dir(d))) {
            stuck = 1;
        }
        if stuck == 0 {
            stuck = heads.iter().filter(|f| !gone(std::fs::remove_file(f))).count();
        }
        if stuck == 0 {
            stuck = top.iter().filter(|d| !gone(std::fs::remove_dir(d))).count();
        }
        self.state = if stuck == 0 { Left::Removed } else { Left::Failed };
    }
}

/// 스킬 자리 `skills` 에 남은, 이번 트리가 안 심는 moai 의 스킬 디렉터리들 — [`skill::EVER_PLANTED`] 의 차례로. 아무것도 안
/// 지운다. **그 자리가 링크로 체크아웃 밖에 닿으면 아무것도 안 댄다**([`outside`]) — moai 는 거기 안 심는다.
///
/// **두 트리가 한 자리에 닿으면 어느 트리든 이 판이 심는 이름은 안 댄다**([`one_place`], 리뷰 moai-ybns.451.a3o).
/// `.agents/skills -> ../.claude/moai-plugin/skills` 처럼 한쪽이 체크아웃 안의 링크로 다른 쪽을 가리키면, `.agents` 의
/// 트리가 안 심는 감독 스킬은 Claude 의 트리가 심은 것이다. `planting` 만 보던 판은 `--agent codex` 하나로 그것을 "이 판이
/// 안 심는 스킬" 로 걷어, 새 Claude 세션이 `/moai-supervise` 를 잃었다(링크가 거꾸로여도 같다). Claude 의 트리는
/// [`skill::NAMES`] 와 이번에 심을 선택 스킬 `kept`(moai-3r7l)를 심으니 둘을 합친 것이 그 목록이다. 두 트리가 한 자리면
/// `kept` 는 어느 트리에서 재도 같다 — 같은 디렉터리를 읽는다([`optional_in`]).
///
/// **`--without` 으로 뺀 선택 스킬도 여기서 걷힌다**(moai-3r7l) — 이번 트리가 안 심는 moai 의 스킬이라는 것이 같고, 사람의
/// 파일이 든 디렉터리를 남기는 금도 같다. 화면의 글만 갈린다([`Leftover::line`]).
fn leftovers(skills: &Path, planting: &[&str], kept: &[&str], root: &Path) -> Vec<Leftover> {
    if outside(skills, root).is_some() {
        return Vec::new();
    }
    let (agents, claude) = (root.join(skill::AGENTS_DIR), root.join(skill::DIR).join("skills"));
    let shared = one_place(skills, &agents) && one_place(skills, &claude);
    skill::EVER_PLANTED
        .iter()
        .filter(|(name, _)| !planting.contains(name))
        .filter(|(name, _)| !(shared && (skill::NAMES.contains(name) || kept.contains(name))))
        .filter_map(|&(name, known)| {
            let dir = skills.join(name);
            std::fs::symlink_metadata(&dir).ok()?;
            let state = match ours(&dir, name, known, root) {
                Some(_) => Left::Planned,
                None => Left::Foreign,
            };
            Some(Leftover { dir, name, known, state, held: None })
        })
        .collect()
}

/// 두 자리가 링크를 다 푼 뒤 같은 곳인가 — [`outside`] 와 같은 자로 푼다. 아직 없는 조각은 있는 조상까지 풀고 붙이니
/// 둘 다 없어도 철자로 견준다.
fn one_place(a: &Path, b: &Path) -> bool {
    let landed = |p: &Path| crate::path::real_prefix(&crate::path::lexical(p));
    landed(a) == landed(b)
}

/// 디렉터리 `dir` 이 **moai 가 심은 꼴 그대로인가** — 그렇다면 지울 파일과 디렉터리(깊은 것부터)다.
///
/// 사람의 것을 지우지 않으려고 셋을 다 본다. 하나라도 어긋나면 `None` 이고 그 디렉터리는 통째로 남는다. **글은 견주지
/// 않는다** — 옛 판마다 글이 달라 견줄 원본이 없다. 사람이 고친 `SKILL.md` 도 걷힌다: 심는 스킬의 글을 다음 `install` 이
/// 덮어쓰는 것과 같은 셈이다.
///
/// - **링크가 아닌 디렉터리**이고 그 안도 디렉터리와 보통 파일뿐이다 — 링크를 따라 지우면 링크 너머의 것이 사라진다
/// - **파일이 모두 moai 가 그 스킬에 심던 것**이다([`skill::EVER_PLANTED`]) — 사람이 곁에 둔 메모 하나가 있어도 안 지운다
/// - **`SKILL.md` 머리가 그 이름이다**(`---` 다음 줄이 `name: <이름>`) — moai 가 심는 글은 모두 이 머리로 연다. 줄 끝은
///   `\r\n` 이어도 된다 — `core.autocrlf` 로 받은 체크아웃은 커밋된 글을 그렇게 푼다. **파일이 하나도 없으면 머리를 안
///   본다** — 지우다 맨 위 디렉터리에서 멈춘 자리라(리뷰 moai-ybns.451.fbh), 머리를 따지면 영영 남의 것으로 남는다
fn ours(dir: &Path, name: &str, known: &[&str], root: &Path) -> Option<(Vec<PathBuf>, Vec<PathBuf>)> {
    if !std::fs::symlink_metadata(dir).ok()?.is_dir() {
        return None;
    }
    let (mut files, mut dirs, mut walk) = (Vec::new(), vec![dir.to_path_buf()], vec![dir.to_path_buf()]);
    while let Some(at) = walk.pop() {
        for entry in std::fs::read_dir(&at).ok()? {
            let entry = entry.ok()?;
            let (path, kind) = (entry.path(), entry.file_type().ok()?);
            if kind.is_dir() {
                dirs.push(path.clone());
                walk.push(path);
            } else if kind.is_file()
                && known.iter().any(|k| path.strip_prefix(dir).is_ok_and(|rel| rel == Path::new(k)))
            {
                files.push(path);
            } else {
                return None;
            }
        }
    }
    // 파일이 하나도 없으면 머리를 안 본다 — 빈 디렉터리만 든 트리는 [`Leftover::remove`] 가 머리까지 지우고 맨 위
    // 디렉터리에서 멈춘 자리다. 거기 사람의 것은 없다.
    if !files.is_empty() && !headed(&read_committed(&dir.join("SKILL.md"), root).ok()?, name) {
        return None;
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    Some((files, dirs))
}

/// 심긴 글 `text` 가 이 판이 심을 글 `want` 와 같은가 — **줄 끝이 `\r\n` 이어도 같다**(moai-9s9s.x3n).
///
/// `core.autocrlf` 로 받은 체크아웃은 커밋된 글을 `\r\n` 으로 푼다. [`ours`] 는 그 머리를 moai 의 것으로 받는데, 낡았는가를
/// 재는 둘([`stale_trees`] 의 `skills_stale` 알림과 `skill status` 의 `.agents` 줄)은 바이트째 견줘, 그런 클론에서는
/// 다시 심어도 체크아웃이 같은 `\r\n` 으로 되돌려 알림이 영영 안 걷혔다. 셋이 한 자로 재도록 둘은 이 하나를 부른다.
/// 거꾸로(`want` 쪽의 `\r`)는 안 접는다 — moai 가 짓는 글은 늘 `\n` 이다.
fn planted_as(text: &str, want: &str) -> bool {
    text == want || (text.contains('\r') && text.replace("\r\n", "\n") == want)
}

/// 커밋된 파일 하나를 읽는다 — **보통 파일만, 체크아웃 `root` 안에서만**(`held::read_inside`, moai-ml0d.21i). 받은
/// 저장소가 커밋한 자리라 링크나 FIFO 일 수 있다 — 맨 `fs::read_to_string` 으로 읽던 판은 그 자리의 FIFO 하나로
/// `skill status`·`install`·`uninstall` 이 쓰는 쪽을 영영 기다렸고, `-> /dev/zero` 하나로 메모리를 다 썼다. 체크아웃 밖을
/// 가리키는 링크는 쓰기([`write_committed`]·[`Undeclare::call`])도 거절하는 자리라 읽어도 고칠 길이 없다.
/// 매니페스트([`place`])·설정([`retire`]·[`Undeclare::call`])·두 에이전트의 훅 파일([`HookFile::judged`])·남은 스킬
/// 디렉터리의 머리([`ours`] — 그 답으로 디렉터리를 지우는 길이다)가 이 하나로 읽는다. **못 읽은 까닭을 그대로
/// 낸다** — 그것을 무엇으로 셀지는 부르는 쪽이 정한다(없는 파일·못 읽는 파일을 가르는 것은 [`retire`] 뿐이다).
fn read_committed(file: &Path, root: &Path) -> Result<String, crate::held::Fell> {
    crate::held::read_inside(file, &crate::held::Home::of(root))
}

/// 설치 id(`<플러그인>@<마켓플레이스>`)의 마켓플레이스 이름 — [`RETIRED`] 의 장부 줄과 설정 선언을 이 이름으로 찾는다.
fn market_of(id: &str) -> &str {
    id.split_once('@').map_or(id, |(_, m)| m)
}

/// `claude` 에 등록한다. **사람의 `settings.json` 은 우리가 안 건드린다** —
/// `claude` 가 제 손으로 두 키만 넣는다. 하나뿐인 예외는 옛 판이 적은 선언을 걷는 [`Undeclare`] 다.
fn register(
    lang: crate::i18n::Lang,
    root: &Path,
    dir: &Path,
    market: &str,
    scope: &str,
    listed: bool,
) -> Vec<(String, bool)> {
    let mut steps = Vec::new();
    let dir = dir.display().to_string();
    if !listed {
        steps.push((
            say(lang, "skill.step_market_added").to_string(),
            run(root, &argv(&["plugin", "marketplace", "add", &dir, "--scope", scope])),
        ));
    } else {
        steps.push((
            say(lang, "skill.step_market_updated").to_string(),
            run(root, &argv(&["plugin", "marketplace", "update", market])),
        ));
    }
    let target = format!("moai@{market}");
    // 이미 심긴 곳에서는 `install` 이 아무것도 안 한다. 판이 바뀌었을 때
    // 새 복사를 뜨는 것은 `update` 뿐이라 둘 다 부른다.
    let installed = run(root, &argv(&["plugin", "install", &target, "--scope", scope, "-y"]));
    // **`-y` 를 준다.** `claude` 는 stdout 이 TTY 가 아니면 그것을 요구하고,
    // 여기서는 언제나 파이프다 — 없으면 이 갈래가 늘 실패한다.
    let updated = run(root, &update_argv(&target, scope));
    steps.push((say(lang, "skill.step_plugin_registered").to_string(), installed || updated));
    steps
}

/// **이미 선 등록만 새 판으로 올린다**(moai-3r7l.xr1) — `uninstall --only` 의 걸음이다. 범위 `scopes` 는 장부에 이 저장소의
/// moai 가 선 자리고, 비면 아무것도 안 부른다(파일만 고쳤다).
///
/// [`register`] 를 안 지나는 까닭: 그 길은 `marketplace add`(안 알려졌으면)와 `plugin install` 을 불러, 등록이 없던 범위에
/// 새로 세운다 — 스킬 하나를 걷으라는 명령이 등록을 만들면 안 된다. 이미 선 범위에서 `plugin install` 은 0 을 내고 아무것도
/// 안 해(claude 2.1.287 로 쟀다, [`retire`]) 새 판을 뜨는 것은 `update` 뿐이니, 이 길은 그 둘만 부른다 — 마켓플레이스를
/// 다시 읽히고(`marketplace update`, 알려졌을 때만), 범위마다 `plugin update` 다.
fn refresh(lang: crate::i18n::Lang, root: &Path, market: &str, scopes: &[String], listed: bool) -> Vec<(String, bool)> {
    if scopes.is_empty() {
        return Vec::new();
    }
    let mut steps = Vec::new();
    if listed {
        steps.push((
            say(lang, "skill.step_market_updated").to_string(),
            run(root, &argv(&["plugin", "marketplace", "update", market])),
        ));
    }
    let target = format!("moai@{market}");
    for scope in scopes {
        steps.push((
            fill(say(lang, "skill.step_plugin_refreshed"), &[("scope", scope)]),
            run(root, &update_argv(&target, scope)),
        ));
    }
    steps
}

/// 한 범위의 moai 를 새 판으로 올리는 줄 — 등록([`register`])·[`refresh`]·[`Lift`] 가 이 하나를 부른다. 따로 적으면
/// 등록하는 범위와 함께 올리는 범위가 다른 명령으로 오른다. `-y` 의 까닭은 [`register`] 에 있다.
fn update_argv(target: &str, scope: &str) -> Vec<String> {
    argv(&["plugin", "update", target, "--scope", scope, "-y"])
}

/// `claude` 를 **저장소 뿌리에서** 부른다. `local`·`project` 범위는 `claude` 가
/// 제 자리로 프로젝트를 정하므로, 하위 디렉터리에서 부르면 엉뚱한 프로젝트에
/// 적거나 못 찾는다.
///
/// **띄우는 것은 [`super::program`] 이 고른 것이다**(리뷰 moai-j9gv.4s3) — Windows 에서 [`which`] 가 `PATHEXT` 로 찾는
/// npm 의 `claude.cmd` 를 러스트의 `Command` 는 이름만으로 못 띄워, "있다" 고 한 `claude` 의 모든 걸음이 띄우지도
/// 못한 채 "졌다" 로 섰다. 유닉스에서는 이름 그대로다.
fn run(root: &Path, args: &[String]) -> bool {
    Command::new(super::program("claude"))
        .args(args)
        .current_dir(root)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// 이 체크아웃에 심긴 트리 가운데 **이 판이 심을 것과 다른 자리**와, 그것을 맞출 에이전트(moai-ybns.451.rpd) —
/// `moai status` 의 알림(`skills_stale`)과 `init` 의 끝줄이 이것을 댄다. 0.8 이 심은 저장소를 0.9 로 열면 `init` 은
/// AGENTS.md 만 고치고, 걷힌 명령을 가르치는 스킬과 옛 훅이 그대로 서는데 어느 화면도 그것을 안 댔다.
///
/// **값싸고 관대하다** — 아무것도 안 심긴 저장소는 `stat` 몇 번으로 끝나고 글을 짓지 않는다. 읽는 것은 보통 파일만,
/// 체크아웃 안에서만이다([`read_committed`]) — FIFO 하나가 아무것도 안 막는다던 명령을 세우면 안 된다. **못 읽은 파일은
/// 낡은 것으로 세지 않는다**(`skill status` 와 다른 자리다) — 다시 심는 길이 그 자리를 거절하면 알림이 영영 안 걷힌다.
/// 체크아웃 밖을 가리키는 자리([`outside`])도 같은 까닭으로 안 본다. 남은 스킬 디렉터리는 `install` 이 걷는 꼴
/// (`Left::Planned`)만 센다.
///
/// 훅 파일은 그 파일이 부르는 moai 로 견준다([`HookFile::seen`]) — 지금 부른 빌드의 철자로 견주면 멀쩡한 파일이 낡아
/// 보인다. Claude 의 매니페스트도 같은 까닭으로 그 훅이 부르는 실행 파일로 지은 `hooks` 만 견준다 — 판(해시)은
/// 마켓플레이스 이름을 거쳐 체크아웃의 자리를 들어, 워크트리마다 갈린다.
///
/// **바라는 트리는 트리마다 `install` 이 심을 그 트리다**(moai-3r7l.h36) — 늘 심는 스킬과 그 트리에 지금 심긴 선택 스킬
/// ([`optional_in`]). 모두를 바라던 판이면 tmux 스킬을 안 고른 저장소마다 이 알림이 영영 섰다.
pub(crate) fn stale_trees(root: &Path, prefix: &str) -> Vec<(&'static str, Agent)> {
    let plugin = root.join(skill::DIR);
    let manifest = plugin.join(".claude-plugin/plugin.json");
    let shared_dir = root.join(skill::AGENTS_DIR);
    let hook_files = HookFile::all(root, "moai");
    let seen = |p: &Path| std::fs::symlink_metadata(p).is_ok();
    if !seen(&manifest) && !seen(&shared_dir) && !hook_files.iter().any(|h| seen(&h.path)) {
        return Vec::new();
    }
    let home = crate::held::Home::of(root);
    // 없는 파일은 다르다. 못 읽는 파일은 모른다 — 세지 않는다.
    let differs = |at: &Path, body: &str| match crate::held::read_inside(at, &home) {
        Ok(text) => !planted_as(&text, body),
        Err(_) => std::fs::symlink_metadata(at).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
    };
    let left = |dir: &Path, planting: &[&str], kept: &[&str]| {
        leftovers(dir, planting, kept, root).iter().any(|l| l.state == Left::Planned)
    };
    let all = skill::skills();
    let mut out = Vec::new();

    if outside(&plugin, root).is_none()
        && let Ok(text) = read_committed(&manifest, root)
    {
        // 바라는 트리는 `install` 이 심을 그 트리다 — 늘 심는 것과 지금 심긴 선택 스킬(moai-3r7l.h36). 일부러 뺀 선택
        // 스킬은 어긋남이 아니고, 심긴 선택 스킬의 글이 낡았으면 어긋남이다.
        let kept = optional_in(&plugin.join("skills"), root);
        let skills = skill::picked(&all, &kept);
        let hooks = |body: &str| serde_json::from_str::<serde_json::Value>(body).ok().map(|v| v["hooks"].clone());
        // **트리는 한 벌만 짓는다** — 스킬의 글은 실행 파일을 안 들어 어느 철자로 지어도 같다. 훅이 부르는 실행
        // 파일을 못 읽으면 훅은 안 견주고 스킬만 견준다.
        let exe = skill::hook_exe(&text);
        let want = skill::tree(prefix, root, exe.as_deref().unwrap_or("moai"), skills.iter().copied());
        let hooks_differ = exe.is_some()
            && want.iter().find(|(p, _)| p.ends_with("plugin.json")).is_some_and(|(_, w)| hooks(w) != hooks(&text));
        let skills_differ =
            want.iter().filter(|(p, _)| p.starts_with("skills")).any(|(p, body)| differs(&plugin.join(p), body));
        let names: Vec<&str> = skills.iter().map(|s| s.name).collect();
        if hooks_differ || skills_differ || left(&plugin.join("skills"), &names, &kept) {
            out.push((skill::DIR, Agent::Claude));
        }
    }

    let shared_stale = outside(&shared_dir, root).is_none() && {
        let kept = optional_in(&shared_dir, root);
        let tree = skill::agents_tree(skill::picked(&all, &kept));
        let planted = tree.iter().any(|(p, _)| seen(&shared_dir.join(p)));
        (planted && tree.iter().any(|(p, body)| differs(&shared_dir.join(p), body)))
            || left(&shared_dir, &planted_names(&tree, ""), &kept)
    };
    let states: Vec<HookState> = hook_files.iter().map(|h| h.seen(root)).collect();
    for (h, state) in hook_files.iter().zip(&states) {
        if *state == HookState::Stale {
            out.push((if h.agent == Agent::Codex { skill::CODEX_HOOKS } else { skill::AGENTS_HOOKS }, h.agent));
        }
    }
    if shared_stale {
        // 그 자리는 Codex 와 Antigravity 가 함께 읽는다 — 훅 파일이 선 쪽으로 댄다. 둘 다 없으면 Codex 다. **남의 훅
        // 파일도 센다**(리뷰 moai-iu73.zci) — 제 훅을 적어 둔 `.agents/hooks.json` 은 그 사람이 Antigravity 를 쓴다는
        // 표식이다. moai 의 것만 세던 판은 거기서 Codex 로 떨어져, 친 줄이 안 쓰는 `.codex/hooks.json` 을 새로 심었다.
        // `install` 은 남의 훅 파일을 안 쓰니 그 줄이 그 파일을 덮지도 않는다.
        let mut by: Vec<Agent> =
            hook_files.iter().zip(&states).filter(|(_, s)| **s != HookState::Missing).map(|(h, _)| h.agent).collect();
        if by.is_empty() {
            by.push(Agent::Codex);
        }
        out.extend(by.into_iter().map(|a| (skill::AGENTS_DIR, a)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use crate::scratch::names;
    use std::collections::BTreeMap;

    /// **`claude` 의 집은 `claude` 의 차례다**(리뷰 moai-j9gv.4s3) — Windows 에서는 `USERPROFILE` 이 먼저(`os.homedir()`),
    /// 유닉스에서는 `HOME` 하나다. moai 제 설정의 집(`HOME` 이 먼저)으로 찾으면 `HOME` 이 따로 선 Windows 에서 `claude` 가
    /// 안 쓰는 장부를 읽는다.
    #[test]
    fn claudes_home_follows_claudes_own_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| pairs.iter().find(|(name, _)| *name == k).map(|(_, v)| std::ffi::OsString::from(v))
        };
        let both: &'static [(&str, &str)] = &[("HOME", "/h"), ("USERPROFILE", "/u")];
        assert_eq!(claude_home_from(env(both), true), Some(PathBuf::from("/u")), "Windows 에서 HOME 을 먼저 봤다");
        assert_eq!(claude_home_from(env(both), false), Some(PathBuf::from("/h")));
        assert_eq!(claude_home_from(env(&[("USERPROFILE", "/u")]), false), None, "유닉스가 USERPROFILE 을 읽었다");
        assert_eq!(claude_home_from(env(&[("HOME", "/h"), ("USERPROFILE", "")]), true), Some(PathBuf::from("/h")));
        // **이 플랫폼의 갈래도 잰다** — `plugins_dir` 가 고르는 자리(`claude_home_here`)를 `true` 로 바꾸면 리눅스에서 붉어진다.
        let only_profile: &'static [(&str, &str)] = &[("USERPROFILE", "/u")];
        assert_eq!(claude_home_here(env(only_profile)), cfg!(windows).then(|| PathBuf::from("/u")));
    }

    /// **글마다 제 자리에 선다.** `skill::tree` 는 같은 `&str` 넷을 자리로 받아, 여기서 둘을
    /// 바꿔 적어도 컴파일되고 판도 제 자신과 맞는다 — 커밋된 트리 시험은 `tree_named` 를
    /// 따로 불러 이 길을 안 지난다. 바뀌면 frontmatter 없는 참고 문서가 감독 스킬 자리에
    /// 서서, 모든 저장소에서 그 스킬이 조용히 안 뜬다.
    #[test]
    fn each_text_is_planted_at_its_own_path() {
        let files: BTreeMap<String, String> = skill::tree("t", Path::new("/repo"), "/bin/moai", &skill::skills())
            .into_iter()
            .map(|(p, b)| (p.display().to_string(), b))
            .collect();
        for (path, head) in [
            ("skills/moai/SKILL.md", "---\nname: moai\n"),
            ("skills/moai/references/commands.md", "# Every command"),
            ("skills/moai-supervise/SKILL.md", "---\nname: moai-supervise\n"),
            ("skills/moai-wiki/SKILL.md", "---\nname: moai-wiki\n"),
            ("skills/moai-tmux/SKILL.md", "---\nname: moai-tmux\n"),
            ("skills/moai-recover/SKILL.md", "---\nname: moai-recover\n"),
            ("skills/moai-plan/SKILL.md", "---\nname: moai-plan\n"),
        ] {
            assert!(files[path].starts_with(head), "{path} 에 엉뚱한 글이 섰다");
        }
    }

    /// **지금 심는 스킬과 그 파일은 모두 [`skill::EVER_PLANTED`] 에 있다**(moai-six5.1xz). 빠지면 그 스킬을 걷는 날 다음 판이
    /// 옛 디렉터리를 못 알아봐 남기고, 위키가 그 이름을 다시 id 로 센다. 두 트리를 다 본다.
    #[test]
    fn every_planted_skill_is_on_the_list() {
        let skills = skill::skills();
        let claude = skill::tree("t", Path::new("/repo"), "/bin/moai", &skills);
        let shared = skill::agents_tree(&skills);
        let trees = [(claude.as_slice(), "skills"), (shared.as_slice(), "")];
        for (files, under) in trees {
            for (path, _) in files.iter().filter(|(p, _)| p.starts_with(under) && p.components().count() > 1) {
                let rel = path.strip_prefix(under).unwrap();
                let mut parts = rel.components();
                let name = parts.next().unwrap().as_os_str().to_str().unwrap();
                let file = parts.as_path();
                let known = skill::EVER_PLANTED.iter().find(|(n, _)| *n == name).map(|(_, f)| *f);
                assert!(
                    known.is_some_and(|f| f.iter().any(|k| Path::new(k) == file)),
                    "{} 이 목록에 없다",
                    path.display()
                );
            }
        }
        for name in skill::NAMES {
            assert!(skill::ever_planted(name), "{name} 이 목록에 없다");
        }
    }

    /// **이 저장소가 커밋한 두 트리에는 이 판이 심는 파일만 있다**(moai-six5.puc). 커밋된 트리 시험
    /// (`skill::tests::the_checked_in_plugin_matches_the_guide`)은 심을 파일이 같은지만 보고 남는 파일은 못 본다 — 스킬을
    /// 걷은 판이 커밋된 사본을 안 지우면, 이 저장소를 받는 세션이 걷힌 스킬을 그대로 읽는다. 훅 파일은 [`skill::AGENTS_DIR`]
    /// 밖이라 여기 안 든다.
    ///
    /// **커밋된 파일을 센다**(`git ls-files`, 리뷰 moai-ybns.451.52s) — 작업 트리를 훑던 판은 기여자가 곁에 둔 제 스킬
    /// (`.git/info/exclude` 에 든 것까지) 하나로 로컬 `cargo test` 가 붉어졌다. 그 자리의 다른 스킬은 남의 것이다
    /// (`uninstall`, `skill_install_leaves_nothing_an_older_moai_planted`). git 이 없으면(내려받은 크레이트) 작업 트리를
    /// 훑되 moai 가 심었던 이름([`skill::EVER_PLANTED`])만 센다.
    #[test]
    fn the_checked_in_trees_hold_nothing_more_than_is_planted() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let skills = skill::skills();
        let tracked = |at: &str| -> Option<Vec<String>> {
            // git 은 [`crate::git::command`] 로만 띄운다 — 훅 안에서 돌 때 바깥 저장소의 환경을 걷는다.
            let out = crate::git::command().args(["ls-files", "-z", "--", at]).current_dir(root).output().ok()?;
            if !out.status.success() {
                return None;
            }
            let prefix = format!("{at}/");
            let mut v: Vec<String> = String::from_utf8(out.stdout)
                .ok()?
                .split('\0')
                .filter_map(|p| p.strip_prefix(&prefix).map(str::to_string))
                .collect();
            v.sort();
            Some(v)
        };
        // git 이 없을 때 — moai 의 이름 밑만 센다. Claude 의 트리는 `skills/` 밖(매니페스트·훅)이 다 moai 의 것이다.
        let walk = |at: &str| -> Vec<String> {
            let dir = root.join(at);
            let (mut out, mut todo) = (Vec::new(), vec![dir.clone()]);
            while let Some(here) = todo.pop() {
                for entry in std::fs::read_dir(&here).unwrap_or_else(|e| panic!("{}: {e}", here.display())) {
                    let path = entry.unwrap().path();
                    match path.is_dir() {
                        true => todo.push(path),
                        false => out.push(path.strip_prefix(&dir).unwrap().display().to_string()),
                    }
                }
            }
            let under = if at == skill::DIR { "skills/" } else { "" };
            out.retain(|p| match p.strip_prefix(under) {
                Some(rest) => rest.split('/').next().is_some_and(skill::ever_planted),
                None => true,
            });
            out.sort();
            out
        };
        let named = |files: Vec<(PathBuf, String)>| {
            let mut v: Vec<String> = files.into_iter().map(|(p, _)| p.display().to_string()).collect();
            v.sort();
            v
        };
        let trees = [
            (skill::DIR, named(skill::tree("t", root, "/bin/moai", &skills))),
            (skill::AGENTS_DIR, named(skill::agents_tree(&skills))),
        ];
        for (at, want) in trees {
            let have = tracked(at).unwrap_or_else(|| walk(at));
            let extra: Vec<&String> = have.iter().filter(|p| !want.contains(p)).collect();
            assert!(extra.is_empty(), "{at} 에 이 판이 안 심는 파일이 남았다 — 지운다: {extra:?}");
        }
    }

    /// **moai 가 심은 꼴 그대로인 디렉터리만 걷는다**(moai-six5.1xz) — 머리의 이름이 다르거나, 사람의 파일이 곁에
    /// 있거나, 링크면 손대지 않는다. 이번 트리가 심는 이름은 대지도 않는다.
    #[cfg(unix)]
    #[test]
    fn only_a_leftover_moai_wrote_is_removed() {
        let s = crate::scratch::Scratch::new("skill-leftovers");
        let root = s.path().to_path_buf();
        let skills = root.join("skills");
        let skill_md = |name: &str| format!("---\nname: {name}\ndescription: x\n---\n");
        let put = |rel: &str, body: &str| {
            let at = skills.join(rel);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, body).unwrap();
        };
        put("moai-work/SKILL.md", &skill_md("moai-work"));
        put("moai-supervise/SKILL.md", &skill_md("moai-supervise"));
        put("moai-supervise/references/worker.md", "# worker\n");
        put("moai-wiki/SKILL.md", &skill_md("moai-wiki"));
        let planting = ["moai", "moai-wiki"];
        let states = |left: &[Leftover]| left.iter().map(|l| l.state).collect::<Vec<_>>();
        let mut left = leftovers(&skills, &planting, &[], &root);
        let named: Vec<String> = left.iter().map(|l| l.dir.display().to_string()).collect();
        assert_eq!(named, [skills.join("moai-supervise"), skills.join("moai-work")].map(|p| p.display().to_string()));
        assert_eq!(states(&left), [Left::Planned; 2], "moai 가 심은 꼴을 남의 것으로 읽었다");
        left.iter_mut().for_each(|l| l.remove(&root));
        assert_eq!(states(&left), [Left::Removed; 2]);
        assert!(!skills.join("moai-work").exists() && !skills.join("moai-supervise").exists());
        assert!(skills.join("moai-wiki/SKILL.md").is_file(), "심는 스킬을 걷었다");

        // `core.autocrlf` 로 받은 체크아웃의 머리(`\r\n`)도 moai 의 것이다.
        put("moai-work/SKILL.md", &skill_md("moai-work").replace('\n', "\r\n"));
        let mut left = leftovers(&skills, &planting, &[], &root);
        assert_eq!(states(&left), [Left::Planned], "줄 끝이 `\\r\\n` 인 머리를 남의 것으로 읽었다");
        // 잰 뒤에 사람이 파일을 두면 지우기 바로 앞에서 다시 재 남긴다 — 잰 그대로 지우면 그 파일이 남은 디렉터리를
        // 실패로 대며 `rm -r` 을 권한다.
        put("moai-work/notes.md", "mine\n");
        left.iter_mut().for_each(|l| l.remove(&root));
        assert_eq!(states(&left), [Left::Foreign]);
        assert!(skills.join("moai-work/SKILL.md").is_file() && skills.join("moai-work/notes.md").is_file());
        // 잰 뒤에 통째로 사라졌으면(옆 세션의 `install`) 걷힌 것이다 — 실패가 아니다.
        std::fs::remove_file(skills.join("moai-work/notes.md")).unwrap();
        let mut left = leftovers(&skills, &planting, &[], &root);
        std::fs::remove_dir_all(skills.join("moai-work")).unwrap();
        left.iter_mut().for_each(|l| l.remove(&root));
        assert_eq!(states(&left), [Left::Removed]);

        // **다른 파일이 안 지워지면 머리(`SKILL.md`)를 남긴다** — 다음 `install` 이 그 디렉터리를 다시 알아보고 마저 걷는다.
        // 권한이 안 막는 자리(root 로 도는 시험)에서는 잴 수 없어 건너뛴다.
        use std::os::unix::fs::PermissionsExt;
        put("moai-supervise/SKILL.md", &skill_md("moai-supervise"));
        put("moai-supervise/references/worker.md", "# worker\n");
        let refs = skills.join("moai-supervise/references");
        std::fs::set_permissions(&refs, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(refs.join("probe"), "").is_err() {
            let mut left = leftovers(&skills, &planting, &[], &root);
            left.iter_mut().for_each(|l| l.remove(&root));
            assert_eq!(states(&left), [Left::Failed]);
            assert!(skills.join("moai-supervise/SKILL.md").is_file(), "머리를 먼저 지워 다음 install 이 못 알아본다");
            assert_eq!(states(&leftovers(&skills, &planting, &[], &root)), [Left::Planned]);
        }
        std::fs::set_permissions(&refs, std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = std::fs::remove_file(refs.join("probe"));
        let mut left = leftovers(&skills, &planting, &[], &root);
        left.iter_mut().for_each(|l| l.remove(&root));
        assert_eq!(states(&left), [Left::Removed]);

        // 사람의 메모가 곁에 있으면, 머리의 이름이 다르면, 링크면 — 통째로 남긴다.
        put("moai-work/SKILL.md", &skill_md("moai-work"));
        put("moai-work/notes.md", "mine\n");
        put("moai-supervise/SKILL.md", &skill_md("my-own"));
        let left = leftovers(&skills, &planting, &[], &root);
        assert_eq!(states(&left), [Left::Foreign; 2], "사람의 것을 걷으려 했다");
        // 링크는 **체크아웃 안을** 가리킨다 — 밖을 가리키면 `SKILL.md` 를 읽는 자([`read_committed`])가 먼저 거절해, 링크를
        // 거르는 자리를 걷어도 이 시험이 초록이다.
        let away = root.join("elsewhere");
        std::fs::create_dir_all(&away).unwrap();
        std::fs::write(away.join("SKILL.md"), skill_md("moai-work")).unwrap();
        std::fs::remove_dir_all(skills.join("moai-work")).unwrap();
        std::os::unix::fs::symlink(&away, skills.join("moai-work")).unwrap();
        let mut left = leftovers(&skills, &planting, &[], &root);
        assert_eq!(states(&left), [Left::Foreign; 2], "링크를 따라 걷으려 했다");
        left.iter_mut().for_each(|l| l.remove(&root));
        assert!(away.join("SKILL.md").is_file(), "링크 너머를 지웠다");
    }

    /// **남은 디렉터리는 쓰기가 다 된 뒤에야 걷는다**(리뷰 moai-ybns.451.ng7) — `.agents` 를 쓴 바로 뒤에 걷던 판은 뒤의
    /// 훅 파일 쓰기가 `EACCES` 로 멈추면 이미 지운 디렉터리를 아무 데도 안 댔다. 뒤의 Claude 걸음이 `Err` 여도 같다. 권한이
    /// 안 막는 자리(root 로 도는 시험)에서는 훅 쪽을 잴 수 없어 건너뛴다.
    #[cfg(unix)]
    #[test]
    fn leftovers_are_swept_only_after_every_write() {
        use std::os::unix::fs::PermissionsExt;
        let s = crate::scratch::Scratch::new("skill-sweep-last");
        let root = s.path().to_path_buf();
        std::fs::create_dir(root.join(".moai")).unwrap();
        let dir = root.join(skill::AGENTS_DIR);
        let work = dir.join("moai-work");
        std::fs::create_dir_all(&work).unwrap();
        std::fs::write(work.join("SKILL.md"), "---\nname: moai-work\ndescription: x\n---\n").unwrap();
        let shared = (dir.clone(), skill::agents_tree(&skill::skills()));
        let swept = |hooks: &mut Vec<(HookFile, HookState)>, claude: R<()>| {
            let mut left = leftovers(&dir, &planted_names(&shared.1, ""), &[], &root);
            let r = write_then_sweep(Some(&shared), &mut left, hooks, &root, false, || claude);
            (r.is_ok(), left.iter().map(|l| l.state).collect::<Vec<_>>())
        };

        // 뒤의 Claude 걸음이 멈추면 안 걷는다.
        let (ok, states) = swept(&mut Vec::new(), Err(Fail::new("claude 의 트리를 못 썼다")));
        assert!(!ok);
        assert_eq!(states, [Left::Planned]);
        assert!(work.join("SKILL.md").is_file(), "뒤의 걸음이 멈췄는데 걷었다");

        // 훅 파일을 못 쓰면 안 걷는다 — `measure` 는 권한을 못 본다.
        let codex = root.join(".codex");
        std::fs::create_dir(&codex).unwrap();
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(codex.join("probe"), "").is_err() {
            let mut hooks: Vec<(HookFile, HookState)> =
                HookFile::chosen(&root, "/bin/moai", &Chosen::of(&[Agent::Codex]))
                    .into_iter()
                    .map(|h| {
                        let state = h.state(&root);
                        (h, state)
                    })
                    .collect();
            assert_eq!(hooks.len(), 1);
            let (ok, states) = swept(&mut hooks, Ok(()));
            assert!(!ok, "쓸 수 없는 `.codex` 에 훅 파일을 썼다");
            assert_eq!(states, [Left::Planned]);
            assert!(work.join("SKILL.md").is_file(), "훅 파일을 못 썼는데 걷었다");
        }
        std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();

        // 다 되면 걷는다.
        let (ok, states) = swept(&mut Vec::new(), Ok(()));
        assert!(ok);
        assert_eq!(states, [Left::Removed]);
        assert!(!work.exists());
    }

    /// **맨 위 디렉터리만 못 지운 남은 것은 다음 `install` 이 마저 걷는다**(리뷰 moai-ybns.451.fbh) — 스킬 자리에 쓸 권한이
    /// 없으면 머리(`SKILL.md`)와 하위 디렉터리까지 지운 뒤 그 디렉터리의 `rmdir` 만 멈춘다. 머리 없는 빈 트리를 남의 것으로
    /// 읽던 판은 권한을 고쳐도 영영 "moai 가 안 쓴 것" 이라 했다. 권한이 안 막는 자리(root 로 도는 시험)에서는 잴 수 없어
    /// 건너뛴다.
    #[cfg(unix)]
    #[test]
    fn a_leftover_stuck_at_its_own_rmdir_is_finished_later() {
        use std::os::unix::fs::PermissionsExt;
        let s = crate::scratch::Scratch::new("skill-leftovers-stuck");
        let root = s.path().to_path_buf();
        let skills = root.join("skills");
        let dir = skills.join("moai-supervise");
        std::fs::create_dir_all(dir.join("references")).unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: moai-supervise\ndescription: x\n---\n").unwrap();
        std::fs::write(dir.join("references/worker.md"), "# worker\n").unwrap();
        let states = |left: &[Leftover]| left.iter().map(|l| l.state).collect::<Vec<_>>();
        std::fs::set_permissions(&skills, std::fs::Permissions::from_mode(0o555)).unwrap();
        let blocked = std::fs::write(skills.join("probe"), "").is_err();
        if blocked {
            let mut left = leftovers(&skills, &["moai"], &[], &root);
            left.iter_mut().for_each(|l| l.remove(&root));
            assert_eq!(states(&left), [Left::Failed]);
            assert_eq!(names(&dir), Vec::<String>::new(), "맨 위 디렉터리 말고 다른 것이 남았다");
        }
        std::fs::set_permissions(&skills, std::fs::Permissions::from_mode(0o755)).unwrap();
        if !blocked {
            return;
        }
        let mut left = leftovers(&skills, &["moai"], &[], &root);
        assert_eq!(states(&left), [Left::Planned], "머리 없는 빈 트리를 남의 것으로 읽었다");
        left.iter_mut().for_each(|l| l.remove(&root));
        assert_eq!(states(&left), [Left::Removed]);
        assert!(!dir.exists());
    }

    /// **두 트리가 링크로 한 자리에 닿으면 다른 트리가 심는 스킬을 안 걷는다**(리뷰 moai-ybns.451.a3o) — `.agents/skills` 가
    /// Claude 의 `skills` 를 가리키면(또는 거꾸로) `.agents` 가 안 심는 감독 스킬은 Claude 의 것이다. 걷은 스킬(`moai-work`)은
    /// 어느 트리도 안 심으니 그대로 걷는다.
    #[cfg(unix)]
    #[test]
    fn a_tree_linked_onto_the_other_keeps_what_the_other_plants() {
        let skill_md = |name: &str| format!("---\nname: {name}\ndescription: x\n---\n");
        let skills = skill::skills();
        let shared = skill::agents_tree(&skills);
        let shared_names = planted_names(&shared, "");
        let claude_tree = skill::tree("t", Path::new("/repo"), "/bin/moai", &skills);
        let claude_names = planted_names(&claude_tree, "skills");
        for (real, link) in
            [(".claude/moai-plugin/skills", ".agents/skills"), (".agents/skills", ".claude/moai-plugin/skills")]
        {
            let s = crate::scratch::Scratch::new("skill-leftovers-linked");
            let root = s.path().to_path_buf();
            let real_dir = root.join(real);
            for name in ["moai", "moai-supervise", "moai-wiki", "moai-work"] {
                std::fs::create_dir_all(real_dir.join(name)).unwrap();
                std::fs::write(real_dir.join(name).join("SKILL.md"), skill_md(name)).unwrap();
            }
            let link = root.join(link);
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            // 체크아웃 안을 가리키는 상대 링크 — 커밋되는 꼴이다.
            let up = link.parent().unwrap().strip_prefix(&root).unwrap().components().count();
            std::os::unix::fs::symlink((0..up).fold(PathBuf::new(), |p, _| p.join("..")).join(real), &link).unwrap();
            let trees =
                [(root.join(skill::AGENTS_DIR), &shared_names), (root.join(skill::DIR).join("skills"), &claude_names)];
            for (dir, planting) in &trees {
                let named: Vec<&str> = leftovers(dir, planting, &[], &root).iter().map(|l| l.name).collect();
                assert_eq!(
                    named,
                    ["moai-work"],
                    "{}: 다른 트리가 심는 스킬을 걷으려 했다 ({real} 이 진짜)",
                    dir.display()
                );
            }
            let (dir, planting) = &trees[0];
            leftovers(dir, planting, &[], &root).iter_mut().for_each(|l| l.remove(&root));
            assert!(real_dir.join("moai-supervise/SKILL.md").is_file(), "감독 스킬을 걷었다");
            assert!(!real_dir.join("moai-work").exists(), "걷은 스킬을 남겼다");
        }
    }

    /// **옛 훅 파일은 `current` 라 하지 않는다**(moai-cj4a.x4u) — `commandWindows` 가 없는 Codex 파일과 POSIX 줄뿐인 Antigravity
    /// 파일은 Windows 의 cmd 에서 못 돌면서도 내용이 최신인지만 보는 판에서는 `current` 였다. 지금은 생성기의 글과 뜻으로
    /// 다르니 `Stale` 이고, 줄은 다시 심으라고 명령을 댄다.
    #[test]
    fn old_hook_files_without_the_cmd_line_read_as_stale() {
        let s = crate::scratch::Scratch::new("skill-old-hooks");
        let root = s.path().to_path_buf();
        let [codex, agy] = <[HookFile; 2]>::try_from(HookFile::all(&root, "moai")).ok().unwrap();

        // 옛 Codex — 처리기마다 `commandWindows` 를 뺀다.
        let mut v: serde_json::Value = serde_json::from_str(&codex.want).unwrap();
        for group in v["hooks"].as_object_mut().unwrap().values_mut() {
            group[0]["hooks"][0]
                .as_object_mut()
                .unwrap()
                .remove("commandWindows")
                .expect("새 파일에 commandWindows 가 없다");
        }
        let old = serde_json::to_string_pretty(&v).unwrap() + "\n";
        std::fs::create_dir_all(codex.path.parent().unwrap()).unwrap();
        std::fs::write(&codex.path, &old).unwrap();
        assert_eq!(codex.seen(&root), HookState::Stale, "옛 Codex 파일을 current 로 읽었다");

        // 옛 Antigravity — POSIX 줄이다.
        let mut v: serde_json::Value = serde_json::from_str(&agy.want).unwrap();
        for (key, group) in v["moai"].as_object_mut().unwrap() {
            if key == "enabled" {
                continue;
            }
            let entry = &mut group[0];
            let entry = if entry.get("hooks").is_some() { &mut entry["hooks"][0] } else { entry };
            let event = entry["command"].as_str().unwrap().split(' ').nth(2).unwrap().to_string();
            entry["command"] = serde_json::json!(format!(
                "command -v -- \"moai\" >/dev/null 2>&1 || exit 0; o=$(\"moai\" hook {event} --dialect antigravity); exit 0"
            ));
        }
        std::fs::create_dir_all(agy.path.parent().unwrap()).unwrap();
        std::fs::write(&agy.path, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        assert_eq!(agy.seen(&root), HookState::Stale, "옛 POSIX agy 파일을 current 로 읽었다");

        // 낡았다는 줄은 다시 심는 명령을 댄다.
        for h in [&codex, &agy] {
            let (ok, said) = h.row(h.seen(&root), &root, crate::i18n::Lang::En);
            assert!(!ok && said.contains("moai skill install --agent"), "{}: {said}", h.label());
        }
        // 새 글은 current.
        std::fs::write(&codex.path, &codex.want).unwrap();
        std::fs::write(&agy.path, &agy.want).unwrap();
        assert_eq!((codex.seen(&root), agy.seen(&root)), (HookState::Current, HookState::Current));
    }

    /// **이름으로 부르는 훅 줄이 PATH 의 moai 로 물러섰을 때 `status` 가 세 판을 가른다**(moai-r2nn.yxz) — 없다·다른 파일이다·
    /// 같은 파일이다. 가르는 것은 **디스크의 줄이 부르는 실행 파일**이다 — 지금 부른 moai 가 아니다. 시험은 `which` 대신
    /// 닫힘을 건넨다.
    #[test]
    fn a_hook_line_that_fell_back_to_path_moai_is_told() {
        let built = "/work/target/release/moai";
        let same = |a: &Path, b: &Path| a == b;
        let there = Path::new("/bin/moai");
        // 줄이 `moai` 를 부른다: PATH 에 없다 / 다른 파일 / 지금 부른 그 파일.
        assert_eq!(ByName::of("moai", built, None, same), ByName::Missing);
        assert_eq!(ByName::of("moai", built, Some(there), same), ByName::Other(there.to_path_buf()));
        assert_eq!(ByName::of("moai", built, Some(Path::new(built)), same), ByName::Same);
        // 지금 부른 것이 이름이면 `exe_name` 이 PATH 의 것을 이 파일로 읽은 판이다.
        assert_eq!(ByName::of("moai", "moai", Some(there), same), ByName::Same);
        // 줄이 자리를 적었으면 PATH 를 안 탄다.
        assert_eq!(ByName::of(built, built, None, same), ByName::Unused);

        // **다른 moai 로 심은 파일도 그 줄로 가른다** — `moai` 로 심어 커밋한 파일을 워크트리의 빌드(`built`)로 보면 `seen` 은
        // `Current` 다. 지금 부른 철자로 가르던 판은 그 줄이 PATH 의 moai 를 부르는데도 말이 없었다.
        let s = crate::scratch::Scratch::new("skill-by-name");
        let root = s.path().to_path_buf();
        for h in HookFile::all(&root, "moai") {
            std::fs::create_dir_all(h.path.parent().unwrap()).unwrap();
            std::fs::write(&h.path, &h.want).unwrap();
        }
        for h in HookFile::all(&root, built) {
            assert_eq!(h.seen_calling(&root), (HookState::Current, Some("moai".to_string())), "{}", h.label());
        }
        // agy 의 따옴표 없는 줄은 빈칸 든 자리를 `moai` 로 적는다(`skill::portable_exe`) — 그 줄도 이름으로 부른다.
        let spaced = "C:/Program Files/moai/moai.exe";
        let [codex, agy] = <[HookFile; 2]>::try_from(HookFile::all(&root, spaced)).ok().unwrap();
        std::fs::write(&agy.path, &agy.want).unwrap();
        assert_eq!(agy.seen_calling(&root).1.as_deref(), Some("moai"));
        std::fs::write(&codex.path, &codex.want).unwrap();
        assert_eq!(codex.seen_calling(&root).1.as_deref(), Some(spaced), "Codex 의 줄은 자리를 싸서 적는다");
        // `--json` 의 꼴: 안 부르면 키가 없다.
        assert_eq!(ByName::Unused.json(), None);
        assert_eq!(ByName::Missing.json().unwrap()["found"], false);
        assert_eq!(ByName::Other(there.to_path_buf()).json().unwrap()["path"], "/bin/moai");
    }

    /// **Claude Code 가 Windows 에서 훅을 돌릴 Git Bash 를 찾는 차례**(moai-cj4a.tux) — Windows 가 아니면 줄이 안 선다.
    #[test]
    fn the_git_bash_row_follows_claude_codes_lookup() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| std::ffi::OsString::from(*v))
        };
        let files = |list: &'static [&'static str]| move |p: &Path| list.iter().any(|f| Path::new(f) == p);
        let git = || Some(PathBuf::from("/G/Git/cmd/git.exe"));
        let no_git = || None;

        assert_eq!(git_bash_from(false, env(&[]), git, files(&["/G/Git/bin/bash.exe"])), None, "유닉스에 줄이 섰다");
        // 환경 변수가 먼저다.
        let pairs: &[(&str, &str)] = &[("CLAUDE_CODE_GIT_BASH_PATH", "/mine/bash.exe"), ("ProgramFiles", "/PF")];
        let all = files(&["/mine/bash.exe", "/G/Git/bin/bash.exe", "/PF/Git/bin/bash.exe"]);
        assert_eq!(git_bash_from(true, env(pairs), git, all), Some(Some(PathBuf::from("/mine/bash.exe"))));
        // 환경 변수가 없는 파일을 가리키면 다음으로 안 넘어가고 못 찾은 것이다 — Claude Code 가 거기서 멈춘다.
        assert_eq!(git_bash_from(true, env(pairs), git, files(&["/G/Git/bin/bash.exe"])), Some(None));
        // git.exe 곁.
        assert_eq!(
            git_bash_from(
                true,
                env(&[]),
                || Some(PathBuf::from("/G/Git/bin/git.exe")),
                files(&["/G/Git/bin/bash.exe"])
            ),
            Some(Some(PathBuf::from("/G/Git/bin/bash.exe")))
        );
        // git 이 PATH 에 없으면 %ProgramFiles%.
        let pf: &[(&str, &str)] = &[("ProgramFiles", "/PF")];
        assert_eq!(
            git_bash_from(true, env(pf), no_git, files(&["/PF/Git/bin/bash.exe"])),
            Some(Some(PathBuf::from("/PF/Git/bin/bash.exe")))
        );
        // 어디에도 없다.
        assert_eq!(git_bash_from(true, env(pf), git, files(&[])), Some(None));
    }

    /// **남의 훅 파일도 그 에이전트를 쓴다는 표식이다**(리뷰 moai-iu73.zci) — `.agents/skills` 만 낡았고
    /// `.agents/hooks.json` 에 사람의 훅이 섰으면 맞출 에이전트는 Antigravity 다. moai 의 훅만 세던 판은 Codex 로
    /// 떨어져, 친 줄이 그 사람이 안 쓰는 `.codex/hooks.json` 을 새로 심었다.
    #[test]
    fn a_foreign_hook_file_still_names_its_agent() {
        let s = crate::scratch::Scratch::new("skill-stale-foreign-hooks");
        let root = s.path().to_path_buf();
        let work = root.join(skill::AGENTS_DIR).join("moai-work");
        std::fs::create_dir_all(&work).unwrap();
        std::fs::write(work.join("SKILL.md"), "---\nname: moai-work\ndescription: x\n---\n").unwrap();
        assert_eq!(stale_trees(&root, "t"), [(skill::AGENTS_DIR, Agent::Codex)], "훅 파일이 없으면 Codex 다");
        std::fs::write(root.join(skill::AGENTS_HOOKS), "{\"hooks\":{\"mine\":[]}}\n").unwrap();
        assert_eq!(stale_trees(&root, "t"), [(skill::AGENTS_DIR, Agent::Antigravity)], "남의 훅 파일을 못 봤다");
    }

    /// **일부러 뺀 선택 스킬은 어긋남이 아니고, 심긴 선택 스킬의 낡은 글은 어긋남이다**(moai-3r7l.h36). 늘 심는 것만 지금
    /// 판으로 선 트리는 조용하다 — 모두를 바라던 판이면 tmux 를 안 고른 저장소마다 `skills_stale` 이 영영 섰다.
    #[test]
    fn a_left_out_optional_skill_is_no_drift_but_a_stale_one_is() {
        let s = crate::scratch::Scratch::new("skill-stale-optional");
        let root = s.path().to_path_buf();
        let plugin = root.join(skill::DIR);
        for (path, body) in skill::tree("t", &root, "moai", skill::picked(&skill::skills(), &[])) {
            std::fs::create_dir_all(plugin.join(&path).parent().unwrap()).unwrap();
            std::fs::write(plugin.join(&path), body).unwrap();
        }
        assert_eq!(stale_trees(&root, "t"), [], "고르지 않은 선택 스킬을 어긋남으로 셌다");
        let tmux = plugin.join("skills/moai-tmux/SKILL.md");
        std::fs::create_dir_all(tmux.parent().unwrap()).unwrap();
        std::fs::write(&tmux, "---\nname: moai-tmux\ndescription: old\n---\n").unwrap();
        assert_eq!(stale_trees(&root, "t"), [(skill::DIR, Agent::Claude)], "심긴 선택 스킬의 낡은 글을 못 봤다");
        std::fs::write(&tmux, crate::guide::tmux()).unwrap();
        let helper = plugin.join("skills/moai-tmux/scripts/codex-pane.py");
        std::fs::create_dir_all(helper.parent().unwrap()).unwrap();
        std::fs::write(helper, include_str!("../skill_scripts/codex-pane.py")).unwrap();
        assert_eq!(stale_trees(&root, "t"), [], "지금 판의 선택 스킬을 어긋남으로 셌다");
    }

    /// **트리를 다 잰 뒤에 첫 파일을 쓴다**(moai-dj4j.ug2, 리뷰 moai-ml0d.que 8번) — 트리는 `skills/**` 를
    /// `plugin.json` 앞에 둔다. 파일마다 쓰는 그때 재던 판은 매니페스트가 거절될 때 스킬 글을 이미 갈아끼웠고, 거절문은
    /// "nothing is written" 이라 했다. 디렉터리도 안 짓는다.
    #[cfg(unix)]
    #[test]
    fn a_refused_manifest_leaves_the_whole_tree_unwritten() {
        let s = crate::scratch::Scratch::new("skill-measure-first");
        let away = crate::scratch::Scratch::new("skill-measure-first-away");
        let victim = away.join("rc");
        std::fs::write(&victim, "rc\n").unwrap();
        let dir = s.join("plugin");
        std::fs::create_dir_all(dir.join(".claude-plugin")).unwrap();
        std::fs::create_dir_all(dir.join("skills/moai")).unwrap();
        let skill = dir.join("skills/moai/SKILL.md");
        std::fs::write(&skill, "옛 글\n").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join(".claude-plugin/plugin.json")).unwrap();
        let files = [
            (PathBuf::from("skills/moai/SKILL.md"), "새 글\n".to_string()),
            (PathBuf::from("skills/moai-wiki/SKILL.md"), "새 위키\n".to_string()),
            (PathBuf::from(".claude-plugin/plugin.json"), "{}\n".to_string()),
        ];

        let e = write_committed(&dir, &files, s.path()).expect_err("체크아웃 밖을 가리키는 매니페스트를 받았다");
        assert!(e.message.contains("plugin.json") && e.message.contains("nothing is written"), "{}", e.message);
        assert_eq!(std::fs::read_to_string(&skill).unwrap(), "옛 글\n", "거절된 트리의 앞 파일을 갈아끼웠다");
        assert_eq!(names(&dir.join("skills")), ["moai"], "거절된 트리에 디렉터리를 지었다");
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "rc\n", "체크아웃 밖의 파일을 고쳤다");
    }

    /// **지을 수 없는 디렉터리도 첫 쓰기 전에 잰다**(리뷰 moai-dj4j.n9y, [`unbuildable`]) — 디렉터리가 설 자리의 있는 가장
    /// 깊은 조상이 디렉터리가 아니면(보통 파일, 끊긴 링크, 고리) `create_dir_all` 이 거기서 멈춘다. 그것을 안 재던 판은 앞
    /// 파일을 갈아끼운 뒤에 `File exists` 로 멈췄고, 연습은 0 으로 끝나며 심겠다고 했다. 끊긴 링크는 받은 사람의 기계에 없는
    /// 자리를 가리키는 커밋된 링크가 흔한 꼴인데, [`outside`] 는 그 링크를 못 풀어 안으로 읽는다.
    #[cfg(unix)]
    #[test]
    fn a_tree_that_cannot_be_built_is_refused_before_the_first_write() {
        let s = crate::scratch::Scratch::new("skill-measure-unbuilt");
        let dir = s.join("plugin");
        std::fs::create_dir_all(dir.join("skills/moai")).unwrap();
        let skill = dir.join("skills/moai/SKILL.md");
        std::fs::write(&skill, "옛 글\n").unwrap();
        std::fs::write(dir.join("skills/moai-wiki"), "보통 파일\n").unwrap();
        std::os::unix::fs::symlink("/nonexistent/moai-plugin", dir.join(".claude-plugin")).unwrap();
        std::os::unix::fs::symlink("hooks", dir.join("hooks")).unwrap();
        for (rest, stuck) in [
            ("skills/moai-wiki/SKILL.md", "skills/moai-wiki"),
            (".claude-plugin/plugin.json", ".claude-plugin"),
            ("hooks/hooks.json", "hooks"),
        ] {
            let files = [
                (PathBuf::from("skills/moai/SKILL.md"), "새 글\n".to_string()),
                (PathBuf::from(rest), "{}\n".to_string()),
            ];
            let e = write_committed(&dir, &files, s.path()).expect_err("지을 수 없는 디렉터리 밑에 쓰려 했다");
            let said = format!("{} is not a directory", dir.join(stuck).display());
            assert!(e.message.contains(&said), "{rest}: 어느 자리인지 안 댄다 — {}", e.message);
            assert_eq!(
                std::fs::read_to_string(&skill).unwrap(),
                "옛 글\n",
                "{rest}: 거절될 트리의 앞 파일을 갈아끼웠다"
            );
        }
    }

    /// **커밋되는 트리의 임시 파일은 `.moai/` 에 선다**(moai-dj4j.rs4) — 대상 곁에 서면 쓰다 죽은 `install` 이
    /// `SKILL.md.tmp.<pid>.<n>` 을 커밋되는 트리에 남기고 아무것도 그것을 무시하거나 치우지 않는다. 곁의 임시 이름을 다
    /// 막아 두고 써 정말 `.moai/` 를 거치는지 본다. `.moai` 가 없으면 곁에서 짓는다.
    #[cfg(unix)]
    #[test]
    fn committed_files_are_swapped_through_a_temp_file_in_dot_moai() {
        let s = crate::scratch::Scratch::new("skill-stage");
        std::fs::create_dir(s.join(".moai")).unwrap();
        let dir = s.join(".agents/skills");
        std::fs::create_dir_all(dir.join("moai")).unwrap();
        let files = [(PathBuf::from("moai/SKILL.md"), "글\n".to_string())];
        crate::store::with_tmp_names_taken(&dir.join("moai"), "SKILL.md", || write_committed(&dir, &files, s.path()))
            .expect("`.moai/` 를 안 거치고 대상 곁에서 지으려 했다");
        assert_eq!(std::fs::read_to_string(dir.join("moai/SKILL.md")).unwrap(), "글\n");
        assert_eq!(names(&s.join(".moai")), Vec::<String>::new(), ".moai 에 찌꺼기가 남았다");

        std::fs::remove_dir(s.join(".moai")).unwrap();
        let files = [(PathBuf::from("moai/SKILL.md"), "둘째\n".to_string())];
        write_committed(&dir, &files, s.path()).expect("`.moai` 가 없는 체크아웃에서 곁으로 물러서지 않았다");
        assert_eq!(std::fs::read_to_string(dir.join("moai/SKILL.md")).unwrap(), "둘째\n");
        assert_eq!(names(&dir.join("moai")), ["SKILL.md"], "대상 곁에 찌꺼기가 남았다");
    }

    /// **옛 선언을 걷는 커밋된 설정도 임시 파일을 `.moai/` 에 짓는다**(moai-dj4j.rs4, 리뷰 moai-dj4j.n9y) —
    /// `.claude/settings.json` 은 커밋되는 파일이라, 곁에 지으면 쓰다 죽은 걸음이 `settings.json.tmp.<pid>.<n>` 을 거기
    /// 남긴다. 곁의 임시 이름을 다 막아도 선언이 걷혀야 `.moai/` 를 거친 것이다.
    #[test]
    fn an_undeclared_settings_file_is_swapped_through_dot_moai() {
        let s = crate::scratch::Scratch::new("skill-undeclare-stage");
        std::fs::create_dir_all(s.join(".moai")).unwrap();
        std::fs::create_dir_all(s.join(".claude")).unwrap();
        let file = s.join(".claude/settings.json");
        let declared = "{\n  \"extraKnownMarketplaces\": {\n    \"korean-skills\": {\"source\": {\"source\": \"github\", \
                        \"repo\": \"DaleSeo/korean-skills\"}}\n  }\n}\n";
        std::fs::write(&file, declared).unwrap();
        let step = Undeclare { market: "korean-skills", file: file.clone(), ok: None };
        let gone = crate::store::with_tmp_names_taken(&s.join(".claude"), "settings.json", || step.call(s.path()));
        assert!(gone, "`.moai/` 를 안 거치고 설정 곁에서 지으려 했다");
        let left = std::fs::read_to_string(&file).unwrap();
        assert!(left.contains("extraKnownMarketplaces") && !left.contains("korean-skills"), "{left}");
    }
}
