use inquire::{Confirm, Select, Text};

/// Represents the interactive commit wizard configuration
#[derive(Debug, Clone)]
pub struct CommitWizardConfig {
    pub types: Vec<String>,
    pub scopes: Vec<String>,
}

impl Default for CommitWizardConfig {
    fn default() -> Self {
        CommitWizardConfig {
            types: vec![
                "feat".to_string(),
                "fix".to_string(),
                "docs".to_string(),
                "style".to_string(),
                "refactor".to_string(),
                "perf".to_string(),
                "test".to_string(),
                "chore".to_string(),
                "ci".to_string(),
            ],
            scopes: Vec::new(),
        }
    }
}

/// Result from the interactive commit wizard
#[derive(Debug, Clone, PartialEq)]
pub struct CommitMessage {
    pub commit_type: String,
    pub scope: Option<String>,
    pub description: String,
    pub body: Option<String>,
    pub breaking: bool,
}

impl CommitMessage {
    /// Formats the commit message in conventional commits format
    pub fn format(&self) -> String {
        let header = if let Some(scope) = &self.scope {
            if self.breaking {
                format!("{}({}!):{}", self.commit_type, scope, self.description)
            } else {
                format!("{}({}): {}", self.commit_type, scope, self.description)
            }
        } else if self.breaking {
            format!("{}!: {}", self.commit_type, self.description)
        } else {
            format!("{}: {}", self.commit_type, self.description)
        };

        if let Some(body) = &self.body {
            format!("{}\n\n{}", header, body)
        } else {
            header
        }
    }
}

/// Interactive CLI wizard for creating conventional commits
pub fn commit_wizard(
    config: Option<CommitWizardConfig>,
) -> Result<CommitMessage, Box<dyn std::error::Error>> {
    let config = config.unwrap_or_default();

    // Select commit type
    let commit_type = Select::new("Select commit type:", config.types.clone()).prompt()?;

    // Select scope (optional)
    let scope = if !config.scopes.is_empty() {
        let mut scope_options = config.scopes.clone();
        scope_options.insert(0, "(skip)".to_string());
        let scope_choice = Select::new("Select scope (optional):", scope_options).prompt()?;

        if scope_choice != "(skip)" {
            Some(scope_choice)
        } else {
            None
        }
    } else {
        let scope_input = Text::new("Enter scope (leave empty to skip):").prompt()?;
        if scope_input.is_empty() {
            None
        } else {
            Some(scope_input)
        }
    };

    // Enter description
    let description = Text::new("Enter commit description:").prompt()?;

    // Ask for breaking change
    let breaking = Confirm::new("Is this a breaking change?")
        .with_default(false)
        .prompt()?;

    // Ask for body (optional)
    let add_body = Confirm::new("Add a body message?")
        .with_default(false)
        .prompt()?;

    let body = if add_body {
        let body_text = Text::new("Enter body (multi-line support):").prompt()?;
        if body_text.is_empty() {
            None
        } else {
            Some(body_text)
        }
    } else {
        None
    };

    Ok(CommitMessage {
        commit_type,
        scope,
        description,
        body,
        breaking,
    })
}

/// Parses command-line arguments for commit creation
#[allow(dead_code)]
pub fn parse_commit_args(args: &[String]) -> Result<CommitMessage, String> {
    if args.len() < 3 {
        return Err("Insufficient arguments for commit creation".to_string());
    }

    let commit_type = args.get(1).ok_or("Missing commit type")?.clone();
    let description = args.get(2).ok_or("Missing description")?.clone();

    let scope = args.get(3).cloned();
    let breaking = args.contains(&"--breaking".to_string());
    let body = args.get(4).cloned();

    Ok(CommitMessage {
        commit_type,
        scope,
        description,
        body,
        breaking,
    })
}
