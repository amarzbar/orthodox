use orthodox::cli::{parse_commit_args, CommitMessage, CommitWizardConfig};

#[test]
fn test_commit_message_format_simple() {
    let msg = CommitMessage {
        commit_type: "feat".to_string(),
        scope: None,
        description: "add new feature".to_string(),
        body: None,
        breaking: false,
    };

    assert_eq!(msg.format(), "feat: add new feature");
}

#[test]
fn test_commit_message_format_with_scope() {
    let msg = CommitMessage {
        commit_type: "fix".to_string(),
        scope: Some("auth".to_string()),
        description: "resolve login bug".to_string(),
        body: None,
        breaking: false,
    };

    assert_eq!(msg.format(), "fix(auth): resolve login bug");
}

#[test]
fn test_commit_message_format_breaking() {
    let msg = CommitMessage {
        commit_type: "feat".to_string(),
        scope: None,
        description: "new API".to_string(),
        body: None,
        breaking: true,
    };

    assert_eq!(msg.format(), "feat!: new API");
}

#[test]
fn test_commit_message_format_with_scope_and_breaking() {
    let msg = CommitMessage {
        commit_type: "refactor".to_string(),
        scope: Some("core".to_string()),
        description: "restructure modules".to_string(),
        body: None,
        breaking: true,
    };

    assert!(msg.format().contains("refactor(core!)"));
}

#[test]
fn test_commit_message_format_with_body() {
    let msg = CommitMessage {
        commit_type: "feat".to_string(),
        scope: Some("api".to_string()),
        description: "add authentication".to_string(),
        body: Some("Implements OAuth2 authentication".to_string()),
        breaking: false,
    };

    let formatted = msg.format();
    assert!(formatted.contains("feat(api): add authentication"));
    assert!(formatted.contains("Implements OAuth2 authentication"));
}

#[test]
fn test_parse_commit_args_simple() {
    let args = vec![
        "ortho".to_string(),
        "feat".to_string(),
        "add feature".to_string(),
    ];

    let msg = parse_commit_args(&args).unwrap();
    assert_eq!(msg.commit_type, "feat");
    assert_eq!(msg.description, "add feature");
    assert_eq!(msg.scope, None);
    assert!(!msg.breaking);
}

#[test]
fn test_parse_commit_args_with_scope() {
    let args = vec![
        "ortho".to_string(),
        "fix".to_string(),
        "resolve bug".to_string(),
        "auth".to_string(),
    ];

    let msg = parse_commit_args(&args).unwrap();
    assert_eq!(msg.commit_type, "fix");
    assert_eq!(msg.description, "resolve bug");
    assert_eq!(msg.scope, Some("auth".to_string()));
}

#[test]
fn test_parse_commit_args_with_breaking() {
    let args = vec![
        "ortho".to_string(),
        "feat".to_string(),
        "new API".to_string(),
        "--breaking".to_string(),
    ];

    let msg = parse_commit_args(&args).unwrap();
    assert!(msg.breaking);
}

#[test]
fn test_parse_commit_args_insufficient() {
    let args = vec!["ortho".to_string()];
    assert!(parse_commit_args(&args).is_err());
}

#[test]
fn test_commit_wizard_config_default() {
    let config = CommitWizardConfig::default();
    assert_eq!(config.types.len(), 9);
    assert!(config.types.contains(&"feat".to_string()));
}

#[test]
fn test_commit_message_equality() {
    let msg1 = CommitMessage {
        commit_type: "feat".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: false,
    };

    let msg2 = CommitMessage {
        commit_type: "feat".to_string(),
        scope: None,
        description: "test".to_string(),
        body: None,
        breaking: false,
    };

    assert_eq!(msg1, msg2);
}
