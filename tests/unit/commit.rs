use orthodox::commit::{
    determine_version_bump, is_valid_type, parse_commit, CommitError, ConventionalCommit,
    VersionBump,
};
use std::collections::HashMap;

#[test]
fn test_parse_simple_commit() {
    let msg = "feat: add new feature";
    let commit = parse_commit(msg).unwrap();

    assert_eq!(commit.commit_type, "feat");
    assert_eq!(commit.scope, None);
    assert_eq!(commit.description, "add new feature");
    assert!(!commit.breaking);
}

#[test]
fn test_parse_commit_with_scope() {
    let msg = "fix(api): handle null pointer";
    let commit = parse_commit(msg).unwrap();

    assert_eq!(commit.commit_type, "fix");
    assert_eq!(commit.scope, Some("api".to_string()));
    assert_eq!(commit.description, "handle null pointer");
    assert!(!commit.breaking);
}

#[test]
fn test_parse_commit_with_breaking_mark() {
    let msg = "feat!: breaking change";
    let commit = parse_commit(msg).unwrap();

    assert!(commit.breaking);
}

#[test]
fn test_parse_commit_with_body() {
    let msg = "fix: resolve issue\n\nThis fixes the critical bug";
    let commit = parse_commit(msg).unwrap();

    assert_eq!(commit.description, "resolve issue");
    assert!(commit.body.is_some());
}

#[test]
fn test_invalid_commit_format() {
    let msg = "invalid commit message";
    assert_eq!(parse_commit(msg), Err(CommitError::InvalidFormat));
}

#[test]
fn test_missing_type() {
    let msg = ": no type";
    assert_eq!(parse_commit(msg), Err(CommitError::InvalidFormat));
}

#[test]
fn test_missing_description() {
    let msg = "feat:";
    assert_eq!(parse_commit(msg), Err(CommitError::InvalidFormat));
}

#[test]
fn test_is_valid_type() {
    assert!(is_valid_type("feat"));
    assert!(is_valid_type("fix"));
    assert!(is_valid_type("docs"));
    assert!(is_valid_type("style"));
    assert!(is_valid_type("refactor"));
    assert!(is_valid_type("perf"));
    assert!(is_valid_type("test"));
    assert!(is_valid_type("chore"));
    assert!(is_valid_type("ci"));
    assert!(!is_valid_type("invalid"));
}

#[test]
fn test_determine_version_bump_major() {
    let commits = vec![ConventionalCommit {
        commit_type: "feat".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: true,
        footer: HashMap::new(),
    }];

    assert_eq!(determine_version_bump(&commits), VersionBump::Major);
}

#[test]
fn test_determine_version_bump_minor() {
    let commits = vec![ConventionalCommit {
        commit_type: "feat".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: false,
        footer: HashMap::new(),
    }];

    assert_eq!(determine_version_bump(&commits), VersionBump::Minor);
}

#[test]
fn test_determine_version_bump_patch() {
    let commits = vec![ConventionalCommit {
        commit_type: "fix".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: false,
        footer: HashMap::new(),
    }];

    assert_eq!(determine_version_bump(&commits), VersionBump::Patch);
}

#[test]
fn test_determine_version_bump_none() {
    let commits = vec![ConventionalCommit {
        commit_type: "chore".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: false,
        footer: HashMap::new(),
    }];

    assert_eq!(determine_version_bump(&commits), VersionBump::None);
}

#[test]
fn test_parse_commit_with_scope_and_breaking() {
    let msg = "refactor(core)!: restructure API\n\nThis is a breaking change";
    let commit = parse_commit(msg).unwrap();

    assert_eq!(commit.commit_type, "refactor");
    assert_eq!(commit.scope, Some("core".to_string()));
    assert!(commit.breaking);
}

#[test]
fn test_empty_commit_message() {
    assert_eq!(parse_commit(""), Err(CommitError::InvalidFormat));
}
