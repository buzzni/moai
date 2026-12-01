//! 품은 pstack 트리를 사람의 캐시 디렉터리에 풀고 고친다(moai-usre.r4e).
//!
//! **왜 푸는가.** upstream 의 글은 디스크에 선 트리를 전제로 쓰였다 — 라우터의 `../<name>/SKILL.md`, kickoff 의
//! `Read <path>/worker.md`, 스크립트의 `<skill dir>/scripts/…`. 바이너리 안의 바이트로는 그 약속이 안 서니, 품은 것
//! (`embed`·`overlay`)을 한 번 풀어 그 자리를 댄다. 글을 고쳐 쓰지 않는다.
//!
//! 자리는 `<캐시>/moai/pstack/<핀 12자>-<digest 12자>/` 다([`dir_from`]·[`key`]). **digest 가 열쇠에 드는 까닭**: 같은
//! 핀이라도 moai 의 덧붙임이 바뀐 새 바이너리가 옛 바이너리가 푼 글을 읽지 않게. 캐시를 `.claude/` 나 `~/.claude/skills`
//! 같은 에이전트가 훑는 자리에 두지 않는다 — upstream SKILL.md 의 머리글이 스킬로 등록된다.
//!
//! **세 길이 있다 — 파일과 트리를 쓰는 길은 모두 한 번의 rename 으로 끝난다**(거절하는 길은 쓰지 않는다. 고치기는 트리 안의 링크를
//! 떼고 디렉터리를 세우는 일도 한다).
//! - 열쇠 디렉터리가 없으면 같은 부모 아래 temp 디렉터리에 다 쓰고 표식 [`MARKER`] 를 마지막에 쓴 뒤 **디렉터리째 한 번
//!   rename** 한다. 동시에 부른 쪽이 먼저 이기면 진 쪽은 제 temp 를 지우고 이긴 쪽의 트리를 쓴다 — 어느 쪽도 반쯤 쓴
//!   트리를 못 본다
//! - 있으면 매번 표와 견준다([`repair`]). 다르거나 빠진 파일은 **그 파일만** temp 에 새로 짓고 rename 한다 — 트리를 통째로
//!   갈지 않는다(이 트리에는 나중에 받아 온 파일(7)이 산다), **표에 없는 파일을 지우지 않는다**. 같은 바이트로 겹쳐도 결과가 같다
//! - 열쇠나 그 위(`<캐시>/moai/pstack`)가 링크이거나 디렉터리가 아니면 **따라가지 않고 거절한다**
//!
//! **쓸 자리는 표의 경로로만 짓는다.** 풀기 전에 모든 줄이 빌드가 쓴 검사(`build/pstack.rs` 의 `check_path`·
//! `check_case_twins`)를 다시 지난다 — 빌드가 거른 이름을 이 길이 받는 날이 없게, 같은 파일의 같은 함수다. 파일은 늘 새로
//! 지어 rename 하므로 이미 있는 링크를 따라 쓰지 않고, 트리 안의 **링크**가 디렉터리 자리를 막고 있으면 링크만 떼어 내고
//! 디렉터리를 세운다(가리키는 밖은 건드리지 않는다). 내용이 있는 **보통 파일**이 디렉터리 자리를 막고 있거나 디렉터리가
//! 파일 자리를 막고 있으면 지우지 않고 어느 것인지 대며 멈춘다 — 사람이 둔 것일 수 있다. 표식 읽기도 링크를 따라가지 않는다.
//!
//! **받아 온 파일도 이 트리에 산다**(moai-usre.4z5). `cache` 갈래 줄(statechart 스크립트·그림·로고)은 푸는 몫이 아니라
//! [`super::fetch`] 가 받아 [`place`] 로 둔다 — 파일마다 sha256 을 견준 뒤 temp+rename 이라, 반쯤 받은 파일이 트리 이름으로
//! 서지 않는다. [`repair`] 는 `embed`·`overlay` 줄만 보므로 받은 파일을 지우지 않는다. 읽는 쪽([`fetched`])은 트리의 파일을
//! **sha256 으로 다시 견준 바이트만** 낸다 — 누가 바꿔 둔 파일을 원문인 양 내지 않는다.
//!
//! 이 길은 트래커가 아니다 — `store::with_write` 와 무관하고 `.moai` 를 열지 않는다. 지난 열쇠의 디렉터리는 지우지 않는다.

