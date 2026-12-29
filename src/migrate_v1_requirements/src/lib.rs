mod migrate_v1_to_v2;
mod requirements_file_v1;

use anyhow::Result;
use common::types::RequirementsFile;
use migrate_v1_to_v2::convert_requirements_file_v1_to_v2;

/// Parse a V1 YAML document and convert its requirements in memory.
pub fn migrate_v1_yaml(contents: &str) -> Result<RequirementsFile> {
    let v1 = serde_yaml::from_str(contents)?;
    convert_requirements_file_v1_to_v2(&v1)
}
