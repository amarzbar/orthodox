use regex::Regex;
use std::str::FromStr;

/// Represents a semantic version (major.minor.patch)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum VersionError {
    InvalidFormat,
    ParseError,
}

impl std::fmt::Display for VersionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionError::InvalidFormat => write!(f, "Invalid version format"),
            VersionError::ParseError => write!(f, "Failed to parse version"),
        }
    }
}

impl std::error::Error for VersionError {}

impl FromStr for Version {
    type Err = VersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re = Regex::new(r"^v?(\d+)\.(\d+)\.(\d+)$").map_err(|_| VersionError::InvalidFormat)?;

        let caps = re.captures(s).ok_or(VersionError::InvalidFormat)?;

        let major = caps
            .get(1)
            .ok_or(VersionError::ParseError)?
            .as_str()
            .parse::<u32>()
            .map_err(|_| VersionError::ParseError)?;

        let minor = caps
            .get(2)
            .ok_or(VersionError::ParseError)?
            .as_str()
            .parse::<u32>()
            .map_err(|_| VersionError::ParseError)?;

        let patch = caps
            .get(3)
            .ok_or(VersionError::ParseError)?
            .as_str()
            .parse::<u32>()
            .map_err(|_| VersionError::ParseError)?;

        Ok(Version {
            major,
            minor,
            patch,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Version {
    /// Creates a new version from components
    #[allow(dead_code)]
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// Bumps the major version (X.0.0)
    #[allow(dead_code)]
    pub fn bump_major(&self) -> Version {
        Version {
            major: self.major + 1,
            minor: 0,
            patch: 0,
        }
    }

    /// Bumps the minor version (x.X.0)
    #[allow(dead_code)]
    pub fn bump_minor(&self) -> Version {
        Version {
            major: self.major,
            minor: self.minor + 1,
            patch: 0,
        }
    }

    /// Bumps the patch version (x.x.X)
    #[allow(dead_code)]
    pub fn bump_patch(&self) -> Version {
        Version {
            major: self.major,
            minor: self.minor,
            patch: self.patch + 1,
        }
    }

    /// Parses version from a tag string (e.g., "v1.2.3" or "1.2.3")
    #[allow(dead_code)]
    pub fn from_tag(tag: &str) -> Result<Version, VersionError> {
        Version::from_str(tag)
    }

    /// Creates a tag string from version
    #[allow(dead_code)]
    pub fn to_tag(&self) -> String {
        format!("v{}", self)
    }
}

/// Represents version bump types
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum BumpType {
    Major,
    Minor,
    Patch,
    None,
}

impl BumpType {
    /// Applies the bump type to a version
    #[allow(dead_code)]
    pub fn apply(&self, version: &Version) -> Version {
        match self {
            BumpType::Major => version.bump_major(),
            BumpType::Minor => version.bump_minor(),
            BumpType::Patch => version.bump_patch(),
            BumpType::None => version.clone(),
        }
    }
}
