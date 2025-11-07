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
pub struct StationType {
    serial_id: i64,
    typ: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationTypeForCreate<'a> {
    typ: &'a str,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationTypeForUpdate<'a> {
    pub typ: &'a str,
}

pub struct StationTypeBmc;

impl StationTypeBmc {
    pub async fn get_all(mm: &ModelManager) -> Result<Vec<StationType>> {
        let station_types = sqlx::query_as!(
            StationType,
            "select serial_id, typ from station_type;"
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(station_types)
    }

    pub async fn create(
        mm: &ModelManager,
        station_type_c: StationTypeForCreate<'_>,
    ) -> Result<StationType> {
        let StationTypeForCreate { typ } = station_type_c;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let station_type = sqlx::query_as!(
            StationType,
            "insert into station_type (typ) values ($1) returning serial_id, typ;",
            &typ
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(station_type)
    }

    pub async fn update(
        mm: &ModelManager,
        station_type_serial_id: i64,
        station_type_u: StationTypeForUpdate<'_>,
    ) -> Result<StationType> {
        let StationTypeForUpdate { typ } = station_type_u;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;
        let station_type = sqlx::query_as!(
            StationType,
            "update station_type set typ = $2 where serial_id = $1 returning serial_id, typ;",
            station_type_serial_id,
            &typ,
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(station_type)
    }

    pub async fn delete(
        mm: &ModelManager,
        station_type_serial_id: i64,
    ) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            TrainType,
            "delete from station_type where serial_id = $1;",
            station_type_serial_id,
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

        let _ = StationTypeBmc::get_all(&mm).await?;

        Ok(())
    }
    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let station_type_fixture = StationTypeForCreate {
            typ: "Test station_type Name",
        };

        let station_type =
            StationTypeBmc::create(&mm, station_type_fixture.clone()).await?;

        assert_eq!(station_type_fixture.typ, station_type.typ);

        Ok(())
    }

    #[sqlx::test]
    async fn update_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let station_type_create_fixture = StationTypeForCreate {
            typ: "Test station_type Name",
        };

        let station_type_update_fixture = StationTypeForUpdate {
            typ: "Test Updated station_type Name",
        };

        let station_type =
            StationTypeBmc::create(&mm, station_type_create_fixture).await?;

        let station_type = StationTypeBmc::update(
            &mm,
            station_type.serial_id,
            station_type_update_fixture.clone(),
        )
        .await?;

        assert_eq!(station_type.typ, station_type_update_fixture.typ);

        Ok(())
    }

    #[sqlx::test]
    async fn delete_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let station_type_fixture = StationTypeForCreate {
            typ: "Test station_type Name",
        };

        let station_type =
            StationTypeBmc::create(&mm, station_type_fixture).await?;

        StationTypeBmc::delete(&mm, station_type.serial_id).await?;

        Ok(())
    }
}

// endregion: --- Tests
