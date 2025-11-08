#![allow(unused)]

use serde::{Deserialize, Serialize};

use crate::model::{ModelManager, store::dbx};

mod error {
    use crate::model::store::dbx::{self, UniqueViolation};
    use serde::Serialize;
    use serde_with::serde_as;

    pub type Result<T> = std::result::Result<T, Error>;

    #[serde_as]
    #[derive(thiserror::Error, Debug, Serialize, strum_macros::Display)]
    pub enum Error {
        EntityNotFound {
            entity_id: String,
        },

        EntityNotUnique,

        #[error(transparent)]
        Dbx(dbx::Error),
    }

    impl From<dbx::Error> for Error {
        fn from(value: dbx::Error) -> Self {
            match value.resolve_unique_violation() {
                Some(UniqueViolation { .. }) => Self::EntityNotUnique,
                None => Self::Dbx(value),
            }
        }
    }
}

pub use error::{Error, Result};

#[derive(sqlx::FromRow, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainType {
    serial_id: i32,
    code: String,
    name: String,
}

#[deprecated]
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainTypeCreate<'a> {
    pub(crate) code: &'a str,
    pub(crate) name: &'a str,
}

#[deprecated]
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainTypeUpdate<'a> {
    pub code: Option<&'a str>,
    pub name: Option<&'a str>,
}

pub struct TrainTypeBmc;

impl TrainTypeBmc {
    pub async fn get_all(mm: &ModelManager) -> Result<Vec<TrainType>> {
        let train_types = sqlx::query_as!(
            TrainType,
            "select serial_id, code, name from train_type;"
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(train_types)
    }
}

// region:    --- Tests

#[cfg(test)]
mod tests {
    pub type Result<T> = std::result::Result<T, Error>;
    pub type Error = Box<dyn std::error::Error>; // For tests.

    use crate::_dev_utils;

    use super::*;
    use sqlx::{Pool, Postgres};

    #[sqlx::test]
    async fn get_all_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let station_types = TrainTypeBmc::get_all(&mm).await?;

        // TODO: assert

        Ok(())
    }
}

// endregion: --- Tests
