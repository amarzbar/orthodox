mod changelog;
mod cli;
mod commit;
mod git;
mod version;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "ortho")]
#[command(about = "A CLI tool for conventional commits and semantic versioning")]
#[command(version = "0.1.0")]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to the git repository
    #[arg(short, long, default_value = ".")]
    repo: PathBuf,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new conventional commit interactively
    Commit,

    /// Bump version based on commit history
    Bump {
        /// Show what would be bumped without making changes
        #[arg(long)]
        dry_run: bool,
    },

    /// Generate or update changelog
    Changelog {
        /// Output file path
        #[arg(short, long, default_value = "CHANGELOG.md")]
        output: PathBuf,
    },

    /// Validate commit message format
    Validate {
        /// Commit message to validate
        message: String,
    },

    /// Show current version
    Version,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        Some(Commands::Commit) => handle_commit()?,
        Some(Commands::Bump { dry_run }) => handle_bump(dry_run)?,
        Some(Commands::Changelog { output }) => handle_changelog(&output)?,
        Some(Commands::Validate { message }) => handle_validate(&message)?,
        Some(Commands::Version) => handle_version()?,
        None => {
            println!("Use 'ortho --help' for usage information");
        }
    }

    Ok(())
}

fn handle_commit() -> Result<(), Box<dyn std::error::Error>> {
    let config = cli::CommitWizardConfig::default();
    let commit_msg = cli::commit_wizard(Some(config))?;
    let formatted = commit_msg.format();

    println!("\n{}", formatted);
    
    // Create the actual git commit
    git::create_commit(std::path::Path::new("."), &formatted)?;
    
    println!("\n✅ Commit created successfully!");

    Ok(())
}

fn handle_bump(dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
    println!("Bumping version...");
    if dry_run {
        println!("(dry run - no changes will be made)");
    }

    Ok(())
}

fn handle_changelog(output_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("Generating changelog to: {}", output_path.display());

    Ok(())
}

fn handle_validate(message: &str) -> Result<(), Box<dyn std::error::Error>> {
    match commit::parse_commit(message) {
        Ok(parsed) => {
            println!("✓ Valid conventional commit!");
            println!("  Type: {}", parsed.commit_type);
            if let Some(scope) = parsed.scope {
                println!("  Scope: {}", scope);
            }
            println!("  Description: {}", parsed.description);
            if parsed.breaking {
                println!("  Breaking: Yes");
            }
        }
        Err(e) => {
            eprintln!("✗ Invalid commit message: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}

fn handle_version() -> Result<(), Box<dyn std::error::Error>> {
    println!("ortho version 0.1.0");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args_parsing() {
        let args = Args {
            command: Some(Commands::Version),
            repo: PathBuf::from("."),
        };

        assert_eq!(args.repo, PathBuf::from("."));
    }
}
