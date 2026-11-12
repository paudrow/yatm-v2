use anyhow::{bail, Result};

/// The maximum length of a GitHub username or organization login.
pub const MAX_GITHUB_USERNAME_LENGTH: usize = 39;

/// The maximum length of a GitHub team slug.
pub const MAX_GITHUB_TEAM_SLUG_LENGTH: usize = 255;

/// Check that `owner` looks like a GitHub username (e.g. `octocat`) or a GitHub team
/// in `org/team` format (e.g. `my-org/my-team`), without a leading `@`.
pub fn validate_github_owner(owner: &str) -> Result<()> {
    if owner.is_empty() {
        bail!("GitHub owner cannot be empty");
    }
    if let Some(without_at) = owner.strip_prefix('@') {
        bail!(
            "GitHub owner '{}' should not start with '@' (use '{}')",
            owner,
            without_at
        );
    }
    if let Some(invalid) = owner
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '/'))
    {
        bail!(
            "GitHub owner '{}' contains the invalid character {:?}; only letters, numbers, '-', '_' and '/' (for 'org/team') are allowed",
            owner,
            invalid
        );
    }
    if owner.contains('/') {
        validate_github_team(owner)
    } else {
        validate_github_username(owner)
    }
}

/// Check that `username` looks like a GitHub username or organization name, e.g. `octocat`.
///
/// This is intentionally a little more permissive than GitHub's rules for new accounts
/// (alphanumerics and single hyphens, not starting or ending with a hyphen) so that legacy
/// accounts and Enterprise Managed User accounts (which end in `_<shortcode>`) are accepted.
pub fn validate_github_username(username: &str) -> Result<()> {
    if username.is_empty() {
        bail!("GitHub username cannot be empty");
    }
    if let Some(without_at) = username.strip_prefix('@') {
        bail!(
            "GitHub username '{}' should not start with '@' (use '{}')",
            username,
            without_at
        );
    }
    if let Some(invalid) = username
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '_'))
    {
        bail!(
            "GitHub username '{}' contains the invalid character {:?}; only letters, numbers, '-' and '_' are allowed",
            username,
            invalid
        );
    }
    if !username.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        bail!(
            "GitHub username '{}' must start with a letter or a number",
            username
        );
    }
    if username.len() > MAX_GITHUB_USERNAME_LENGTH {
        bail!(
            "GitHub username '{}' is longer than {} characters",
            username,
            MAX_GITHUB_USERNAME_LENGTH
        );
    }
    Ok(())
}

/// Check that `team` looks like a GitHub team reference in `org/team` format,
/// e.g. `my-org/my-team`.
pub fn validate_github_team(team: &str) -> Result<()> {
    if let Some(without_at) = team.strip_prefix('@') {
        bail!(
            "GitHub team '{}' should not start with '@' (use '{}')",
            team,
            without_at
        );
    }
    let Some((org, slug)) = team.split_once('/') else {
        bail!("GitHub team '{}' must be in 'org/team' format", team);
    };
    if slug.contains('/') {
        bail!(
            "GitHub team '{}' must contain only a single '/' in 'org/team' format",
            team
        );
    }
    if org.is_empty() || slug.is_empty() {
        bail!(
            "GitHub team '{}' must be in 'org/team' format with a non-empty organization and team slug",
            team
        );
    }
    validate_github_username(org)?;
    if let Some(invalid) = slug
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '_'))
    {
        bail!(
            "GitHub team slug '{}' in '{}' contains the invalid character {:?}; only letters, numbers, '-' and '_' are allowed",
            slug,
            team,
            invalid
        );
    }
    if !slug.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        bail!(
            "GitHub team slug '{}' in '{}' must start with a letter or a number",
            slug,
            team
        );
    }
    if slug.len() > MAX_GITHUB_TEAM_SLUG_LENGTH {
        bail!(
            "GitHub team slug '{}' in '{}' is longer than {} characters",
            slug,
            team,
            MAX_GITHUB_TEAM_SLUG_LENGTH
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_usernames_and_teams() {
        let max_user = "a".repeat(MAX_GITHUB_USERNAME_LENGTH);
        let max_team = format!(
            "{}/{}",
            "o".repeat(MAX_GITHUB_USERNAME_LENGTH),
            "t".repeat(MAX_GITHUB_TEAM_SLUG_LENGTH)
        );
        for owner in [
            "a",
            "octocat",
            "Mgr-User",
            "user123",
            "123user",
            "mona-cat_octo",
            "my-org/my-team",
            "intrinsic-ai/sdk_squad",
            "Org1/Team_2",
            &max_user,
            &max_team,
        ] {
            assert!(
                validate_github_owner(owner).is_ok(),
                "expected '{}' to be valid",
                owner
            );
        }
    }

    #[test]
    fn rejects_invalid_owners() {
        let too_long_user = "a".repeat(MAX_GITHUB_USERNAME_LENGTH + 1);
        let too_long_org = format!("{}/team", "o".repeat(MAX_GITHUB_USERNAME_LENGTH + 1));
        let too_long_team = format!("org/{}", "t".repeat(MAX_GITHUB_TEAM_SLUG_LENGTH + 1));
        for owner in [
            "",
            "@octocat",
            "@my-org/my-team",
            "my-org/@my-team",
            "-octocat",
            "_octocat",
            "-my-org/my-team",
            "my-org/-my-team",
            "my-org/_my-team",
            "my-org/",
            "/my-team",
            "/",
            "my-org/my-team/sub",
            "octo cat",
            "my-org/my team",
            " octocat",
            "octocat ",
            "octocat@example.com",
            "https://github.com/octocat",
            "octocät",
            &too_long_user,
            &too_long_org,
            &too_long_team,
        ] {
            assert!(
                validate_github_owner(owner).is_err(),
                "expected '{}' to be invalid",
                owner
            );
        }
    }

    #[test]
    fn leading_at_error_suggests_the_fix() {
        for (input, expected_fix) in [
            ("@octocat", "use 'octocat'"),
            ("@my-org/my-team", "use 'my-org/my-team'"),
        ] {
            let err = validate_github_owner(input).unwrap_err().to_string();
            assert!(err.contains("should not start with '@'"), "{}", err);
            assert!(err.contains(expected_fix), "{}", err);
        }
    }
}
