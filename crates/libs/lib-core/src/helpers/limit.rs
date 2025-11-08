use std::str::FromStr;

use crate::config::core_config;

#[derive(Clone, Copy, Debug)]
pub struct Limit(u16);

impl Limit {
    pub fn inner(&self) -> u16 {
        self.0
    }

    pub fn is_in_range(&self, max: u16) -> bool {
        if self.0 > 0 && self.0 <= max {
            return true;
        }
        false
    }
}

impl Default for Limit {
    fn default() -> Self {
        Self(core_config().DB_ROW_DEFAULT_LIMIT)
    }
}

impl std::fmt::Display for Limit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Limit {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().parse::<u16>() {
            Ok(x) if x > core_config().DB_ROW_MAX_LIMIT => {
                Err("Limit value over MAX")
            }
            Ok(x) if x < 1 => Err("Limit value less than 1"),
            Ok(x) => Ok(Self(x)),
            Err(_) => Err("Limit is not a u16 number"),
        }
    }
}

impl TryFrom<&str> for Limit {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_lowercase().parse::<u16>() {
            Ok(x) if x > core_config().DB_ROW_MAX_LIMIT => {
                Err("Limit value over MAX")
            }
            Ok(x) if x < 1 => Err("Limit value less than 1"),
            Ok(x) => Ok(Self(x)),
            Err(_) => Err("Limit is not a u16 number"),
        }
    }
}

impl TryFrom<u16> for Limit {
    type Error = &'static str;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            x if x > core_config().DB_ROW_MAX_LIMIT => {
                Err("Limit value over MAX")
            }
            x if x < 1 => Err("Limit value less than 1"),
            x => Ok(Self(x)),
        }
    }
}