use super::{DIGEST, ENTRIES, Entry, Kind, PIN_COMMIT, rules};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

/// 열쇠 디렉터리에 마지막으로 쓰는 표식 — 내용은 digest 다. 디렉터리째 rename 하니 표식 없는 열쇠는 안 생기지만, 사람이
/// 손으로 지운 것은 [`repair`] 가 다시 세운다.
pub const MARKER: &str = ".complete";

/// `<핀 12자>-<digest 12자>` — 열쇠 디렉터리의 이름.
pub fn key() -> String {
    format!("{}-{}", &PIN_COMMIT[..12], &DIGEST[..12])
}

/// 풀어 둔 트리들이 사는 디렉터리 — `<캐시>/moai/pstack`. 캐시 자리의 규칙은 svn 표와 같다
/// (`user_config::cache_home_from`): `XDG_CACHE_HOME` 은 절대 경로일 때만, 아니면 `<집>/.cache`. 둘 다 모르면 `None`.
pub fn dir_from(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    Some(crate::user_config::cache_home_from(env)?.join("moai").join("pstack"))
}

/// 이 프로세스가 쓰는 자리. **시험 빌드는 제 scratch 를 쓴다** — 사람의 `~/.cache` 를 안 건드린다.
#[cfg(not(test))]
pub fn dir() -> Option<PathBuf> {
    dir_from(|k| std::env::var_os(k))
}
#[cfg(test)]
pub fn dir() -> Option<PathBuf> {
    Some(crate::scratch::base().join(format!("moai-pstack-cache-{}", std::process::id())))
}

/// 이 바이너리의 열쇠 디렉터리 자리 — 캐시 자리를 모르면 `None`. **디스크를 안 건드린다**: 읽는 쪽(`ls`·`show`)이 푼 적이 있는지
/// 보려고 쓴다.
pub fn root() -> Option<PathBuf> {
    Some(dir()?.join(key()))
}

/// 푼 트리 — 열쇠 디렉터리와, 이번 부름이 디스크에 쓴 것의 수. 새로 지었으면 temp 디렉터리·파일·표식을 센 값이고, 고쳤으면
/// 다시 쓴 파일·세운 디렉터리·표식을 센 값이다. 0 이면 **열쇠 안에** 아무것도 안 썼다 — 동시에 지어 진 쪽은 제 temp 를 쓰고
/// 지우지만 그 수는 안 센다(열쇠에 닿은 것만 센다).
#[derive(Debug)]
pub struct Tree {
    pub root: PathBuf,
    pub wrote: usize,
}

/// 트리 경로(`/` 로 이은)를 `root` 아래의 경로로. 마디는 [`rules::check_path`] 를 지난 것만 온다.
pub fn at(root: &Path, tree_path: &str) -> PathBuf {
    tree_path.split('/').fold(root.to_path_buf(), |p, part| p.join(part))
}

/// 푸는 줄 — 바이트를 품은 것(`embed`·`overlay`). `cache` 줄은 받는 몫이다(7).
fn unpacked() -> impl Iterator<Item = &'static Entry> {
    ENTRIES.iter().filter(|e| e.kind != Kind::Cache && e.bytes.is_some())
}

fn bytes_of(e: &Entry) -> &'static [u8] {
    e.bytes.unwrap_or_default()
}

fn failed(kind: io::ErrorKind, what: impl std::fmt::Display) -> io::Error {
    io::Error::new(kind, what.to_string())
}

/// 어느 경로에서 났는지를 오류에 붙인다 — `Permission denied` 만으로는 어느 파일인지 모른다.
fn at_path(path: &Path) -> impl FnOnce(io::Error) -> io::Error + '_ {
    move |e| io::Error::new(e.kind(), format!("{}: {e}", path.display()))
}

