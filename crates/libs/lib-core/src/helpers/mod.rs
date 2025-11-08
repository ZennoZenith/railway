use serde::Deserialize;

mod limit;
mod train_runs_on;

pub use limit::Limit;
pub use train_runs_on::RunningDays;

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "content")]
pub enum DbOption<T> {
    Value(T),
    Null,
}
