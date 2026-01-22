use orthodox::commit::parse_commit;

#[test]
fn test_commit_parsing_integration() {
    let messages = vec![
        ("feat: add login page", "feat", None, false),
        (
            "fix(auth): resolve token expiry",
            "fix",
            Some("auth"),
            false,
        ),
        ("docs: update readme", "docs", None, false),
        ("refactor!: restructure api", "refactor", None, true),
    ];

    for (msg, expected_type, expected_scope, expected_breaking) in messages {
        let commit = parse_commit(msg).expect("Failed to parse");
        assert_eq!(commit.commit_type, expected_type);
        assert_eq!(commit.scope, expected_scope.map(|s| s.to_string()));
        assert_eq!(commit.breaking, expected_breaking);
    }
}

#[test]
fn test_breaking_change_detection() {
    // Test breaking change with ! in header
    let msg1 = "feat!: new major feature";
    let commit1 = parse_commit(msg1).expect("Failed to parse");
    assert!(commit1.breaking);

    let msg2 = "feat(api)!: restructure endpoints";
    let commit2 = parse_commit(msg2).expect("Failed to parse");
    assert!(commit2.breaking);
}
