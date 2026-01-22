use crate::commit::ConventionalCommit;
use chrono::Local;
use std::collections::HashMap;

/// Generates a changelog entry in Keep a Changelog format
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ChangelogEntry {
    pub version: String,
    pub date: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub deprecated: Vec<String>,
    pub removed: Vec<String>,
    pub fixed: Vec<String>,
    pub security: Vec<String>,
}

impl ChangelogEntry {
    /// Creates a new changelog entry from a version and commits
    #[allow(dead_code)]
    pub fn from_commits(version: &str, commits: &[ConventionalCommit]) -> Self {
        let mut entry = ChangelogEntry {
            version: version.to_string(),
            date: Local::now().format("%Y-%m-%d").to_string(),
            added: Vec::new(),
            changed: Vec::new(),
            deprecated: Vec::new(),
            removed: Vec::new(),
            fixed: Vec::new(),
            security: Vec::new(),
        };

        for commit in commits {
            let summary = format_commit_summary(commit);

            match commit.commit_type.as_str() {
                "feat" => {
                    if commit.breaking {
                        entry.removed.push(summary.clone());
                    }
                    entry.added.push(summary);
                }
                "fix" => entry.fixed.push(summary),
                "perf" => entry.changed.push(summary),
                "refactor" => entry.changed.push(summary),
                "docs" => entry.added.push(summary),
                "security" => entry.security.push(summary),
                _ => {}
            }
        }

        entry
    }

    /// Formats the entry as a Keep a Changelog section
    #[allow(dead_code)]
    pub fn to_changelog_format(&self) -> String {
        let mut result = format!("## [{}] - {}\n\n", self.version, self.date);

        if !self.added.is_empty() {
            result.push_str("### Added\n");
            for item in &self.added {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        if !self.changed.is_empty() {
            result.push_str("### Changed\n");
            for item in &self.changed {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        if !self.deprecated.is_empty() {
            result.push_str("### Deprecated\n");
            for item in &self.deprecated {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        if !self.removed.is_empty() {
            result.push_str("### Removed\n");
            for item in &self.removed {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        if !self.fixed.is_empty() {
            result.push_str("### Fixed\n");
            for item in &self.fixed {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        if !self.security.is_empty() {
            result.push_str("### Security\n");
            for item in &self.security {
                result.push_str(&format!("- {}\n", item));
            }
            result.push('\n');
        }

        result
    }
}

/// Generates a complete changelog from multiple entries
#[allow(dead_code)]
pub fn generate_changelog(entries: &[ChangelogEntry]) -> String {
    let mut changelog = String::from(
        "# Changelog\n\nAll notable changes to this project will be documented in this file.\n\n\
         The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),\n\
         and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).\n\n"
    );

    for entry in entries {
        changelog.push_str(&entry.to_changelog_format());
    }

    changelog
}

/// Updates an existing changelog with a new entry
#[allow(dead_code)]
pub fn update_changelog(existing: &str, new_entry: &ChangelogEntry) -> String {
    let new_section = new_entry.to_changelog_format();

    // Find the first version section (look for "## [")
    if let Some(pos) = existing.find("## [") {
        let (header, rest) = existing.split_at(pos);
        format!("{}{}\n{}", header, new_section, rest)
    } else {
        // No existing entries, append to header
        format!("{}\n{}", existing, new_section)
    }
}

fn format_commit_summary(commit: &ConventionalCommit) -> String {
    let scope = if let Some(scope) = &commit.scope {
        format!("**{}**: ", scope)
    } else {
        String::new()
    };

    let description = &commit.description;

    format!("{}{}", scope, description)
}

/// Groups commits by type
#[allow(dead_code)]
pub fn group_commits_by_type(
    commits: &[ConventionalCommit],
) -> HashMap<String, Vec<ConventionalCommit>> {
    let mut grouped = HashMap::new();

    for commit in commits {
        grouped
            .entry(commit.commit_type.clone())
            .or_insert_with(Vec::new)
            .push(commit.clone());
    }

    grouped
}
