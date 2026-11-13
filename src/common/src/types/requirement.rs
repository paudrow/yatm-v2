use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct RequirementSource {
    pub repo: String,
    pub branch: String,
    pub filepath: String,
    pub line: Option<usize>,
    pub web_browsing_link: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Requirement {
    pub name: String,
    pub shortname: Option<String>,
    /// The GitHub username or team (`org/team`, without a leading `@`) responsible for
    /// triaging issues and pull requests related to this requirement and for periodically
    /// reviewing its content. When loading a requirements file, requirements without an
    /// owner inherit the file's `default_owner` (see [`crate::types::RequirementsFile`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The date (`YYYY-MM-DD`) when this requirement was last reviewed/audited.
    /// If omitted, the requirement is assumed not to have been audited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_reviewed: Option<String>,
    pub description: String,
    pub steps: Vec<Step>,
    pub labels: Option<Vec<String>>,
    pub links: Option<Vec<Link>>,
    #[serde(skip_deserializing)]
    pub source: Option<RequirementSource>,
}

impl Requirement {
    pub fn default() -> Self {
        Requirement {
            name: "name".to_string(),
            shortname: Some("shortname".to_string()),
            owner: None,
            last_reviewed: None,
            description: "description".to_string(),
            steps: vec![Step {
                name: Some("step name".to_string()),
                description: Some("step description".to_string()),
                action: vec![
                    Action::Describe("action".to_string()),
                    Action::StdIn(Terminal {
                        number: 1,
                        text: "echo 'hi'".to_string(),
                    }),
                    Action::Url(Link {
                        name: "Google".to_string(),
                        url: "www.google.com".to_string(),
                    }),
                    Action::Image("https://placekitten.com/200/300".to_string()),
                ],
                expect: vec![
                    Expect::Describe("expect".to_string()),
                    Expect::StdOut(Terminal {
                        number: 1,
                        text: "hi".to_string(),
                    }),
                    Expect::StdErr(Terminal {
                        number: 1,
                        text: "error".to_string(),
                    }),
                    Expect::Url(Link {
                        name: "Google".to_string(),
                        url: "www.google.com".to_string(),
                    }),
                    Expect::Image("https://placekitten.com/200/300".to_string()),
                ],
            }],
            labels: Some(vec!["label".to_string()]),
            links: Some(vec![Link {
                name: "Google".to_string(),
                url: "www.google.com".to_string(),
            }]),
            source: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Link {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Step {
    pub name: Option<String>,
    pub description: Option<String>,
    pub action: Vec<Action>,
    pub expect: Vec<Expect>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Action {
    StdIn(Terminal),
    Image(String),
    Describe(String),
    Url(Link),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Expect {
    StdOut(Terminal),
    StdErr(Terminal),
    Image(String),
    Describe(String),
    Url(Link),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Terminal {
    pub number: u8,
    pub text: String,
}

/// Check that `date` is a valid calendar date in `YYYY-MM-DD` (ISO 8601) format.
pub fn validate_iso_date(date: &str) -> Result<()> {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[0..4].iter().all(|b| b.is_ascii_digit())
        || !bytes[5..7].iter().all(|b| b.is_ascii_digit())
        || !bytes[8..10].iter().all(|b| b.is_ascii_digit())
    {
        bail!(
            "Date '{}' must be in YYYY-MM-DD format (e.g. '2026-11-12')",
            date
        );
    }
    let year: u32 = date[0..4].parse().unwrap();
    let month: u32 = date[5..7].parse().unwrap();
    let day: u32 = date[8..10].parse().unwrap();
    if !(1..=12).contains(&month) {
        bail!(
            "Date '{}' has an invalid month {:02}; month must be between 01 and 12",
            date,
            month
        );
    }
    let max_day = days_in_month(year, month);
    if !(1..=max_day).contains(&day) {
        bail!(
            "Date '{}' has an invalid day {:02} for {:04}-{:02} (must be between 01 and {:02})",
            date,
            day,
            year,
            month,
            max_day
        );
    }
    Ok(())
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_iso_dates() {
        for date in [
            "2026-11-12",
            "2024-02-29",
            "2000-02-29",
            "1999-01-01",
            "2026-12-31",
        ] {
            assert!(
                validate_iso_date(date).is_ok(),
                "expected '{}' to be valid",
                date
            );
        }
    }

    #[test]
    fn rejects_invalid_iso_dates() {
        for date in [
            "",
            "2026-1-12",
            "2026-11-2",
            "2026/11/12",
            "11-12-2026",
            "2026-00-10",
            "2026-13-10",
            "2026-11-00",
            "2026-11-31",
            "2026-02-29",
            "1900-02-29",
            "2026-11-12T00:00:00Z",
            "not-a-date",
        ] {
            assert!(
                validate_iso_date(date).is_err(),
                "expected '{}' to be invalid",
                date
            );
        }
    }
}
