use serde::Serialize;

use crate::model::ModelManager;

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

    // region:    --- Error Boilerplate
}

pub use error::{Error, Result};

#[derive(sqlx::FromRow, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub state_name: String,
}

pub struct StateBmc;

impl StateBmc {
    pub async fn get_all(mm: &ModelManager) -> Result<Vec<State>> {
        let sqlx_query = sqlx::query_as::<_, State>("SELECT * FROM state;");

        let states = mm.dbx().fetch_all(sqlx_query).await?;

        Ok(states)
    }
}

#[cfg(test)]
mod tests {
    pub type Result<T> = std::result::Result<T, Error>;
    pub type Error = Box<dyn std::error::Error>; // For tests.

    // use super::*;
    use crate::{_dev_utils, model::state::StateBmc};
    use sqlx::{Pool, Postgres};

    #[sqlx::test]
    async fn test_get_all(pool: Pool<Postgres>) -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test_db(pool).await?;

        let _ = StateBmc::get_all(&mm).await?;

        // // -- Clean

        Ok(())
    }
}

// endregion: --- Tests
