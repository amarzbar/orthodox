use orthodox::git::{
    get_commits_since_tag, get_current_branch, get_latest_tag, is_working_directory_clean, GitError,
};
use std::path::Path;

#[test]
fn test_repository_not_found() {
    let invalid_path = Path::new("/nonexistent/path/to/repo");
    let result = get_latest_tag(invalid_path);
    assert_eq!(result, Err(GitError::RepositoryNotFound));
}

#[test]
fn test_get_latest_tag_empty_repo() {
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let repo_path = temp_dir.path();
    git2::Repository::init(&repo_path).expect("Failed to init repo");

    let result = get_latest_tag(&repo_path);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), None);
}

#[test]
fn test_is_working_directory_clean() {
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let repo_path = temp_dir.path();
    git2::Repository::init(&repo_path).expect("Failed to init repo");

    let result = is_working_directory_clean(&repo_path);
    assert!(result.is_ok());
}
