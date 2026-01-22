use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a parsed conventional commit message
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConventionalCommit {
    pub commit_type: String,
    pub scope: Option<String>,
    pub description: String,
    pub body: Option<String>,
    pub breaking: bool,
    pub footer: HashMap<String, String>,
}

/// Errors that can occur during commit parsing
#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum CommitError {
    InvalidFormat,
    MissingType,
    MissingDescription,
}

impl std::fmt::Display for CommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommitError::InvalidFormat => write!(f, "Invalid commit format"),
            CommitError::MissingType => write!(f, "Missing commit type"),
            CommitError::MissingDescription => write!(f, "Missing commit description"),
        }
    }
}

impl std::error::Error for CommitError {}

/// Parses a conventional commit message
///
/// # Arguments
/// * `message` - The full commit message
///
/// # Returns
/// * `Result<ConventionalCommit, CommitError>` - Parsed commit or error
///
/// # Example
/// ```
/// use orthodox::commit::parse_commit;
/// let commit = parse_commit("feat(auth)!: add login functionality\n\nThis is a breaking change").unwrap();
/// assert_eq!(commit.commit_type, "feat");
/// assert_eq!(commit.scope, Some("auth".to_string()));
/// assert!(commit.breaking);
/// ```
pub fn parse_commit(message: &str) -> Result<ConventionalCommit, CommitError> {
    let lines: Vec<&str> = message.lines().collect();

    if lines.is_empty() {
        return Err(CommitError::InvalidFormat);
    }

    let header = lines[0];
    let (commit_type, scope, description, breaking_in_header) = parse_header(header)?;

    let body = if lines.len() > 2 {
        Some(lines[1..].join("\n"))
    } else if lines.len() > 1 {
        Some(lines[1].to_string())
    } else {
        None
    };

    let (breaking, footer) = parse_footer_and_breaking(&body, breaking_in_header);

    Ok(ConventionalCommit {
        commit_type,
        scope,
        description,
        body,
        breaking,
        footer,
    })
}

fn parse_header(header: &str) -> Result<(String, Option<String>, String, bool), CommitError> {
    let re = Regex::new(r"^([a-z]+)(?:\(([^)]+)\))?!?:\s+(.+)$").expect("Invalid regex pattern");

    let caps = re.captures(header).ok_or(CommitError::InvalidFormat)?;

    let commit_type = caps
        .get(1)
        .map(|m| m.as_str())
        .ok_or(CommitError::MissingType)?;
    let scope = caps.get(2).map(|m| m.as_str());
    let description = caps
        .get(3)
        .map(|m| m.as_str())
        .ok_or(CommitError::MissingDescription)?;

    let breaking = header.contains("!");

    Ok((
        commit_type.to_string(),
        scope.map(|s| s.to_string()),
        description.to_string(),
        breaking,
    ))
}

fn parse_footer_and_breaking(
    body: &Option<String>,
    breaking_in_header: bool,
) -> (bool, HashMap<String, String>) {
    let mut footer = HashMap::new();
    let mut breaking = breaking_in_header;

    if let Some(body_content) = body {
        let lines: Vec<&str> = body_content.lines().collect();

        // Look for footer section (starts after blank line)
        let mut in_footer = false;
        for line in lines.iter().rev() {
            if line.is_empty() {
                in_footer = true;
                continue;
            }

            if in_footer && line.contains(':') {
                let parts: Vec<&str> = line.splitn(2, ':').collect();
                if parts.len() == 2 {
                    let key = parts[0].trim();
                    let value = parts[1].trim();

                    if key == "BREAKING CHANGE" || key == "BREAKING-CHANGE" {
                        breaking = true;
                    }

                    footer.insert(key.to_string(), value.to_string());
                }
            }
        }
    }

    (breaking, footer)
}

/// Validates if a commit type is one of the standard conventional commit types
#[allow(dead_code)]
pub fn is_valid_type(commit_type: &str) -> bool {
    matches!(
        commit_type,
        "feat" | "fix" | "docs" | "style" | "refactor" | "perf" | "test" | "chore" | "ci"
    )
}

/// Determines version bump based on commit types
#[allow(dead_code)]
pub fn determine_version_bump(commits: &[ConventionalCommit]) -> VersionBump {
    let mut has_breaking = false;
    let mut has_feature = false;
    let mut has_fix = false;

    for commit in commits {
        if commit.breaking {
            has_breaking = true;
        }

        match commit.commit_type.as_str() {
            "feat" => has_feature = true,
            "fix" => has_fix = true,
            _ => {}
        }
    }

    if has_breaking {
        VersionBump::Major
    } else if has_feature {
        VersionBump::Minor
    } else if has_fix {
        VersionBump::Patch
    } else {
        VersionBump::None
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
#[allow(dead_code)]
pub enum VersionBump {
    Major,
    Minor,
    Patch,
    None,
}
