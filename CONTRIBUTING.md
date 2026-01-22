# Contributing to Orthodox

Thank you for your interest in contributing to Orthodox! This document provides guidelines and instructions for contributing to the project.

## Code of Conduct

Please be respectful and inclusive in all interactions. We welcome contributors of all backgrounds and experience levels.

## Getting Started

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Git 2.0+

### Setup Development Environment

1. **Fork and Clone**
   ```bash
   git clone https://github.com/yourusername/orthodox.git
   cd orthodox
   ```

2. **Install Rust Tools**
   ```bash
   rustup update
   cargo install cargo-tarpaulin  # for coverage
   ```

3. **Verify Setup**
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

4. **Verify Git Hooks**
   ```bash
   # Git hooks are automatically in .git/hooks/
   ls -la .git/hooks/pre-commit .git/hooks/commit-msg
   
   # Make sure they're executable
   chmod +x .git/hooks/pre-commit .git/hooks/commit-msg
   ```

## Development Workflow

### Creating a Feature Branch

```bash
git checkout -b feature/your-feature-name
```

Use the conventional commit format for branch names:
- `feature/` for new features
- `fix/` for bug fixes
- `docs/` for documentation
- `refactor/` for code restructuring

### Writing Code

#### Conventions

1. **Module Structure**: Keep modules under 700 lines
2. **Naming**: Follow Rust naming conventions (snake_case for functions/variables, PascalCase for types)
3. **Documentation**: Add doc comments to public items:
   ```rust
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
   /// let commit = parse_commit("feat: add feature").unwrap();
   /// ```
   pub fn parse_commit(message: &str) -> Result<ConventionalCommit, CommitError> {
       // ...
   }
   ```

4. **Error Handling**: Create typed errors for each module:
   ```rust
   #[derive(Debug, PartialEq)]
   pub enum MyError {
       InvalidInput,
       ProcessingFailed,
   }
   ```

#### Testing Requirements

- **Unit Tests**: Add tests in the same file as the code
- **Integration Tests**: Add in `tests/` directory
- **Coverage**: Maintain 100% test coverage
- **Test Organization**:
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn test_happy_path() {
           // Arrange
           let input = "test data";
           
           // Act
           let result = function_under_test(input);
           
           // Assert
           assert_eq!(result, expected_value);
       }

       #[test]
       fn test_error_case() {
           let result = function_under_test(invalid_input);
           assert!(result.is_err());
       }
   }
   ```

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run only lib tests
cargo test --lib

# Run only integration tests
cargo test --test '*'
```

### Code Quality Checks

```bash
# Format code
cargo fmt

# Check formatting without changing
cargo fmt --check

# Run clippy linter
cargo clippy -- -D warnings

# Check documentation
cargo doc --no-deps --open

# Generate test coverage
cargo tarpaulin --out Html
```

### Commit Guidelines

Use conventional commits for all commits:

```bash
# Orthodox will guide you
ortho commit

