use orthodox::changelog::ChangelogEntry;
use orthodox::commit::ConventionalCommit;
use std::collections::HashMap;

#[test]
fn test_changelog_generation_workflow() {
    let commits = vec![
        ConventionalCommit {
            commit_type: "feat".to_string(),
            scope: Some("auth".to_string()),
            description: "add two-factor authentication".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
        ConventionalCommit {
            commit_type: "fix".to_string(),
            scope: Some("api".to_string()),
            description: "fix rate limiting".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
    ];

    let entry = ChangelogEntry::from_commits("1.1.0", &commits);
    let formatted = entry.to_changelog_format();

    assert!(formatted.contains("## [1.1.0]"));
    assert!(formatted.contains("### Added"));
    assert!(formatted.contains("### Fixed"));
    assert!(formatted.contains("two-factor authentication"));
    assert!(formatted.contains("rate limiting"));
}

#[test]
fn test_changelog_entry_with_all_categories() {
    let commits = vec![
        ConventionalCommit {
            commit_type: "feat".to_string(),
            scope: None,
            description: "new feature".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
        ConventionalCommit {
            commit_type: "fix".to_string(),
            scope: None,
            description: "bug fix".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
        ConventionalCommit {
            commit_type: "perf".to_string(),
            scope: None,
            description: "performance improvement".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
        ConventionalCommit {
            commit_type: "security".to_string(),
            scope: None,
            description: "fixed vulnerability".to_string(),
            body: None,
            breaking: false,
            footer: HashMap::new(),
        },
    ];

    let entry = ChangelogEntry::from_commits("2.0.0", &commits);
    let formatted = entry.to_changelog_format();

    assert!(formatted.contains("### Added"));
    assert!(formatted.contains("### Fixed"));
    assert!(formatted.contains("### Changed"));
    assert!(formatted.contains("### Security"));
}
