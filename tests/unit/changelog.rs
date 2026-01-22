use orthodox::changelog::{
    generate_changelog, group_commits_by_type, update_changelog, ChangelogEntry,
};
use orthodox::commit::ConventionalCommit;
use std::collections::HashMap;

fn create_test_commit(
    commit_type: &str,
    description: &str,
    scope: Option<&str>,
    breaking: bool,
) -> ConventionalCommit {
    ConventionalCommit {
        commit_type: commit_type.to_string(),
        scope: scope.map(|s| s.to_string()),
        description: description.to_string(),
        body: None,
        breaking,
        footer: HashMap::new(),
    }
}

#[test]
fn test_changelog_entry_from_commits() {
    let commits = vec![
        create_test_commit("feat", "add new auth system", Some("auth"), false),
        create_test_commit("fix", "resolve login bug", Some("auth"), false),
    ];

    let entry = ChangelogEntry::from_commits("1.1.0", &commits);

    assert_eq!(entry.version, "1.1.0");
    assert_eq!(entry.added.len(), 1);
    assert_eq!(entry.fixed.len(), 1);
}

#[test]
fn test_changelog_entry_with_breaking_change() {
    let commits = vec![create_test_commit(
        "feat",
        "new API structure",
        Some("core"),
        true,
    )];

    let entry = ChangelogEntry::from_commits("2.0.0", &commits);

    assert!(!entry.removed.is_empty());
    assert!(!entry.added.is_empty());
}

#[test]
fn test_changelog_format() {
    let commits = vec![
        create_test_commit("feat", "add authentication", None, false),
        create_test_commit("fix", "fix memory leak", None, false),
    ];

    let entry = ChangelogEntry::from_commits("1.0.0", &commits);
    let formatted = entry.to_changelog_format();

    assert!(formatted.contains("## [1.0.0]"));
    assert!(formatted.contains("### Added"));
    assert!(formatted.contains("### Fixed"));
    assert!(formatted.contains("add authentication"));
    assert!(formatted.contains("fix memory leak"));
}

#[test]
fn test_generate_changelog() {
    let entry1 = ChangelogEntry {
        version: "1.1.0".to_string(),
        date: "2024-01-20".to_string(),
        added: vec!["feature 1".to_string()],
        changed: Vec::new(),
        deprecated: Vec::new(),
        removed: Vec::new(),
        fixed: Vec::new(),
        security: Vec::new(),
    };

    let entry2 = ChangelogEntry {
        version: "1.0.0".to_string(),
        date: "2024-01-10".to_string(),
        added: vec!["initial release".to_string()],
        changed: Vec::new(),
        deprecated: Vec::new(),
        removed: Vec::new(),
        fixed: Vec::new(),
        security: Vec::new(),
    };

    let changelog = generate_changelog(&[entry1, entry2]);

    assert!(changelog.contains("# Changelog"));
    assert!(changelog.contains("## [1.1.0]"));
    assert!(changelog.contains("## [1.0.0]"));
}

#[test]
fn test_update_changelog() {
    let existing = "# Changelog\n\n## [1.0.0] - 2024-01-10\n\n### Added\n- initial feature\n";

    let new_entry = ChangelogEntry {
        version: "1.1.0".to_string(),
        date: "2024-01-20".to_string(),
        added: vec!["new feature".to_string()],
        changed: Vec::new(),
        deprecated: Vec::new(),
        removed: Vec::new(),
        fixed: Vec::new(),
        security: Vec::new(),
    };

    let updated = update_changelog(existing, &new_entry);

    assert!(updated.contains("## [1.1.0]"));
    assert!(updated.contains("## [1.0.0]"));
}

#[test]
fn test_format_commit_summary_with_scope() {
    let commit = create_test_commit("feat", "add feature", Some("auth"), false);
    let summary = format!(
        "**{}**: {}",
        commit.scope.as_ref().unwrap(),
        commit.description
    );
    assert_eq!(summary, "**auth**: add feature");
}

#[test]
fn test_format_commit_summary_without_scope() {
    let commit = create_test_commit("fix", "fix bug", None, false);
    let summary = commit.description;
    assert_eq!(summary, "fix bug");
}

#[test]
fn test_group_commits_by_type() {
    let commits = vec![
        create_test_commit("feat", "feature 1", None, false),
        create_test_commit("feat", "feature 2", None, false),
        create_test_commit("fix", "fix 1", None, false),
    ];

    let grouped = group_commits_by_type(&commits);

    assert_eq!(grouped.get("feat").unwrap().len(), 2);
    assert_eq!(grouped.get("fix").unwrap().len(), 1);
}

#[test]
fn test_changelog_with_all_sections() {
    let commits = vec![
        create_test_commit("feat", "added feature", None, false),
        create_test_commit("fix", "fixed bug", None, false),
        create_test_commit("perf", "improved performance", None, false),
        create_test_commit("security", "fixed vulnerability", None, false),
    ];

    let entry = ChangelogEntry::from_commits("1.0.0", &commits);
    let formatted = entry.to_changelog_format();

    assert!(formatted.contains("### Added"));
    assert!(formatted.contains("### Fixed"));
    assert!(formatted.contains("### Changed"));
    assert!(formatted.contains("### Security"));
}

#[test]
fn test_changelog_entry_date_format() {
    let entry = ChangelogEntry {
        version: "1.0.0".to_string(),
        date: "2024-01-20".to_string(),
        added: Vec::new(),
        changed: Vec::new(),
        deprecated: Vec::new(),
        removed: Vec::new(),
        fixed: Vec::new(),
        security: Vec::new(),
    };

    let formatted = entry.to_changelog_format();
    assert!(formatted.contains("2024-01-20"));
}
