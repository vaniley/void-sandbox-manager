use serde::{Deserialize, Serialize};
use thiserror::Error;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{dispatch, run_worker};

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("Profile does not exist")]
    Missing,
    #[error("The profile is in use. Stop it before making this change")]
    Busy,
    #[error("{0} is unavailable. Install it or configure a local executable override")]
    EngineMissing(Engine),
    #[error("Storage operation failed: {0}")]
    Storage(String),
    #[error("Browser startup failed: {0}")]
    Launch(String),
    #[error("Local operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid message: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Chromium,
    Firefox,
}

impl std::fmt::Display for Engine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Chromium => "chromium",
            Self::Firefox => "firefox",
        })
    }
}

impl std::str::FromStr for Engine {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "chromium" => Ok(Self::Chromium),
            "firefox" => Ok(Self::Firefox),
            _ => Err(Error::Invalid("Select Chromium or Firefox")),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProfileId(String);

impl ProfileId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ProfileId {
    type Error = Error;

    fn try_from(value: String) -> Result<Self> {
        let bytes = value.as_bytes();
        let valid = bytes.len() == 36
            && bytes.iter().enumerate().all(|(index, byte)| {
                if [8, 13, 18, 23].contains(&index) {
                    *byte == b'-'
                } else {
                    byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()
                }
            });
        if !valid {
            return Err(Error::Invalid("Invalid profile ID"));
        }
        Ok(Self(value))
    }
}

impl From<ProfileId> for String {
    fn from(id: ProfileId) -> Self {
        id.0
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub engine: Engine,
}

impl ProfileInput {
    fn validate(&mut self) -> Result<()> {
        self.name = self.name.trim().to_owned();
        self.description = self.description.trim().to_owned();
        if self.name.is_empty()
            || self.name.chars().count() > 80
            || self.name.chars().any(char::is_control)
        {
            return Err(Error::Invalid(
                "Enter a profile name of 1–80 characters without control characters",
            ));
        }
        if self.description.chars().count() > 1000
            || self
                .description
                .chars()
                .any(|c| c.is_control() && c != '\n')
        {
            return Err(Error::Invalid(
                "Enter a description of up to 1,000 characters",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    pub description: String,
    pub engine: Engine,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_launch: Option<i64>,
    pub last_error: Option<String>,
    pub archived: bool,
    pub state: State,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Stopped,
    Starting,
    Running,
    Stopping,
    Unknown,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    System,
    Amoled,
    Catppuccin,
    Tokyo,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    Table,
    Grid,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub theme: Theme,
    pub view: View,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    List {},
    Inspect { id: ProfileId },
    Create { input: ProfileInput },
    Update { id: ProfileId, input: ProfileInput },
    Clone { id: ProfileId },
    Archive { id: ProfileId, archived: bool },
    Start { id: ProfileId },
    Stop { id: ProfileId },
    Engines {},
    Doctor {},
    Preferences {},
    SavePreferences { preferences: Preferences },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_components_and_unknown_fields() {
        assert!(ProfileId::try_from("../../.ssh".to_owned()).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"op":"list","args":["sh"]}"#).is_err());
        let mut input = ProfileInput {
            name: "   ".into(),
            description: String::new(),
            engine: Engine::Firefox,
        };
        assert!(input.validate().is_err());
    }
}
