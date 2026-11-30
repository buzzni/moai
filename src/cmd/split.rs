//! 사람의 `[split]` 표(일을 어떻게 나눌지)를 읽는다. 저장하거나 트래커를 열지 않는다(moai-bpz4.8av).
//!
//! `moai writing` 과 같은 꼴이다 — 저장소의 `.moai/config.toml` 이 권하고 사용자 설정이 이긴다. 이 값을 읽고
//! 갈래를 고르는 것은 스킬의 글이다: 도구는 고른 이름만 댄다.

use super::{Ctx, R};

pub fn run(ctx: &Ctx) -> R<Vec<String>> {
    let reg = ctx.registry();
    let lang = ctx.lang();
    // **저장소의 표는 권하는 값이다** — 기본값을 덮고 사용자 설정에 진다. 설정을 읽는 것뿐이라 트래커 밖에서도,
    // 저장소 설정이 깨진 곳에서도 사람의 표는 그대로 선다 — 깨진 설정은 다른 명령이 댄다.
    let repo = crate::store::Repo::find(|| lang).ok().flatten();
    let (split, repo_problems) = match &repo {
        Some(r) => reg.split.with_repo(&r.config.split),
        None => (reg.split.clone(), Vec::new()),
    };
    let repo_file = repo.as_ref().map(|r| r.dir().join("config.toml"));
    let repo_path = repo_file.as_deref().filter(|_| !split.repo.is_empty());
    for line in crate::view::settings_problems(reg, lang).into_iter().chain(crate::view::split_problems(reg, lang)) {
        super::tell(&line);
    }
    if let Some(file) = &repo_file {
        let at = crate::text::one_line(&file.display().to_string());
        for why in &repo_problems {
            super::tell(&format!("{at}: {}", crate::view::split_trouble(lang, why)));
        }
    }
    if ctx.json {
        #[derive(serde::Serialize)]
        struct Out<'a> {
            #[serde(flatten)]
            split: &'a crate::user_config::Split,
            path: Option<&'a std::path::Path>,
            /// 저장소의 표가 값을 하나라도 댔을 때 그 파일 — 아니면 `null` 이다.
            repo_path: Option<&'a std::path::Path>,
        }
        super::json_line(&Out { split: &split, path: reg.path.as_deref(), repo_path })
    } else {
        Ok(crate::view::split(&split, reg.path.as_deref(), repo_path, lang))
    }
}