/// 표의 모든 줄(`cache` 줄도)이 빌드의 검사를 지나는가. 빌드가 이미 막았으니 여기서 어기는 일은 없어야 하고, 어기면 아무것도
/// 풀지 않는다.
fn vet() -> io::Result<()> {
    vet_paths(ENTRIES.iter().map(|e| e.path))
}

/// [`vet`] 가 표의 경로에 거는 검사 — 시험이 나쁜 경로를 직접 먹여 이 검사가 실제로 서 있는지 본다.
fn vet_paths<'a>(paths: impl Iterator<Item = &'a str> + Clone) -> io::Result<()> {
    for path in paths.clone() {
        rules::check_path(path).map_err(|why| failed(io::ErrorKind::InvalidData, why))?;
    }
    rules::check_case_twins(paths).map_err(|why| failed(io::ErrorKind::InvalidData, why))
}

/// 곁에 두는 temp 이름 — 프로세스·시각·셈으로 갈라 두 부름이 같은 이름을 못 짓는다.
fn temp_name(tag: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NTH: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    format!(".{tag}.{}.{nanos}.{}.tmp", std::process::id(), NTH.fetch_add(1, Ordering::Relaxed))
}

/// 새 파일 하나를 짓는다 — `create_new` 라 이미 있는 것(링크 포함)을 따라 쓰지 않는다. 유닉스에서 `mode` 가 실행 비트를
/// 정한다(`755` 줄만 실행 가능). 윈도에는 실행 비트가 없다.
fn write_new(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    use std::io::Write as _;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.flush()
}

/// `path` 를 새 파일로 바꿔 놓는다 — 같은 디렉터리의 temp 에 쓰고 한 번 rename. 있던 링크는 따라가지 않고 그 자리가 바뀐다.
fn replace(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| failed(io::ErrorKind::InvalidInput, "no directory"))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = dir.join(temp_name(&name));
    let done = write_new(&temp, bytes, mode).and_then(|()| std::fs::rename(&temp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    // 파일 자리에 디렉터리가 있으면 rename 이 `Is a directory` 만 말한다 — 어느 것인지 댄다. 지우지는 않는다.
    if done.is_err() && std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
        return Err(failed(
            io::ErrorKind::AlreadyExists,
            format!("{} is a directory where the tree has a file — it is not removed; move it away", path.display()),
        ));
    }
    done.map_err(at_path(path))
}

/// 바이트열의 sha256 을 소문자 hex 로 — 받은 파일과 트리의 파일을 `MANIFEST.tsv` 의 칸과 견주는 자.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    ring::digest::digest(&ring::digest::SHA256, bytes).as_ref().iter().fold(String::with_capacity(64), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// 트리 안에 줄 하나를 둔다 — 받은 `cache` 줄의 자리다. 부모 디렉터리는 얕은 것부터 [`fix_dir`] 로 세운다(링크는 따라가지
/// 않고 뗀다) 그다음 [`replace`] 가 temp 에 쓰고 한 번 rename 한다. 두 프로세스가 같은 줄을 둬도 같은 바이트로 끝난다.
/// 바이트가 줄의 sha256 과 맞는지는 **부르는 쪽이 이미 견주었다**.
pub fn place(root: &Path, e: &Entry, bytes: &[u8]) -> io::Result<()> {
    let parts: Vec<&str> = e.path.split('/').collect();
    let mut dir = root.to_path_buf();
    for part in &parts[..parts.len() - 1] {
        dir.push(part);
        fix_dir(&dir)?;
    }
    replace(&dir.join(parts[parts.len() - 1]), bytes, e.mode)
}

