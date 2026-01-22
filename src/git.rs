use git2::Repository;
use std::path::Path;

/// Errors that can occur during git operations
#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum GitError {
    RepositoryNotFound,
    OperationFailed(String),
    InvalidPath,
}

impl std::fmt::Display for GitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GitError::RepositoryNotFound => write!(f, "Git repository not found"),
            GitError::OperationFailed(msg) => write!(f, "Git operation failed: {}", msg),
            GitError::InvalidPath => write!(f, "Invalid repository path"),
        }
    }
}

impl std::error::Error for GitError {}

/// Gets the last tag in the repository
#[allow(dead_code)]
pub fn get_latest_tag(path: &Path) -> Result<Option<String>, GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let tag_names = repo
        .tag_names(None)
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let tags: Vec<String> = tag_names.iter().flatten().map(|s| s.to_string()).collect();

    if tags.is_empty() {
        return Ok(None);
    }

    // Sort tags to get the latest
    let mut sorted_tags = tags;
    sorted_tags.sort_by(|a, b| {
        let a_clean = a.trim_start_matches('v');
        let b_clean = b.trim_start_matches('v');

        let a_parts: Vec<&str> = a_clean.split('.').collect();
        let b_parts: Vec<&str> = b_clean.split('.').collect();

        for (ap, bp) in a_parts.iter().zip(b_parts.iter()) {
            let a_num: u32 = ap.parse().unwrap_or(0);
            let b_num: u32 = bp.parse().unwrap_or(0);

            if a_num != b_num {
                return b_num.cmp(&a_num);
            }
        }

        std::cmp::Ordering::Equal
    });

    Ok(sorted_tags.first().cloned())
}

/// Gets all commits since a specific tag
#[allow(dead_code)]
pub fn get_commits_since_tag(path: &Path, tag: Option<&str>) -> Result<Vec<String>, GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let mut revwalk = repo
        .revwalk()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    revwalk
        .push_head()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    if let Some(tag_name) = tag {
        revwalk
            .hide_glob(&format!("refs/tags/{}", tag_name))
            .map_err(|e| GitError::OperationFailed(e.to_string()))?;
    }

    let mut commits = Vec::new();

    for oid_result in revwalk {
        let oid = oid_result.map_err(|e| GitError::OperationFailed(e.to_string()))?;

        let commit = repo
            .find_commit(oid)
            .map_err(|e| GitError::OperationFailed(e.to_string()))?;

        if let Some(message) = commit.message() {
            commits.push(message.to_string());
        }
    }

    Ok(commits)
}

/// Creates a tag in the repository
#[allow(dead_code)]
pub fn create_tag(path: &Path, tag_name: &str, message: &str) -> Result<(), GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let head = repo
        .head()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let target = head
        .target()
        .ok_or_else(|| GitError::OperationFailed("HEAD is detached".to_string()))?;

    let object = repo
        .find_object(target, None)
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let sig = repo
        .signature()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    repo.tag(tag_name, &object, &sig, message, false)
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    Ok(())
}

/// Creates a commit with the given message
#[allow(dead_code)]
pub fn create_commit(path: &Path, message: &str) -> Result<String, GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let mut index = repo
        .index()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let oid = index
        .write_tree()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let tree = repo
        .find_tree(oid)
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    let sig = repo
        .signature()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    // Handle both normal commits (with parent) and initial commits (unborn branch)
    let oid = match repo.head() {
        Ok(head) => {
            // Normal case: existing HEAD
            let parent_commit = repo
                .find_commit(
                    head.target()
                        .ok_or_else(|| GitError::OperationFailed("HEAD is detached".to_string()))?,
                )
                .map_err(|e| GitError::OperationFailed(e.to_string()))?;

            repo.commit(
                Some("HEAD"),
                &sig,
                &sig,
                message,
                &tree,
                &[&parent_commit],
            )
            .map_err(|e| GitError::OperationFailed(e.to_string()))?
        }
        Err(_) => {
            // Initial commit on unborn branch (no parents)
            repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[])
                .map_err(|e| GitError::OperationFailed(e.to_string()))?
        }
    };

    Ok(oid.to_string())
}

/// Gets the current branch name
#[allow(dead_code)]
pub fn get_current_branch(path: &Path) -> Result<String, GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let head = repo
        .head()
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    head.shorthand()
        .ok_or_else(|| GitError::OperationFailed("Unable to determine current branch".to_string()))
        .map(|s| s.to_string())
}

/// Checks if the working directory is clean
#[allow(dead_code)]
pub fn is_working_directory_clean(path: &Path) -> Result<bool, GitError> {
    let repo = Repository::open(path).map_err(|_| GitError::RepositoryNotFound)?;

    let mut status_options = git2::StatusOptions::new();
    status_options.include_untracked(true);

    let statuses = repo
        .statuses(Some(&mut status_options))
        .map_err(|e| GitError::OperationFailed(e.to_string()))?;

    Ok(statuses.is_empty())
}
