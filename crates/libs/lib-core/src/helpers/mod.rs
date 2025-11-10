use serde::Deserialize;

mod date;
mod limit;
mod train_runs_on;

pub use date::DateString;
pub use limit::Limit;
pub use train_runs_on::RunningDays;

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "content")]
pub enum DbOption<T> {
    Value(T),
    Null,
}

pub trait DbOptionResolve<T> {
    fn resolve_or(self, value: Option<T>) -> Option<T>;
}

impl<T> DbOptionResolve<T> for Option<DbOption<T>> {
    fn resolve_or(self, value: Option<T>) -> Option<T> {
        match self {
            Some(DbOption::Value(v)) => Some(v),
            Some(DbOption::Null) => None,
            None => value,
        }
    }
}