# Or manually format your commit:
git commit -m "feat(module): add new functionality"
```

**Format**: `<type>[optional scope]: <description>`

**Types**:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `style`: Code style
- `refactor`: Code refactoring
- `perf`: Performance improvement
- `test`: Test addition/modification
- `chore`: Maintenance tasks
- `ci`: CI/CD changes

**Examples**:
```
feat(commit): add support for custom scopes
fix(version): resolve off-by-one error in bump
docs: update installation instructions
refactor(git): simplify tag retrieval logic
perf(parser): optimize regex compilation
test(changelog): add edge case tests
```

## Before Submitting a Pull Request

1. **Run Full Test Suite**
   ```bash
   cargo test --all
   cargo clippy -- -D warnings
   cargo fmt --check
   ```

2. **Check Coverage**
   ```bash
   cargo tarpaulin --out Html
   # Ensure all new code has tests
   ```

3. **Update Documentation**
   - Update README.md if adding features
   - Add doc comments to public APIs
   - Update CHANGELOG.md (we'll do this in releases)

4. **Verify Git Hooks**
   ```bash
   # Commit should trigger pre-commit checks
   git add .
   git commit -m "feat: your feature"
   # Should run tests automatically
   ```

## Pull Request Process

1. **Create Pull Request**
   - Base branch: `main`
   - Title format: Follow conventional commits
   - Description: Explain what and why

2. **PR Template**
   ```markdown
   ## Description
   Brief description of changes

   ## Type of Change
   - [ ] New feature
   - [ ] Bug fix
   - [ ] Documentation
   - [ ] Code refactoring

   ## Testing
   - [ ] Unit tests added/updated
   - [ ] Integration tests added/updated
   - [ ] All tests passing

   ## Checklist
   - [ ] Code follows style guidelines
   - [ ] Self-reviewed code
   - [ ] Comments added for complex logic
   - [ ] Documentation updated
   - [ ] No new warnings generated
   - [ ] 100% test coverage maintained
   ```

3. **Review Process**
   - At least one approval required
   - All CI checks must pass
   - No merge conflicts

4. **Merging**
   - Maintainer will merge with "Squash and merge" for clean history
   - Merged branch will be automatically deleted

## Project Structure Understanding

```
orthodox/
├── src/
│   ├── lib.rs               # Library exports
│   ├── main.rs              # CLI entry (50 lines)
│   ├── commit.rs            # Commit parsing (~300 lines)
│   ├── version.rs           # Version management (~200 lines)
│   ├── changelog.rs         # Changelog generation (~300 lines)
│   ├── git.rs              # Git operations (~250 lines)
│   └── cli.rs              # CLI prompts (~280 lines)
├── tests/
│   └── integration_tests.rs  # Integration tests
```

### Adding New Features

1. **Feature in New File**: Create `src/feature_name.rs`
2. **Module Size**: Keep under 700 lines
3. **Export**: Add to `src/lib.rs`
4. **Tests**: 100% coverage in same file
5. **Integration**: Add integration tests

## Common Tasks

### Adding a New Commit Type

Edit `src/cli.rs`:
```rust
impl Default for CommitWizardConfig {
    fn default() -> Self {
        CommitWizardConfig {
            types: vec![
                // ... existing types ...
                "newtype".to_string(),  // Add here
            ],
            scopes: Vec::new(),
        }
    }
}
```

Also update:
- `src/commit.rs`: `is_valid_type()` function
- Tests in both files

### Adding Version Bump Logic

Edit `src/commit.rs`:
```rust
pub fn determine_version_bump(commits: &[ConventionalCommit]) -> VersionBump {
    // Add logic here
}
```

### Adding Changelog Section

Edit `src/changelog.rs`:
```rust
pub struct ChangelogEntry {
    // ... existing fields ...
    pub custom_section: Vec<String>,  // Add here
}
```

## Documentation

### API Documentation

```bash
# Generate and open docs
cargo doc --no-deps --open

# Add doc comments to public items
/// Brief description
///
/// # Arguments
/// * `arg1` - Description
///
/// # Returns
/// Description
///
/// # Errors
/// Description
///
/// # Example
/// ```
/// use orthodox::module::function;
/// assert_eq!(function(1), 2);
/// ```
pub fn my_function(arg1: i32) -> Result<i32, MyError> {
    // ...
}
```

### README Updates

Update README.md if:
- Adding new commands
- Changing behavior
- Adding features
- Updating dependencies

## Performance Considerations

- Keep commit parsing under 1ms per commit
- Changelog generation under 10ms for 1000 commits
- Maintain small binary size (<20MB release)
- Minimize dependencies

## Common Issues

### `cargo test` fails

```bash
# Update dependencies
cargo update

# Clean build
cargo clean
cargo test
```

### Git2 compilation errors

```bash
# macOS: install OpenSSL
brew install openssl
export OPENSSL_DIR=$(brew --prefix openssl)
cargo build

# Linux: install development headers
sudo apt-get install libgit2-dev libssl-dev
```

### Clippy warnings

```bash
# Fix automatically
cargo clippy --fix

# Or manually review and fix
cargo clippy
```

## Release Process

(Maintainers only)

1. Update version in `Cargo.toml`
2. Run `cargo test --all`
3. Create git tag: `git tag vX.Y.Z`
4. Push tag: `git push origin vX.Y.Z`
5. GitHub Actions will build and release

## Questions?

- Check existing [GitHub Issues](https://github.com/yourusername/orthodox/issues)
- Review [README.md](README.md)
- Start a [Discussion](https://github.com/yourusername/orthodox/discussions)

## Recognition

Contributors will be recognized in:
- Release notes
- GitHub contributors page
- README contributors section

Thank you for contributing to Orthodox! 🦀
