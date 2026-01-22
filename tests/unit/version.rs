use orthodox::version::{BumpType, Version, VersionError};
use std::str::FromStr;

#[test]
fn test_version_from_str() {
    let version = Version::from_str("1.2.3").unwrap();
    assert_eq!(version.major, 1);
    assert_eq!(version.minor, 2);
    assert_eq!(version.patch, 3);
}

#[test]
fn test_version_from_str_with_v_prefix() {
    let version = Version::from_str("v1.2.3").unwrap();
    assert_eq!(version.major, 1);
    assert_eq!(version.minor, 2);
    assert_eq!(version.patch, 3);
}

#[test]
fn test_version_to_string() {
    let version = Version::new(1, 2, 3);
    assert_eq!(version.to_string(), "1.2.3");
}

#[test]
fn test_version_to_tag() {
    let version = Version::new(1, 2, 3);
    assert_eq!(version.to_tag(), "v1.2.3");
}

#[test]
fn test_version_bump_major() {
    let version = Version::new(1, 2, 3);
    let bumped = version.bump_major();
    assert_eq!(bumped, Version::new(2, 0, 0));
}

#[test]
fn test_version_bump_minor() {
    let version = Version::new(1, 2, 3);
    let bumped = version.bump_minor();
    assert_eq!(bumped, Version::new(1, 3, 0));
}

#[test]
fn test_version_bump_patch() {
    let version = Version::new(1, 2, 3);
    let bumped = version.bump_patch();
    assert_eq!(bumped, Version::new(1, 2, 4));
}

#[test]
fn test_version_from_tag() {
    let version = Version::from_tag("v2.1.5").unwrap();
    assert_eq!(version, Version::new(2, 1, 5));
}

#[test]
fn test_invalid_version_format() {
    assert_eq!(Version::from_str("1.2"), Err(VersionError::InvalidFormat));
}

#[test]
fn test_version_comparison() {
    let v1 = Version::new(1, 0, 0);
    let v2 = Version::new(1, 1, 0);
    let v3 = Version::new(1, 0, 1);

    assert!(v1 < v2);
    assert!(v2 > v1);
    assert!(v1 < v3);
    assert!(v3 < v2);
}

#[test]
fn test_bump_type_apply_major() {
    let version = Version::new(1, 2, 3);
    let bumped = BumpType::Major.apply(&version);
    assert_eq!(bumped, Version::new(2, 0, 0));
}

#[test]
fn test_bump_type_apply_minor() {
    let version = Version::new(1, 2, 3);
    let bumped = BumpType::Minor.apply(&version);
    assert_eq!(bumped, Version::new(1, 3, 0));
}

#[test]
fn test_bump_type_apply_patch() {
    let version = Version::new(1, 2, 3);
    let bumped = BumpType::Patch.apply(&version);
    assert_eq!(bumped, Version::new(1, 2, 4));
}

#[test]
fn test_bump_type_apply_none() {
    let version = Version::new(1, 2, 3);
    let bumped = BumpType::None.apply(&version);
    assert_eq!(bumped, version);
}

#[test]
fn test_version_equality() {
    let v1 = Version::new(1, 2, 3);
    let v2 = Version::new(1, 2, 3);
    assert_eq!(v1, v2);
}

#[test]
fn test_version_clone() {
    let v1 = Version::new(1, 2, 3);
    let v2 = v1.clone();
    assert_eq!(v1, v2);
}