/// 트리의 `cache` 줄 파일 — 보통 파일이고 sha256 이 줄과 같을 때만 그 바이트다. 링크·디렉터리·FIFO 는 읽지 않고, 바이트가
/// 다르면 `None` 이다(**읽은 바이트를 견주니** 견준 것과 낸 것이 같다).
pub fn fetched(root: &Path, e: &Entry) -> Option<Vec<u8>> {
    let path = at(root, e.path);
    let meta = std::fs::symlink_metadata(&path).ok()?;
    // 상한을 둔다 — 줄이 말하는 바이트를 넘는 파일은 읽지도 않는다.
    if !meta.is_file() || meta.len() != e.len {
        return None;
    }
    let got = std::fs::read(&path).ok()?;
    (got.len() as u64 == e.len && sha256_hex(&got) == e.sha256).then_some(got)
}

/// [`fetched`] 의 짝 — 받아 둔 파일이 실행 비트를 잃었는가(`755` 줄만, 유닉스만). 바이트는 맞는데 비트만 빠졌으면 다시 받지
/// 않고 그 자리에서 고친다.
#[cfg(unix)]
pub fn lost_exec_bit(root: &Path, e: &Entry) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    e.mode & 0o100 != 0
        && std::fs::symlink_metadata(at(root, e.path)).is_ok_and(|m| m.permissions().mode() & 0o100 == 0)
}
#[cfg(not(unix))]
pub fn lost_exec_bit(_root: &Path, _e: &Entry) -> bool {
    false
}

/// 표식의 글.
fn marker_text() -> String {
    format!("{DIGEST}\n")
}

/// 모든 파일이 이 열쇠의 표와 같도록 `base` 아래에 트리를 세우거나 고치고, 열쇠 디렉터리를 낸다. 같은 곳에 동시에 불러도
/// 둘 다 같은 경로를 받고 어느 쪽도 덜 쓴 트리를 못 본다.
pub fn materialize(base: &Path) -> io::Result<Tree> {
    vet()?;
    // 모르는 위(`<캐시>/moai`)는 따라간다 — 사람이 `~/.cache` 를 딴 디스크로 링크해 둘 수 있다. 우리 몫의 `base` 는 링크면 거절한다.
    crate::svn::cache::private_dir(base).map_err(at_path(base))?;
    // 윈도에서는 `private_dir` 이 링크를 안 가르니 여기서 다시 본다 — 우리 몫의 `base` 는 링크를 따라가지 않는다.
    let meta = std::fs::symlink_metadata(base).map_err(at_path(base))?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(failed(
            io::ErrorKind::InvalidInput,
            format!("{} is not a plain directory — it is not followed; remove it by hand", base.display()),
        ));
    }
    let name = key();
    let root = base.join(&name);
    match std::fs::symlink_metadata(&root) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => {
            return Err(failed(
                io::ErrorKind::InvalidInput,
                format!("{} is not a plain directory — it is not followed; remove it by hand", root.display()),
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if let Some(wrote) = build(base, &root, &name)? {
                return Ok(Tree { root, wrote });
            }
        }
        Err(e) => return Err(at_path(&root)(e)),
    }
    let wrote = repair(&root)?;
    Ok(Tree { root, wrote })
}

/// temp 디렉터리를 지우는 손 — 이긴 rename 뒤에는 거둔다([`Cleanup::keep`]).
struct Cleanup<'a>(Option<&'a Path>);

impl Cleanup<'_> {
    fn keep(&mut self) {
        self.0 = None;
    }
}

impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        if let Some(dir) = self.0 {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// 트리를 temp 에 다 쓰고 한 번 rename 한다. `Some(쓴 수)` 면 이 부름이 열쇠를 세웠고, `None` 이면 그 사이 남이 먼저
/// 세웠다(그쪽 트리를 쓴다 — 부르는 쪽이 [`repair`] 로 견준다).
fn build(base: &Path, root: &Path, name: &str) -> io::Result<Option<usize>> {
    let temp = base.join(temp_name(&format!("tmp-{name}")));
    // `mut` 은 unix 의 권한(0700)을 다는 데만 쓰인다 — 윈도에서는 안 쓰여 `-D warnings` 의 clippy 가 붉었다.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(&temp).map_err(at_path(&temp))?;
    let mut cleanup = Cleanup(Some(&temp));
    let mut wrote = 1;
    for e in unpacked() {
        let to = at(&temp, e.path);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(at_path(parent))?;
        }
        write_new(&to, bytes_of(e), e.mode).map_err(at_path(&to))?;
        wrote += 1;
    }
    let marker = temp.join(MARKER);
    write_new(&marker, marker_text().as_bytes(), 0o644).map_err(at_path(&marker))?;
    wrote += 1;
    match std::fs::rename(&temp, root) {
        Ok(()) => {
            cleanup.keep();
            Ok(Some(wrote))
        }
        // 졌다 — 그 사이 같은 열쇠가 섰다. 그 디렉터리가 보통 디렉터리면 쓰고, 아니면 진짜 오류다.
        Err(e) => match std::fs::symlink_metadata(root) {
            Ok(meta) if meta.is_dir() => Ok(None),
            _ => Err(at_path(root)(e)),
        },
    }
}

/// 열쇠 디렉터리를 표와 견주어 다른 것만 고친다 — 쓴 수를 낸다. 표에 없는 파일(받아 온 것·사람이 둔 것)은 안 건드린다.
fn repair(root: &Path) -> io::Result<usize> {
    // 위에서 한 번 봤지만 그 뒤에 링크로 바뀌었을 수 있다 — 쓰기 바로 앞에서 다시 본다.
    if !std::fs::symlink_metadata(root).map_err(at_path(root))?.is_dir() {
        return Err(failed(io::ErrorKind::InvalidInput, format!("{} is not a plain directory", root.display())));
    }
    let mut wrote = 0;
    // 디렉터리 — 얕은 것부터. 링크나 파일이 막고 있으면 떼고 세운다.
    let mut dirs = std::collections::BTreeSet::new();
    for e in unpacked() {
        let mut prefix = String::new();
        let parts: Vec<&str> = e.path.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            dirs.insert(prefix.clone());
        }
    }
    for dir in &dirs {
        wrote += usize::from(fix_dir(&at(root, dir))?);
    }
    for e in unpacked() {
        let path = at(root, e.path);
        if !is_current(&path, e) {
            replace(&path, bytes_of(e), e.mode)?;
            wrote += 1;
        }
    }
    let marker = root.join(MARKER);
    // 링크를 따라 읽지 않는다 — FIFO 나 `/dev/zero` 를 가리키는 표식이 이 명령을 멈추게 해서는 안 된다. 보통 파일일 때만 읽는다.
    let marker_ok = std::fs::symlink_metadata(&marker).is_ok_and(|m| m.is_file())
        && std::fs::read(&marker).ok().as_deref() == Some(marker_text().as_bytes());
    if !marker_ok {
        replace(&marker, marker_text().as_bytes(), 0o644)?;
        wrote += 1;
    }
    Ok(wrote)
}

