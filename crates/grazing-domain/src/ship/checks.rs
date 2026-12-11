use crate::forge::{self, CheckState};
use crate::registry::ProjectRecord;
use crate::ship::{nothing_to_ship, parallel_map};
use anyhow::Result;
use grazing_schema::{ProjectCheck, ShipSummary};

pub fn snapshot(projects: &[ProjectRecord]) -> Result<Vec<ProjectCheck>> {
    let checks = parallel_map(projects, |project| {
        let Some(pull) = &project.pull_request else {
            if nothing_to_ship(project) {
                return ProjectCheck {
                    project: project.name.clone(),
                    number: None,
                    url: None,
                    state: "nothing-to-land".to_string(),
                    is_draft: false,
                    mergeable: "UNKNOWN".to_string(),
                    merge_state: String::new(),
                    review_decision: None,
                    check_state: "none".to_string(),
                    checks: Vec::new(),
                    ready: true,
                    error: None,
                };
            }
            return ProjectCheck {
                project: project.name.clone(),
                number: None,
                url: None,
                state: "missing".to_string(),
                is_draft: false,
                mergeable: "UNKNOWN".to_string(),
                merge_state: String::new(),
                review_decision: None,
                check_state: "none".to_string(),
                checks: Vec::new(),
                ready: false,
                error: Some("no pull request recorded; run `grazing pr`".to_string()),
            };
        };
        match forge::view(&project.worktree, pull.number) {
            Ok(value) => ProjectCheck {
                project: project.name.clone(),
                number: Some(value.number),
                url: Some(value.url),
                state: value.state,
                is_draft: value.is_draft,
                mergeable: value.mergeable,
                merge_state: value.merge_state,
                review_decision: value.review_decision,
                check_state: label(value.check_state).to_string(),
                checks: value.checks,
                ready: value.ready,
                error: None,
            },
            Err(error) => ProjectCheck {
                project: project.name.clone(),
                number: Some(pull.number),
                url: Some(pull.url.clone()),
                state: "error".to_string(),
                is_draft: false,
                mergeable: "UNKNOWN".to_string(),
                merge_state: String::new(),
                review_decision: None,
                check_state: "none".to_string(),
                checks: Vec::new(),
                ready: false,
                error: Some(format!("{error:#}")),
            },
        }
    });
    Ok(checks)
}

pub fn summarize(projects: &[ProjectCheck]) -> ShipSummary {
    let mut summary = ShipSummary {
        projects: projects.len(),
        ..ShipSummary::default()
    };
    for project in projects {
        match project.check_state.as_str() {
            "passing" => summary.passing += 1,
            "pending" => summary.pending += 1,
            "failing" => summary.failing += 1,
            _ => summary.none += 1,
        }
        if project.ready {
            summary.ready += 1;
        }
        if project.error.is_some() {
            summary.errors += 1;
        }
    }
    summary
}

fn label(state: CheckState) -> &'static str {
    match state {
        CheckState::Passing => "passing",
        CheckState::Pending => "pending",
        CheckState::Failing => "failing",
        CheckState::None => "none",
    }
}
