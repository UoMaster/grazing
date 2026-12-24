use anyhow::{Result, bail};
use grazing_schema::ResolvedBase;
use std::collections::HashSet;
use std::path::Path;

pub struct BaseMetadata {
    pub base_oid: Option<String>,
    pub base_upstream: Option<String>,
}

fn git_text(path: &Path, args: &[&str]) -> Option<String> {
    let output = super::run_read(path, args).ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

pub fn resolve_commit(path: &Path, reference: &str) -> Option<String> {
    git_text(
        path,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{reference}^{{commit}}"),
        ],
    )
}

fn local_branch_oid(path: &Path, branch: &str) -> Option<String> {
    git_text(
        path,
        &[
            "show-ref",
            "--verify",
            "--hash",
            &format!("refs/heads/{branch}"),
        ],
    )
}

fn upstream_of(path: &Path, branch: &str) -> Option<String> {
    let full = format!("refs/heads/{branch}");
    let text = git_text(path, &["for-each-ref", "--format=%(upstream:short)", &full])?;
    let name = text.lines().next()?.trim();
    if name.is_empty() || name == full {
        None
    } else {
        Some(name.to_string())
    }
}

fn is_ancestor(path: &Path, ancestor: &str, descendant: &str) -> bool {
    super::run_read(path, &["merge-base", "--is-ancestor", ancestor, descendant])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn merge_base_single(path: &Path, left: &str, right: &str) -> Option<String> {
    let text = git_text(path, &["merge-base", left, right])?;
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.to_string())
    }
}

pub fn base_metadata(path: &Path, base: &str) -> BaseMetadata {
    let base_oid = resolve_commit(path, base);
    let mut base_upstream = None;
    if local_branch_oid(path, base).is_some()
        && let Some(upstream) = upstream_of(path, base)
        && resolve_commit(path, &upstream).is_some()
    {
        base_upstream = Some(upstream);
    }
    BaseMetadata {
        base_oid,
        base_upstream,
    }
}

fn select_effective(
    path: &Path,
    recorded: &str,
    base_upstream: Option<&str>,
) -> Option<(String, String)> {
    let local_oid = local_branch_oid(path, recorded);
    let recorded_oid = local_oid.clone().or_else(|| resolve_commit(path, recorded));
    if local_oid.is_some() {
        let upstream = base_upstream
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| upstream_of(path, recorded));
        if let Some(upstream) = upstream
            && let Some(upstream_oid) = resolve_commit(path, &upstream)
        {
            let local_is_ancestor = local_oid
                .as_deref()
                .is_none_or(|local| is_ancestor(path, local, &upstream_oid));
            if local_is_ancestor {
                return Some((upstream, upstream_oid));
            }
            if let Some(local_oid) = local_oid {
                return Some((recorded.to_string(), local_oid));
            }
        }
    }
    if let Some(oid) = recorded_oid {
        return Some((recorded.to_string(), oid));
    }
    if local_oid.is_none()
        && let Some(upstream) = base_upstream
            .map(str::trim)
            .filter(|value| !value.is_empty())
        && let Some(oid) = resolve_commit(path, upstream)
    {
        return Some((upstream.to_string(), oid));
    }
    None
}

