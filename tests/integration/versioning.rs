use orthodox::commit::{determine_version_bump, ConventionalCommit};
use orthodox::version::Version;
use std::collections::HashMap;
use std::str::FromStr;

#[test]
fn test_version_bumping_workflow() {
    let _current = Version::from_str("1.5.2").unwrap();

    let commits_minor = vec![ConventionalCommit {
        commit_type: "feat".to_string(),
        scope: None,
        description: "new feature".to_string(),
        body: None,
        breaking: false,
        footer: HashMap::new(),
    }];

    let bump = determine_version_bump(&commits_minor);
    // Verify that a feat commit returns Minor bump
    assert_eq!(bump, orthodox::commit::VersionBump::Minor);
}

#[test]
fn test_version_comparison_and_ordering() {
    let v1 = Version::new(1, 0, 0);
    let v2 = Version::new(1, 1, 0);
    let v3 = Version::new(2, 0, 0);

    assert!(v1 < v2);
    assert!(v2 < v3);
    assert!(v3 > v1);
}
