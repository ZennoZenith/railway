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
    serial_id: i64,
    code: String,
    name: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainTypeCreate<'a> {
    code: &'a str,
    name: &'a str,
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
        train_type_serial_id: i64,
        train_type_u: TrainTypeUpdate<'_>,
    ) -> Result<TrainType> {
        let TrainTypeUpdate { code, name } = train_type_u;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let train_type = sqlx::query_as!(
            TrainType,
            "update train_type set
              code = coalesce($2, code),
              name = coalesce($3, name)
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
        train_type_serial_id: i64,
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

        let _ = TrainTypeBmc::get_all(&mm).await?;

        Ok(())
    }
    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_fixture = TrainTypeCreate {
            code: "TEST",
            name: "Test Name",
        };

        let train_type =
            TrainTypeBmc::create(&mm, train_type_fixture.clone()).await?;

        assert_eq!(train_type_fixture.code, train_type.code);
        assert_eq!(train_type_fixture.name, train_type.name);

        Ok(())
    }

    #[sqlx::test]
    async fn update_code_name_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_fixture = TrainTypeCreate {
            code: "TEST",
            name: "Test Name",
        };

        let train_type = TrainTypeBmc::create(&mm, train_type_fixture).await?;

        // region:    --- Assertion
        let train_type_updated = TrainTypeUpdate {
            code: None,
            name: Some("Test Updated Name"),
        };
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_updated.clone(),
        )
        .await?;
        assert_eq!(train_type.code, "TEST", "only name is updated");
        assert_eq!(
            train_type.name,
            train_type_updated.name.unwrap(),
            "only name is updated"
        );
        // endregion: --- Assertion

        // region:    --- Assertion
        let train_type_updated = TrainTypeUpdate {
            code: Some("TESTU"),
            name: None,
        };
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_updated.clone(),
        )
        .await?;
        assert_eq!(
            train_type.code,
            train_type_updated.code.unwrap(),
            "only code is updated"
        );
        assert_eq!(
            train_type.name, "Test Updated Name",
            "only code is updated"
        );
        // endregion: --- Assertion

        // region:    --- Assertion
        let train_type_updated = TrainTypeUpdate {
            code: Some("UTEST"),
            name: Some("Test U Name"),
        };
        let train_type = TrainTypeBmc::update(
            &mm,
            train_type.serial_id,
            train_type_updated.clone(),
        )
        .await?;
        assert_eq!(
            train_type.code,
            train_type_updated.code.unwrap(),
            "code & name is updated"
        );
        assert_eq!(
            train_type.name,
            train_type_updated.name.unwrap(),
            "code & name is updated"
        );
        // endregion: --- Assertion

        Ok(())
    }

    #[sqlx::test]
    async fn delete_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let train_type_fixture = TrainTypeCreate {
            code: "TEST",
            name: "Test Name",
        };

        let train_type = TrainTypeBmc::create(&mm, train_type_fixture).await?;

        TrainTypeBmc::delete(&mm, train_type.serial_id).await?;

        Ok(())
    }
}

// endregion: --- Tests
