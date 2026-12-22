use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RemovalProject {
    pub name: String,
    pub source: String,
    pub worktree: String,
    pub branch: Option<String>,
    #[serde(default)]
    pub base: Option<String>,
    pub branch_exists: bool,
    #[serde(default)]
    pub delete_branch: Option<String>,
    pub changes: usize,
    #[serde(default)]
    pub unpushed: usize,
    #[serde(default)]
    pub unmerged: Option<usize>,
    pub present: bool,
    #[serde(default)]
    pub branch_in_use: Option<String>,
    #[serde(default)]
    pub source_missing: bool,
}

impl RemovalProject {
    pub fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn unmerged_label(&self) -> String {
        self.unmerged
            .map(|value| value.to_string())
            .unwrap_or_else(|| "-".to_string())
    }

    pub fn status_label(&self) -> String {
        if !self.present {
            return "missing".to_string();
        }
        if self.changes == 0 {
            return "clean".to_string();
        }
        if self.changes == 1 {
            return "1 change".to_string();
        }
        format!("{} changes", self.changes)
    }

    pub fn branch_action(&self, keep_branches: bool) -> String {
        if keep_branches {
            return "keep".to_string();
        }
        match &self.delete_branch {
            Some(branch) => format!("delete {branch}"),
            None => "-".to_string(),
        }
    }

    pub fn blockers(
        &self,
        workspace_branch: &str,
        keep_branches: bool,
        force: bool,
        force_branch: bool,
    ) -> Vec<String> {
        let mut blockers = Vec::new();
        if self.present && self.changes > 0 && !force {
            blockers.push(format!(
                "{} has {} uncommitted change{}; rerun with --force",
                self.name,
                self.changes,
                if self.changes == 1 { "" } else { "s" }
            ));
        }
        if keep_branches {
            return blockers;
        }
        if self.source_missing {
            blockers.push(format!(
                "cannot delete branch {workspace_branch} in {}: project directory {} is missing; use --keep-branches",
                self.name, self.source
            ));
            return blockers;
        }
        if let Some(path) = &self.branch_in_use {
            blockers.push(format!(
                "branch {workspace_branch} is checked out in {path}; remove that worktree first or use --keep-branches"
            ));
        }
        if self.delete_branch.is_none() || force_branch {
            return blockers;
        }
        if self.unpushed > 0 {
            blockers.push(format!(
                "{} has {} unpushed commit{} on branch {workspace_branch}; use --keep-branches or pass --force-branch",
                self.name,
                self.unpushed,
                if self.unpushed == 1 { "" } else { "s" }
            ));
        }
        match self.unmerged {
            Some(0) => {}
            Some(count) => blockers.push(format!(
                "{} has {} commit{} not merged into base {}; use --keep-branches or pass --force-branch",
                self.name,
                count,
                if count == 1 { "" } else { "s" },
                self.base.as_deref().unwrap_or("-")
            )),
            None => blockers.push(format!(
                "{} has commits on branch {workspace_branch} that cannot be compared with a base branch; use --keep-branches or pass --force-branch",
                self.name
            )),
        }
        blockers
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RemovalPlan {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub path: String,
    pub present: bool,
    pub projects: Vec<RemovalProject>,
}

impl RemovalPlan {
    pub fn blockers(&self, keep_branches: bool, force: bool, force_branch: bool) -> Vec<String> {
        let mut blockers = Vec::new();
        for project in &self.projects {
            blockers.extend(project.blockers(&self.branch, keep_branches, force, force_branch));
        }
        blockers
    }

    pub fn deleted_branches(&self, keep_branches: bool) -> Vec<(String, String)> {
        if keep_branches {
            return Vec::new();
        }
        self.projects
            .iter()
            .filter_map(|project| {
                project
                    .delete_branch
                    .as_ref()
                    .map(|branch| (project.name.clone(), branch.clone()))
            })
            .collect()
    }
}
