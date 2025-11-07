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

    // region:    --- Error Boilerplate
}

pub use error::{Error, Result};

#[derive(sqlx::FromRow, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct State {
    serial_id: i64,
    name: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StateForCreate<'a> {
    name: &'a str,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StateForUpdate<'a> {
    pub name: &'a str,
}

pub struct StateBmc;

impl StateBmc {
    pub async fn get_all(mm: &ModelManager) -> Result<Vec<State>> {
        let states =
            sqlx::query_as!(State, "select serial_id, name from state;")
                .fetch_all(mm.dbx().db())
                .await
                .map_err(dbx::Error::from)?;

        Ok(states)
    }

    pub async fn create(
        mm: &ModelManager,
        state_c: StateForCreate<'_>,
    ) -> Result<State> {
        let StateForCreate { name } = state_c;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let state = sqlx::query_as!(
            State,
            "insert into state (name) values ($1) returning serial_id, name;",
            &name
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(state)
    }

    pub async fn update(
        mm: &ModelManager,
        state_serial_id: i64,
        state_u: StateForUpdate<'_>,
    ) -> Result<State> {
        let StateForUpdate { name } = state_u;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;
        let state = sqlx::query_as!(
            State,
            "update state set name = $2 where serial_id = $1 returning serial_id, name;",
            state_serial_id,
            &name,
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(state)
    }

    pub async fn delete(mm: &ModelManager, state_serial_id: i64) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            TrainType,
            "delete from state where serial_id = $1;",
            state_serial_id,
        )
        .execute(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        // if pg_query_result.rows_affected() == 0 {
        //     return Err()
        // }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    pub type Result<T> = std::result::Result<T, Error>;
    pub type Error = Box<dyn std::error::Error>; // For tests.

    use crate::_dev_utils;

    use super::*;
    use sqlx::{Pool, Postgres};

    #[sqlx::test]
    async fn test_get_all(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let _ = StateBmc::get_all(&mm).await?;

        Ok(())
    }
    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let state_fixture = StateForCreate {
            name: "Test State Name",
        };

        let state = StateBmc::create(&mm, state_fixture.clone()).await?;

        assert_eq!(state_fixture.name, state.name);

        Ok(())
    }

    #[sqlx::test]
    async fn update_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let state_create_fixture = StateForCreate {
            name: "Test State Name",
        };

        let state_update_fixture = StateForUpdate {
            name: "Test Updated State Name",
        };

        let state = StateBmc::create(&mm, state_create_fixture).await?;

        let state = StateBmc::update(
            &mm,
            state.serial_id,
            state_update_fixture.clone(),
        )
        .await?;

        assert_eq!(state.name, state_update_fixture.name);

        Ok(())
    }

    #[sqlx::test]
    async fn delete_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let state_fixture = StateForCreate {
            name: "Test State Name",
        };

        let state = StateBmc::create(&mm, state_fixture).await?;

        StateBmc::delete(&mm, state.serial_id).await?;

        Ok(())
    }
}

// endregion: --- Tests
