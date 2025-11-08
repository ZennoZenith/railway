use serde::Deserialize;

mod limit;

pub use limit::Limit;

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "content")]
pub enum DbOption<T> {
    Value(T),
    Null,
}
