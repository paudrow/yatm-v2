use crate::github_owner::validate_github_owner;
use crate::types::{validate_iso_date, Requirement};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RequirementsFile {
    /// The GitHub username or team (`org/team`, without a leading `@`) of the owner for
    /// every requirement in this file that doesn't set its own `owner`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_owner: Option<String>,
    pub requirements: Vec<Requirement>,
}

impl RequirementsFile {
    pub fn default() -> Self {
        RequirementsFile {
            default_owner: None,
            requirements: vec![Requirement::default()],
        }
    }

    /// Check that `default_owner` and each requirement's `owner` look like GitHub usernames
    /// or teams (`org/team`).
    pub fn validate_owners(&self) -> Result<()> {
        if let Some(default_owner) = &self.default_owner {
            validate_github_owner(default_owner).context("Invalid default_owner")?;
        }
        for requirement in &self.requirements {
            if let Some(owner) = &requirement.owner {
                validate_github_owner(owner).with_context(|| {
                    format!("Invalid owner for requirement '{}'", requirement.name)
                })?;
            }
        }
        Ok(())
    }

    /// Check that each requirement's `last_reviewed` date (when present) is a valid
    /// `YYYY-MM-DD` date.
    pub fn validate_last_reviewed(&self) -> Result<()> {
        for requirement in &self.requirements {
            if let Some(last_reviewed) = &requirement.last_reviewed {
                validate_iso_date(last_reviewed).with_context(|| {
                    format!(
                        "Invalid last_reviewed date for requirement '{}'",
                        requirement.name
                    )
                })?;
            }
        }
        Ok(())
    }