fn commit_time(path: &Path, oid: &str) -> i64 {
    git_text(path, &["show", "-s", "--format=%ct", oid])
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn newest(path: &Path, candidates: &[&String]) -> String {
    let mut best = candidates[0].to_string();
    let mut best_time = commit_time(path, &best);
    for candidate in candidates.iter().skip(1) {
        let candidate: &String = candidate;
        let time = commit_time(path, candidate);
        if time > best_time || (time == best_time && candidate.as_str() > best.as_str()) {
            best = candidate.to_string();
            best_time = time;
        }
    }
    best
}

fn choose_candidate(path: &Path, ref_name: &str, candidates: &[String]) -> String {
    if candidates.len() == 1 {
        return candidates[0].clone();
    }
    if let Some(text) = git_text(path, &["rev-list", "--first-parent", ref_name]) {
        let lineage = text.lines().collect::<HashSet<&str>>();
        let matching = candidates
            .iter()
            .filter(|candidate| lineage.contains(candidate.as_str()))
            .collect::<Vec<_>>();
        if matching.len() == 1 {
            return matching[0].clone();
        }
        if matching.len() > 1 {
            return newest(path, &matching);
        }
    }
    let all = candidates.iter().collect::<Vec<_>>();
    newest(path, &all)
}

fn short_oid(oid: &str) -> &str {
    &oid[..oid.len().min(12)]
}

pub fn comparison_ref(resolved: &ResolvedBase) -> &str {
    if resolved.fallback.is_some() {
        &resolved.merge_base
    } else {
        resolved.ref_name.as_deref().unwrap_or(&resolved.merge_base)
    }
}

pub fn resolve_base(
    path: &Path,
    recorded: &str,
    base_oid: Option<&str>,
    base_upstream: Option<&str>,
) -> Result<ResolvedBase> {
    let dir = crate::util::simplify_path(path);
    let base_oid_input = base_oid.map(str::trim).filter(|value| !value.is_empty());
    let base_oid_valid = base_oid_input.and_then(|oid| resolve_commit(&dir, oid));
    let selected = select_effective(&dir, recorded, base_upstream);
    let (ref_name, ref_oid) = match selected {
        Some((name, oid)) => (Some(name), Some(oid)),
        None => (None, None),
    };
    let mut warning = ref_name
        .as_deref()
        .filter(|name| *name != recorded)
        .map(|name| format!("base {recorded} uses upstream {name}"));
    let mut candidates = Vec::new();
    let mut merge_error: Option<String> = None;
    if let Some(name) = ref_name.as_deref() {
        let output = super::run_read(&dir, &["merge-base", "--all", name, "HEAD"])?;
        if output.status.success() {
            candidates = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect();
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let message = stderr.trim();
            merge_error = Some(if message.is_empty() {
                format!(
                    "no common ancestor between {recorded} and HEAD in {}",
                    dir.display()
                )
            } else {
                format!(
                    "cannot find merge base between {recorded} and HEAD in {}: {message}",
                    dir.display()
                )
            });
        }
    }
    let mut fallback = None;
    let merge_base;
    if candidates.is_empty() {
        if let Some(oid) = base_oid_valid.as_deref() {
            if is_ancestor(&dir, oid, "HEAD") {
                fallback = Some("base_oid".to_string());
                warning = Some(if ref_name.is_some() {
                    format!(
                        "base {recorded} was rewritten or lacks shared history; using stored base commit {}",
                        short_oid(oid)
                    )
                } else {
                    format!(
                        "base {recorded} was not found; using stored base commit {}",
                        short_oid(oid)
                    )
                });
                merge_base = oid.to_string();
            } else if let Some(candidate) = merge_base_single(&dir, oid, "HEAD") {
                fallback = Some("base_oid_merge".to_string());
                warning = Some(format!(
                    "base {recorded} does not share history with HEAD; using merge base {} with stored base commit {}",
                    short_oid(&candidate),
                    short_oid(oid)
                ));
                merge_base = candidate;
            } else if let Some(error) = merge_error {
                bail!("{error}");
            } else {
                bail!("base branch {recorded} not found in {}", dir.display());
            }
        } else if ref_name.is_none() {
            if resolve_commit(&dir, recorded).is_none() {
                bail!("base branch {recorded} not found in {}", dir.display());
            }
            if let Some(error) = merge_error {
                bail!("{error}");
            }
            bail!(
                "no common ancestor between {recorded} and HEAD in {}",
                dir.display()
            );
        } else if let Some(error) = merge_error {
            bail!("{error}");
        } else {
            bail!(
                "no common ancestor between {recorded} and HEAD in {}",
                dir.display()
            );
        }
    } else if candidates.len() == 1 {
        let candidate = &candidates[0];
        if let Some(oid) = base_oid_valid.as_deref() {
            if candidate == oid || is_ancestor(&dir, oid, candidate) {
                merge_base = candidate.clone();
            } else if is_ancestor(&dir, oid, "HEAD") {
                fallback = Some("base_oid".to_string());
                warning = Some(format!(
                    "base {recorded} was rewritten; using stored base commit {}",
                    short_oid(oid)
                ));
                merge_base = oid.to_string();
            } else {
                merge_base = candidate.clone();
            }
        } else {
            merge_base = candidate.clone();
        }
    } else {
        let selected_candidates;
        if let Some(oid) = base_oid_valid.as_deref() {
            if is_ancestor(&dir, oid, "HEAD") {
                let acceptable = candidates
                    .iter()
                    .filter(|candidate| {
                        candidate.as_str() == oid || is_ancestor(&dir, oid, candidate)
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                if acceptable.is_empty() {
                    fallback = Some("base_oid".to_string());
                    warning = Some(format!(
                        "base {recorded} was rewritten; using stored base commit {}",
                        short_oid(oid)
                    ));
                    return Ok(ResolvedBase {
                        recorded: recorded.to_string(),
                        ref_name,
                        ref_oid,
                        base_oid: base_oid_valid.clone(),
                        merge_base: oid.to_string(),
                        fallback,
                        warning,
                        candidates,
                    });
                }
                selected_candidates = acceptable;
            } else {
                selected_candidates = candidates.clone();
            }
        } else {
            selected_candidates = candidates.clone();
        }
        let name = ref_name.as_deref().unwrap_or(recorded);
        merge_base = choose_candidate(&dir, name, &selected_candidates);
    }
    Ok(ResolvedBase {
        recorded: recorded.to_string(),
        ref_name,
        ref_oid,
        base_oid: base_oid_valid,
        merge_base,
        fallback,
        warning,
        candidates,
    })
}

pub fn resolve_project_base(
    path: &Path,
    project: &crate::registry::ProjectRecord,
) -> Result<ResolvedBase> {
    let base = project
        .base
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("no recorded base branch"))?;
    resolve_base(
        path,
        base,
        project.base_oid.as_deref(),
        project.base_upstream.as_deref(),
    )
}
