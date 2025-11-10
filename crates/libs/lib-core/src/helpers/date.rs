use std::{fmt::Debug, ops::Deref, str::FromStr};

use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime, macros::format_description};

#[derive(
    Deserialize,
    Serialize,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    sqlx::Type,
)]
#[sqlx(transparent)]
pub struct DateString(Date);

impl DateString {
    pub fn inner(&self) -> Date {
        self.0
    }
}

impl Default for DateString {
    fn default() -> Self {
        Self(OffsetDateTime::now_utc().date())
    }
}

impl std::fmt::Display for DateString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let my_format = format_description!("[year]-[month]-[day]");
        self.0.format(my_format).fmt(f)
    }
}

impl Deref for DateString {
    type Target = Date;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromStr for DateString {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let my_format = format_description!("[year]-[month]-[day]");
        Date::parse(value.trim(), &my_format).map_err(|_| "Invalid date format. Must be in this format -> [year]-[month]-[day]").map(DateString)
    }
}

impl TryFrom<&str> for DateString {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for DateString {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}
