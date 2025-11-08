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

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainTypeCreate<'a> {
    pub(crate) code: &'a str,
    pub(crate) name: &'a str,
}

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

    pub async fn create(
        mm: &ModelManager,
        train_type_c: TrainTypeCreate<'_>,
    ) -> Result<TrainType> {
        let TrainTypeCreate { name, code } = train_type_c;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let train_type = sqlx::query_as!(
            TrainType,
            "insert into train_type (code, name) values ($1, $2) returning serial_id, name, code;",
            &code,
            &name
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(train_type)
    }

    pub async fn update(
        mm: &ModelManager,
        train_type_serial_id: i32,
        train_type_u: TrainTypeUpdate<'_>,
    ) -> Result<TrainType> {
        let TrainTypeUpdate { code, name } = train_type_u;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let train_type = sqlx::query_as!(
            TrainType,
            "update train_type set
              code = coalesce($2, code),
              name = coalesce($3, name),
              mtime = current_timestamp
            where serial_id = $1
            returning serial_id, code, name;",
            train_type_serial_id,
            code.as_deref(),
            name.as_deref()
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(train_type)
    }

    pub async fn delete(
        mm: &ModelManager,
        train_type_serial_id: i32,
    ) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            TrainType,
            "delete from train_type where serial_id = $1;",
            train_type_serial_id,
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

// region:    --- Tests

#[cfg(test)]
mod tests {
    pub type Result<T> = std::result::Result<T, Error>;
    pub type Error = Box<dyn std::error::Error>; // For tests.

    use crate::{_dev_utils, test_helper::FakeTrainType};

    use super::*;
    use sqlx::{Pool, Postgres};

    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_create_fixture = FakeTrainType::generate_create();

        let train_type =
            TrainTypeBmc::create(&mm, train_type_create_fixture.clone())
                .await?;

        assert_eq!(train_type_create_fixture.code, train_type.code);
        assert_eq!(train_type_create_fixture.name, train_type.name);

        Ok(())
    }

    #[sqlx::test]
    async fn update_code_name_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_create_fixture = FakeTrainType::generate_create();
        let train_type =
            TrainTypeBmc::create(&mm, train_type_create_fixture.clone())
                .await?;

        // region:    --- Assertion
        let train_type_update_fixture =
            FakeTrainType::generate_update(false, true);
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_update_fixture.clone(),
        )
        .await?;

        assert_eq!(
            train_type.code, train_type_create_fixture.code,
            "only name is updated"
        );
        assert_eq!(
            train_type.name,
            train_type_update_fixture.name.unwrap(),
            "only name is updated"
        );
        // endregion: --- Assertion

        // region:    --- Assertion
        let train_type_create_fixture = train_type.clone();
        let train_type_update_fixture =
            FakeTrainType::generate_update(true, false);
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_update_fixture.clone(),
        )
        .await?;
        assert_eq!(
            train_type.code,
            train_type_update_fixture.code.unwrap(),
            "only code is updated"
        );
        assert_eq!(
            train_type.name, train_type_create_fixture.name,
            "only code is updated"
        );
        // endregion: --- Assertion

        // region:    --- Assertion
        let train_type_update_fixture =
            FakeTrainType::generate_update(true, true);
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_update_fixture.clone(),
        )
        .await?;
        assert_eq!(
            train_type.code,
            train_type_update_fixture.code.unwrap(),
            "code & name is updated"
        );
        assert_eq!(
            train_type.name,
            train_type_update_fixture.name.unwrap(),
            "code & name is updated"
        );
        // endregion: --- Assertion

        Ok(())
    }

    #[sqlx::test]
    async fn delete_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_fixture = FakeTrainType::generate_create();

        let train_type = TrainTypeBmc::create(&mm, train_type_fixture).await?;

        TrainTypeBmc::delete(&mm, train_type.serial_id).await?;

        Ok(())
    }
}

// endregion: --- Tests