    /// Set the `owner` of every requirement that doesn't have one to `default_owner`.
    ///
    /// A requirement's own `owner` always takes precedence over the file's `default_owner`.
    pub fn apply_default_owner(&mut self) {
        let Some(default_owner) = &self.default_owner else {
            return;
        };
        for requirement in &mut self.requirements {
            if requirement.owner.is_none() {
                requirement.owner = Some(default_owner.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owners(file: &RequirementsFile) -> Vec<Option<&str>> {
        file.requirements
            .iter()
            .map(|r| r.owner.as_deref())
            .collect()
    }

    const FILE_WITH_OWNERS: &str = r#"
default_owner: file-owner
requirements:
- name: Inherits the default owner
  description: description
  steps: []
- name: Has its own owner
  owner: requirement-owner
  description: description
  steps: []
- name: Owned by a team
  owner: my-org/my-team
  description: description
  steps: []
"#;

    #[test]
    fn owners_are_optional() {
        let file: RequirementsFile = serde_yaml::from_str(
            "requirements:\n- name: name\n  description: description\n  steps: []\n",
        )
        .unwrap();
        assert_eq!(file.default_owner, None);
        assert_eq!(owners(&file), vec![None]);
        file.validate_owners().unwrap();

        let mut resolved = file.clone();
        resolved.apply_default_owner();
        assert_eq!(owners(&resolved), vec![None]);
    }

    #[test]
    fn requirement_owner_overrides_default_owner() {
        let mut file: RequirementsFile = serde_yaml::from_str(FILE_WITH_OWNERS).unwrap();
        assert_eq!(file.default_owner.as_deref(), Some("file-owner"));
        assert_eq!(
            owners(&file),
            vec![None, Some("requirement-owner"), Some("my-org/my-team")]
        );
        file.validate_owners().unwrap();

        file.apply_default_owner();
        assert_eq!(
            owners(&file),
            vec![
                Some("file-owner"),
                Some("requirement-owner"),
                Some("my-org/my-team"),
            ]
        );
    }

    #[test]
    fn team_can_be_default_owner() {
        let mut file: RequirementsFile =
            serde_yaml::from_str(&FILE_WITH_OWNERS.replace("file-owner", "my-org/default-team"))
                .unwrap();
        file.validate_owners().unwrap();
        file.apply_default_owner();
        assert_eq!(
            owners(&file),
            vec![
                Some("my-org/default-team"),
                Some("requirement-owner"),
                Some("my-org/my-team"),
            ]
        );
    }

    #[test]
    fn requirement_owner_without_default_owner() {
        let mut file: RequirementsFile =
            serde_yaml::from_str(&FILE_WITH_OWNERS.replace("default_owner: file-owner\n", ""))
                .unwrap();
        file.validate_owners().unwrap();
        file.apply_default_owner();
        assert_eq!(
            owners(&file),
            vec![None, Some("requirement-owner"), Some("my-org/my-team")]
        );
    }

    #[test]
    fn rejects_invalid_default_owner() {
        let file: RequirementsFile =
            serde_yaml::from_str(&FILE_WITH_OWNERS.replace("file-owner", "'@file-owner'")).unwrap();
        let err = format!("{:#}", file.validate_owners().unwrap_err());
        assert!(err.contains("Invalid default_owner"), "{}", err);
        assert!(err.contains("should not start with '@'"), "{}", err);
    }

    #[test]
    fn rejects_invalid_requirement_owner() {
        let file: RequirementsFile = serde_yaml::from_str(
            &FILE_WITH_OWNERS.replace("requirement-owner", "requirement.owner@example.com"),
        )
        .unwrap();
        let err = format!("{:#}", file.validate_owners().unwrap_err());
        assert!(
            err.contains("Invalid owner for requirement 'Has its own owner'"),
            "{}",
            err
        );

        let bad_team_file: RequirementsFile =
            serde_yaml::from_str(&FILE_WITH_OWNERS.replace("my-org/my-team", "my-org/")).unwrap();
        let err = format!("{:#}", bad_team_file.validate_owners().unwrap_err());
        assert!(
            err.contains("Invalid owner for requirement 'Owned by a team'"),
            "{}",
            err
        );
    }

    #[test]
    fn owners_must_be_strings() {
        assert!(serde_yaml::from_str::<RequirementsFile>(
            &FILE_WITH_OWNERS.replace("requirement-owner", "[a, b]")
        )
        .is_err());
        assert!(serde_yaml::from_str::<RequirementsFile>(
            &FILE_WITH_OWNERS.replace("file-owner", "{name: file-owner}")
        )
        .is_err());
    }

    #[test]
    fn unset_owners_are_not_serialized() {
        let yaml = serde_yaml::to_string(&RequirementsFile::default()).unwrap();
        assert!(!yaml.contains("owner"), "{}", yaml);
        assert!(!yaml.contains("last_reviewed"), "{}", yaml);
    }

    #[test]
    fn validates_last_reviewed_dates() {
        let file: RequirementsFile = serde_yaml::from_str(
            "requirements:\n- name: Reviewed\n  last_reviewed: 2026-11-12\n  description: d\n  steps: []\n- name: Unreviewed\n  description: d\n  steps: []\n",
        )
        .unwrap();
        assert_eq!(
            file.requirements[0].last_reviewed.as_deref(),
            Some("2026-11-12")
        );
        assert_eq!(file.requirements[1].last_reviewed, None);
        file.validate_last_reviewed().unwrap();

        let bad_file: RequirementsFile = serde_yaml::from_str(
            "requirements:\n- name: Bad Date\n  last_reviewed: 2026-02-30\n  description: d\n  steps: []\n",
        )
        .unwrap();
        let err = format!("{:#}", bad_file.validate_last_reviewed().unwrap_err());
        assert!(
            err.contains("Invalid last_reviewed date for requirement 'Bad Date'"),
            "{}",
            err
        );
    }

    #[test]
    fn owners_round_trip() {
        let file: RequirementsFile = serde_yaml::from_str(FILE_WITH_OWNERS).unwrap();
        let yaml = serde_yaml::to_string(&file).unwrap();
        let round_tripped: RequirementsFile = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(round_tripped.default_owner.as_deref(), Some("file-owner"));
        assert_eq!(
            owners(&round_tripped),
            vec![None, Some("requirement-owner"), Some("my-org/my-team")]
        );
    }
}
