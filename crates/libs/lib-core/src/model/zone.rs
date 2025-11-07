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
pub struct Zone {
    serial_id: i64,
    code: String,
    name: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ZoneForCreate<'a> {
    code: &'a str,
    name: &'a str,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ZoneForUpdate<'a> {
    pub code: Option<&'a str>,
    pub name: Option<&'a str>,
}

pub struct ZoneBmc;

impl ZoneBmc {
    pub async fn get_all(mm: &ModelManager) -> Result<Vec<Zone>> {
        let zones =
            sqlx::query_as!(Zone, "select serial_id, code, name from zone;")
                .fetch_all(mm.dbx().db())
                .await
                .map_err(dbx::Error::from)?;

        Ok(zones)
    }

    pub async fn create(
        mm: &ModelManager,
        zone_c: ZoneForCreate<'_>,
    ) -> Result<Zone> {
        let ZoneForCreate { name, code } = zone_c;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let zone = sqlx::query_as!(
            Zone,
            "insert into zone (code, name) values ($1, $2) returning serial_id, name, code;",
            &code,
            &name
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(zone)
    }

    pub async fn update(
        mm: &ModelManager,
        zone_serial_id: i64,
        zone_u: ZoneForUpdate<'_>,
    ) -> Result<Zone> {
        let ZoneForUpdate { code, name } = zone_u;

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let zone = sqlx::query_as!(
            Zone,
            "update zone set
              code = coalesce($2, code),
              name = coalesce($3, name)
            where serial_id = $1
            returning serial_id, code, name;",
            zone_serial_id,
            code.as_deref(),
            name.as_deref()
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm.dbx().commit_txn().await?;

        Ok(zone)
    }

    pub async fn delete(mm: &ModelManager, zone_serial_id: i64) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            Zone,
            "delete from zone where serial_id = $1;",
            zone_serial_id,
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

        let _ = ZoneBmc::get_all(&mm).await?;

        Ok(())
    }
    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let zone_fixture = ZoneForCreate {
            code: "TEST",
            name: "Test Name",
        };

        let zone = ZoneBmc::create(&mm, zone_fixture.clone()).await?;

        assert_eq!(zone_fixture.code, zone.code);
        assert_eq!(zone_fixture.name, zone.name);

        Ok(())
    }

    #[sqlx::test]
    async fn update_code_name_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let zone_fixture = ZoneForCreate {
            code: "TEST",
            name: "Test Name",
        };

        let zone = ZoneBmc::create(&mm, zone_fixture).await?;

        // region:    --- Assertion
        let zone_updated = ZoneForUpdate {
            code: None,
            name: Some("Test Updated Name"),
        };
        let zone =
            ZoneBmc::update(&mm, zone.serial_id, zone_updated.clone()).await?;
        assert_eq!(zone.code, "TEST", "only name is updated");
        assert_eq!(
            zone.name,
            zone_updated.name.unwrap(),
            "only name is updated"
        );
        // endregion: --- Assertion

        // region:    --- Assertion
        let zone_updated = ZoneForUpdate {
            code: Some("TESTU"),
            name: None,
        };
        let zone =
            ZoneBmc::update(&mm, zone.serial_id, zone_updated.clone()).await?;
        assert_eq!(
            zone.code,
            zone_updated.code.unwrap(),
            "only code is updated"
        );
        assert_eq!(zone.name, "Test Updated Name", "only code is updated");
        // endregion: --- Assertion

        // region:    --- Assertion
        let zone_updated = ZoneForUpdate {
            code: Some("UTEST"),
            name: Some("Test U Name"),
        };
        let zone =
            ZoneBmc::update(&mm, zone.serial_id, zone_updated.clone()).await?;
        assert_eq!(
            zone.code,
            zone_updated.code.unwrap(),
            "code & name is updated"
        );
        assert_eq!(
            zone.name,
            zone_updated.name.unwrap(),
            "code & name is updated"
        );
        // endregion: --- Assertion

        Ok(())
    }

    #[sqlx::test]
    async fn delete_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let zone_fixture = ZoneForCreate {
            code: "TEST",
            name: "Test Name",
        };

        let zone = ZoneBmc::create(&mm, zone_fixture).await?;

        ZoneBmc::delete(&mm, zone.serial_id).await?;

        Ok(())
    }
}

// endregion: --- Tests
