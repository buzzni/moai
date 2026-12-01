//! 사람의 모델 표를 읽는다. 저장하거나 트래커를 열지 않는다.

use super::{Ctx, R};

pub fn run(ctx: &Ctx) -> R<Vec<String>> {
    let reg = ctx.registry();
    let lang = ctx.lang();
    // **저장소의 표는 권하는 값이다**(moai-w25x.jud) — 기본값을 덮고 사용자 설정에 진다. 설정을 읽는 것뿐이라
    // 트래커 밖에서도, 저장소 설정이 깨진 곳에서도 사람의 표는 그대로 선다 — 깨진 설정은 다른 명령이 댄다.
    let repo = crate::store::Repo::find(|| lang).ok().flatten();
    let (models, repo_problems) = match &repo {
        Some(r) => reg.models.with_repo(&r.config.models),
        None => (reg.models.clone(), Vec::new()),
    };
    // **조각마다 잇는다**(moai-lag7.951) — `.moai/config.toml` 을 통째로 이으면 Windows 에서 가름선이 섞인 철자가 선다.
    let repo_file = repo.as_ref().map(|r| r.dir().join("config.toml"));
    let repo_path = repo_file.as_deref().filter(|_| !models.repo.is_empty());
    // 파일 자체의 탈과 키의 탈은 따로 든다. 성한 키는 살리고 종료 0으로 알린다. pstack 에서도 `[models]` 의 탈은 다 낸다 —
    // 같은 사용자 설정을 기본 규칙 저장소가 읽으니, 여기서 안 알리면 거기서 먹지 않는 까닭을 못 찾는다(리뷰 moai-x3nq.uq1 6번).
    for line in crate::view::settings_problems(reg, lang).into_iter().chain(crate::view::models_problems(reg, lang)) {
        super::tell(&line);
    }
    if let Some(file) = &repo_file {
        let at = crate::text::one_line(&file.display().to_string());
        for why in &repo_problems {
            super::tell(&format!("{at}: {}", crate::view::models_trouble(lang, why)));
        }
    }
    // **pstack 이면 표가 pstack 의 역할로 바뀐다**(2026-12-02 사용자 결정, `moai-x3nq`). 규칙은 저장소가 권하고 사람이
    // 이긴다 — `cmd::split::rule` 과 같은 자다. 기본 규칙이면 이 갈래를 안 타니 출력이 바이트째 그대로고, 깨진
    // `[pstack.models]` 의 탈도 안 낸다.
    let rule = match &repo {
        Some(r) => reg.split.with_repo(&r.config.split).0.rule(),
        None => reg.split.rule(),
    };
    if rule == crate::user_config::SplitRule::Pstack {
        return pstack(ctx, &models, repo.as_ref(), repo_file.as_deref());
    }
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Out<'a> {
            #[serde(flatten)]
            models: &'a crate::user_config::Models,
            path: Option<&'a std::path::Path>,
            /// 저장소의 표가 값을 하나라도 댔을 때 그 파일 — 아니면 `null` 이다.
            repo_path: Option<&'a std::path::Path>,
        }
        super::json_line(&Out { models: &models, path: reg.path.as_deref(), repo_path })
    } else {
        Ok(crate::view::models(&models, reg.path.as_deref(), repo_path, lang))
    }
}

/// 분할 규칙이 `pstack` 일 때의 표 — `[pstack.models]` 의 역할마다 모델과 effort, 그리고 `[models]` 에서 `codex` 하나.
/// pstack 에 짝이 없는 `codex` 만 `[models]` 에서 읽는다(Codex 일꾼은 서브에이전트가 아니다).
fn pstack(
    ctx: &Ctx,
    models: &crate::user_config::Models,
    repo: Option<&crate::store::Repo>,
    repo_file: Option<&std::path::Path>,
) -> R<Vec<String>> {
    let reg = ctx.registry();
    let lang = ctx.lang();
    let (table, repo_problems) = match repo {
        Some(r) => reg.pstack_models.with_repo(&r.config.pstack_models),
        None => (reg.pstack_models.clone(), Vec::new()),
    };
    for why in &reg.pstack_models_problems {
        let said = crate::view::pstack_trouble(lang, why);
        super::tell(&match reg.path.as_deref() {
            Some(at) => format!("{}: {said}", crate::text::one_line(&at.display().to_string())),
            None => said,
        });
    }
    if let Some(file) = repo_file {
        let at = crate::text::one_line(&file.display().to_string());
        for why in &repo_problems {
            super::tell(&format!("{at}: {}", crate::view::pstack_trouble(lang, why)));
        }
    }
    let codex = |list: &[String]| list.iter().any(|k| k == "codex");
    let mut written = table.written.clone();
    if codex(&models.written) {
        written.push("codex".into());
    }
    let mut from_repo = table.repo.clone();
    if codex(&models.repo) {
        from_repo.push("codex".into());
    }
    let repo_path = repo_file.filter(|_| !from_repo.is_empty());
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Out<'a> {
            #[serde(flatten)]
            roles: &'a std::collections::BTreeMap<&'static str, crate::user_config::PstackRole>,
            codex: &'a str,
            written: &'a [String],
            repo: &'a [String],
            path: Option<&'a std::path::Path>,
            repo_path: Option<&'a std::path::Path>,
        }
        super::json_line(&Out {
            roles: &table.roles,
            codex: &models.values["codex"],
            written: &written,
            repo: &from_repo,
            path: reg.path.as_deref(),
            repo_path,
        })
    } else {
        Ok(crate::view::pstack_models(
            &table,
            &models.values["codex"],
            &written,
            &from_repo,
            reg.path.as_deref(),
            repo_path,
            lang,
        ))
    }
}