/// 디렉터리 하나를 세운다 — 이미 보통 디렉터리면 `false`. **링크**(디렉터리를 가리켜도)는 따라가지 않고 떼어 낸다. 보통 파일이
/// 막고 있으면 지우지 않고 멈춘다 — 표에 없는 것을 지우지 않는다는 약속이다. 같은 때 남이 같은 일을 해도(링크를 먼저 떼었거나
/// 디렉터리를 먼저 세웠거나) 결과가 같다.
fn fix_dir(path: &Path) -> io::Result<bool> {
    let is_dir = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => return Ok(false),
        Ok(meta) if meta.file_type().is_symlink() => {
            let gone = std::fs::remove_file(path);
            // 윈도의 디렉터리 링크는 `remove_dir` 로 뗀다 — 그 사이 남이 진짜 디렉터리를 세웠으면 그것을 건드리지 않는다.
            #[cfg(windows)]
            let gone = gone.or_else(|e| match std::fs::symlink_metadata(path) {
                Ok(m) if m.file_type().is_symlink() => std::fs::remove_dir(path),
                _ => Err(e),
            });
            match gone {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                // 남이 그 사이 떼고 디렉터리를 세웠다 — 그것이면 됐다.
                Err(_) if is_dir(path) => return Ok(false),
                Err(e) => return Err(at_path(path)(e)),
            }
        }
        Ok(_) => {
            return Err(failed(
                io::ErrorKind::AlreadyExists,
                format!(
                    "{} is a file where the tree has a directory — it is not removed; move it away",
                    path.display()
                ),
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(at_path(path)(e)),
    }
    match std::fs::create_dir(path) {
        Ok(()) => Ok(true),
        // 같은 때 남이 세웠다.
        Err(_) if is_dir(path) => Ok(true),
        Err(e) => Err(at_path(path)(e)),
    }
}

/// 파일이 표의 줄과 같은가 — 보통 파일이고(링크가 아니고), 바이트가 같고, `755` 줄이면 실행 비트가 선다.
fn is_current(path: &Path, e: &Entry) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return false };
    if !meta.is_file() || meta.len() != e.len {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        // `755` 줄만 실행 비트를 본다. 모드를 못 담는 디스크(vfat·CIFS)에서 `644` 줄까지 견주면 매 부름이 그 파일을 다시 쓴다.
        if e.mode & 0o100 != 0 && meta.permissions().mode() & 0o100 == 0 {
            return false;
        }
    }
    std::fs::read(path).is_ok_and(|got| got == bytes_of(e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |k| pairs.iter().find(|(name, _)| *name == k).map(|(_, v)| OsString::from(v))
    }

    #[test]
    fn the_place_follows_the_svn_rule_for_the_cache_home() {
        let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        let abs = if cfg!(windows) { "C:\\cache" } else { "/cache" };
        let h = if cfg!(windows) { "C:\\home" } else { "/home/u" };
        let got = dir_from(env(&[("XDG_CACHE_HOME", abs), (home, h)])).unwrap();
        assert_eq!(got, Path::new(abs).join("moai").join("pstack"));
        // 상대 경로의 XDG_CACHE_HOME 은 쓰지 않는다 — 집으로 간다.
        let got = dir_from(env(&[("XDG_CACHE_HOME", "cache"), (home, h)])).unwrap();
        assert_eq!(got, Path::new(h).join(".cache").join("moai").join("pstack"));
        assert!(dir_from(env(&[])).is_none());
    }

    #[test]
    fn the_key_names_the_pin_and_the_table() {
        let k = key();
        assert_eq!(k.len(), 25);
        assert!(k.starts_with(&PIN_COMMIT[..12]) && k.ends_with(&DIGEST[..12]));
    }

    #[test]
    fn the_unpacked_tree_is_the_table_byte_for_byte_and_nothing_stays_beside_it() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("moai").join("pstack");
        let tree = materialize(&base).unwrap();
        assert!(tree.wrote > 100, "{tree:?}");
        assert_eq!(tree.root, base.join(key()));
        for e in unpacked() {
            assert_eq!(std::fs::read(at(&tree.root, e.path)).unwrap(), bytes_of(e), "{}", e.path);
        }
        assert_eq!(std::fs::read_to_string(tree.root.join(MARKER)).unwrap(), marker_text());
        // 부모에는 열쇠 하나뿐 — temp 가 남지 않는다.
        let names: Vec<String> =
            std::fs::read_dir(&base).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec![key()]);
        // 캐시 줄은 풀지 않는다.
        assert!(ENTRIES.iter().filter(|e| e.kind == Kind::Cache).all(|e| !at(&tree.root, e.path).exists()));
    }

    #[test]
    fn the_second_call_writes_nothing() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let first = materialize(&base).unwrap();
        assert!(first.wrote > 0);
        let second = materialize(&base).unwrap();
        assert_eq!(second.root, first.root);
        assert_eq!(second.wrote, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_script_row_is_executable_and_the_directories_are_private() {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let mut scripts = 0;
        for e in unpacked() {
            let mode = std::fs::metadata(at(&tree.root, e.path)).unwrap().permissions().mode();
            assert_eq!(mode & 0o100 != 0, e.mode & 0o100 != 0, "{}: {mode:o}", e.path);
            scripts += usize::from(e.mode == 0o755);
        }
        assert!(scripts >= 3, "the table has script rows");
        assert_eq!(std::fs::metadata(&base).unwrap().permissions().mode() & 0o077, 0, "the cache directory is private");
        assert_eq!(std::fs::metadata(&tree.root).unwrap().permissions().mode() & 0o077, 0);
    }

    /// 표의 첫 `embed` 줄 하나 — 고치기 시험이 부술 파일.
    fn some_file() -> &'static Entry {
        unpacked().find(|e| e.path.ends_with("SKILL.md") && e.len > 0).unwrap()
    }

    #[test]
    fn a_missing_or_changed_file_is_repaired_alone_and_a_stranger_is_left() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let (gone, changed) = (some_file(), unpacked().filter(|e| e.path.ends_with("SKILL.md")).nth(1).unwrap());
        // 표에 없는 파일 — 받아 온 것(7)이 설 자리이거나 사람이 둔 것.
        let stranger = at(&tree.root, "pstack/assets/logo.png");
        std::fs::create_dir_all(stranger.parent().unwrap()).unwrap();
        std::fs::write(&stranger, b"a stand-in").unwrap();
        std::fs::remove_file(at(&tree.root, gone.path)).unwrap();
        std::fs::write(at(&tree.root, changed.path), b"edited").unwrap();
        let again = materialize(&base).unwrap();
        assert_eq!(again.wrote, 2, "one file made again and one rewritten, nothing else");
        assert_eq!(std::fs::read(at(&tree.root, gone.path)).unwrap(), bytes_of(gone));
        assert_eq!(std::fs::read(at(&tree.root, changed.path)).unwrap(), bytes_of(changed));
        assert_eq!(std::fs::read(&stranger).unwrap(), b"a stand-in");
        assert_eq!(materialize(&base).unwrap().wrote, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_lost_exec_bit_is_set_again() {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let script = unpacked().find(|e| e.mode == 0o755).unwrap();
        let path = at(&tree.root, script.path);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(materialize(&base).unwrap().wrote, 1);
        assert_ne!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o100, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_where_a_file_belongs_is_replaced_and_what_it_pointed_at_is_untouched() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let victim = scratch.path().join("victim.txt");
        std::fs::write(&victim, b"mine").unwrap();
        let e = some_file();
        let path = at(&tree.root, e.path);
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&victim, &path).unwrap();
        assert_eq!(materialize(&base).unwrap().wrote, 1);
        assert_eq!(std::fs::read(&victim).unwrap(), b"mine", "the link was not written through");
        assert!(std::fs::symlink_metadata(&path).unwrap().is_file());
        assert_eq!(std::fs::read(&path).unwrap(), bytes_of(e));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_where_a_directory_belongs_is_cut_and_the_outside_is_untouched() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let outside = scratch.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        let e = some_file();
        let dir = at(&tree.root, e.path).parent().unwrap().to_path_buf();
        std::fs::remove_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(&outside, &dir).unwrap();
        materialize(&base).unwrap();
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0, "nothing went through the link");
        assert!(std::fs::symlink_metadata(&dir).unwrap().is_dir());
        assert_eq!(std::fs::read(at(&tree.root, e.path)).unwrap(), bytes_of(e));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_place_of_the_key_or_the_cache_directory_is_refused() {
        let scratch = Scratch::new("pstack-cache");
        let outside = scratch.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        // 열쇠가 링크
        let base = scratch.path().join("pstack");
        std::fs::create_dir(&base).unwrap();
        std::os::unix::fs::symlink(&outside, base.join(key())).unwrap();
        let err = materialize(&base).unwrap_err();
        assert!(err.to_string().contains("not a plain directory"), "{err}");
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
        // 캐시 디렉터리 자신이 링크
        let linked = scratch.path().join("linked");
        std::os::unix::fs::symlink(&outside, &linked).unwrap();
        assert!(materialize(&linked).is_err());
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0, "nothing was written through either link");
    }

    #[test]
    fn a_plain_file_where_the_key_belongs_is_refused() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        std::fs::create_dir(&base).unwrap();
        std::fs::write(base.join(key()), b"x").unwrap();
        assert!(materialize(&base).is_err());
        assert_eq!(std::fs::read(base.join(key())).unwrap(), b"x");
    }

    #[test]
    fn eight_threads_building_at_once_all_get_one_whole_tree_and_leave_no_temp() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let roots: Vec<PathBuf> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8).map(|_| s.spawn(|| materialize(&base).unwrap().root)).collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(roots.iter().all(|r| *r == roots[0]));
        let names: Vec<String> =
            std::fs::read_dir(&base).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec![key()], "no temp directory is left");
        for e in unpacked() {
            assert_eq!(std::fs::read(at(&roots[0], e.path)).unwrap(), bytes_of(e), "{}", e.path);
        }
        assert_eq!(materialize(&base).unwrap().wrote, 0);
    }

    #[test]
    fn the_table_is_vetted_by_the_checks_the_build_runs() {
        vet().unwrap();
        // 검사가 실제로 서 있다 — 나쁜 경로를 먹이면 거절한다(검사를 걷으면 붉어진다).
        for bad in
            [["pstack/x", "../y"], ["pstack/NUL", "pstack/ok"], ["pstack/a:b", "pstack/ok"], ["pstack/Ab", "pstack/aB"]]
        {
            assert!(vet_paths(bad.into_iter()).is_err(), "{bad:?}");
        }
        assert!(vet_paths(["pstack/a", "pstack/b"].into_iter()).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_marker_that_is_a_link_to_a_fifo_does_not_hang_the_command() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let fifo = scratch.path().join("fifo");
        let made = std::process::Command::new("mkfifo").arg(&fifo).status().map(|s| s.success()).unwrap_or(false);
        if !made {
            return; // mkfifo 가 없는 기계 — 이 시험은 못 선다
        }
        std::fs::remove_file(tree.root.join(MARKER)).unwrap();
        std::os::unix::fs::symlink(&fifo, tree.root.join(MARKER)).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(materialize(&base).map(|t| t.wrote));
        });
        let got = rx.recv_timeout(std::time::Duration::from_secs(20)).expect("hung on the FIFO");
        assert_eq!(got.unwrap(), 1, "the marker is made again, nothing else");
    }

    #[test]
    fn a_regular_file_where_a_directory_belongs_is_kept_and_named() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let e = some_file();
        let dir = at(&tree.root, e.path).parent().unwrap().to_path_buf();
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::write(&dir, b"someone's notes").unwrap();
        let err = materialize(&base).unwrap_err();
        assert!(err.to_string().contains("is a file where the tree has a directory"), "{err}");
        assert_eq!(std::fs::read(&dir).unwrap(), b"someone's notes", "not removed");
    }

    #[test]
    fn a_directory_where_a_file_belongs_is_kept_and_named() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let path = at(&tree.root, some_file().path);
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("mine.txt"), b"x").unwrap();
        let err = materialize(&base).unwrap_err();
        assert!(err.to_string().contains("is a directory where the tree has a file"), "{err}");
        assert!(path.join("mine.txt").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn many_repairs_at_once_over_a_link_in_a_directory_place_all_succeed() {
        let scratch = Scratch::new("pstack-cache");
        let base = scratch.path().join("pstack");
        let tree = materialize(&base).unwrap();
        let outside = scratch.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        let dir = at(&tree.root, some_file().path).parent().unwrap().to_path_buf();
        for _ in 0..20 {
            std::fs::remove_dir_all(&dir).unwrap();
            std::os::unix::fs::symlink(&outside, &dir).unwrap();
            std::thread::scope(|s| {
                let handles: Vec<_> = (0..8).map(|_| s.spawn(|| materialize(&base))).collect();
                for h in handles {
                    h.join().unwrap().unwrap();
                }
            });
            assert!(std::fs::symlink_metadata(&dir).unwrap().is_dir());
        }
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    }
}
