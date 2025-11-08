use std::{fmt::Debug, str::FromStr};

use bigdecimal::BigDecimal;
use lib_utils::time::TimeRfc3339;
use serde::{Deserialize, Serialize};

use crate::{
    helpers::{DbOption, Limit},
    model::{ModelManager, store::dbx},
};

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

#[derive(
    Clone,
    Debug,
    Default,
    Deserialize,
    Serialize,
    strum_macros::Display,
    strum_macros::EnumString,
    PartialEq,
    Eq,
)]
#[strum(ascii_case_insensitive)]
#[non_exhaustive]
pub enum StationType {
    #[default]
    Unknown,
    Terminus,
    Junction,
    Regular,
    Workshop,
    Port,
    Shed,
    Yard,
    Siding,
    Cabin,
    Depot,
    Point,
}

impl<'a> From<&'a StationType> for &'static str {
    fn from(value: &'a StationType) -> Self {
        match value {
            StationType::Unknown => "unknown",
            StationType::Terminus => "terminus",
            StationType::Junction => "junction",
            StationType::Regular => "regular",
            StationType::Workshop => "workshop",
            StationType::Port => "port",
            StationType::Shed => "shed",
            StationType::Yard => "yard",
            StationType::Siding => "siding",
            StationType::Cabin => "cabin",
            StationType::Depot => "depot",
            StationType::Point => "point",
        }
    }
}
impl From<StationType> for &'static str {
    fn from(value: StationType) -> Self {
        Into::<Self>::into(&value)
    }
}

impl From<String> for StationType {
    fn from(value: String) -> Self {
        Self::from_str(&value).unwrap_or_default()
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for StationType
where
    // we want to delegate some of the work to string decoding so let's make sure strings
    // are supported by the database
    &'r str: sqlx::Decode<'r, sqlx::Postgres>,
{
    fn decode(
        value: <sqlx::Postgres as sqlx::Database>::ValueRef<'r>,
    ) -> std::result::Result<
        StationType,
        Box<dyn std::error::Error + 'static + Send + Sync>,
    > {
        // the interface of ValueRef is largely unstable at the moment
        // so this is not directly implementable

        // however, you can delegate to a type that matches the format of the type you want
        // to decode (such as a UTF-8 string)

        let value = <&str as sqlx::Decode<sqlx::Postgres>>::decode(value)?;

        // now you can parse this into your type (assuming there is a `FromStr`)

        Ok(match StationType::from_str(value) {
            Ok(v) => v,
            Err(_) => {
                tracing::warn!("Invalid station type: {value}");
                Self::default()
            }
        })
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for StationType {
    fn encode_by_ref(
        &self,
        buf: &mut <sqlx::Postgres as sqlx::Database>::ArgumentBuffer<'q>,
    ) -> std::result::Result<sqlx::encode::IsNull, sqlx::error::BoxDynError>
    {
        let s: &'static str = self.into();
        <&'static str as sqlx::Encode<sqlx::Postgres>>::encode(s, buf)
    }
}

#[cfg(test)]
impl rand::distr::Distribution<StationType> for rand::distr::StandardUniform {
    fn sample<R: rand::Rng + ?Sized>(&self, rng: &mut R) -> StationType {
        match rng.random_range(0..=11) {
            0 => StationType::Unknown,
            1 => StationType::Terminus,
            2 => StationType::Junction,
            3 => StationType::Regular,
            4 => StationType::Workshop,
            5 => StationType::Port,
            6 => StationType::Shed,
            7 => StationType::Yard,
            8 => StationType::Siding,
            9 => StationType::Cabin,
            10 => StationType::Depot,
            11 => StationType::Point,
            _ => unreachable!(),
        }
    }
}

#[derive(sqlx::FromRow, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    pub(crate) serial_id: i32,
    pub(crate) code: String,
    name: String,
    state_name: String,
    zone_code: String,
    alternate_name: Option<String>,
    station_type: StationType,
    number_of_platform: i16,
    hindi_name: Option<String>,
    latitude: Option<BigDecimal>,
    longitude: Option<BigDecimal>,
    mtime: TimeRfc3339,
}

#[derive(sqlx::FromRow, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationShort {
    serial_id: i32,
    code: String,
    name: String,
    station_type: String,
    number_of_platform: i16,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationForCreate<'a> {
    pub(crate) code: &'a str,
    pub(crate) name: &'a str,
    pub(crate) zone_code: &'a str,
    pub(crate) state_name: &'a str,
    pub(crate) alternate_name: Option<&'a str>,
    pub(crate) station_type: StationType,
    pub(crate) number_of_platform: i16,
    pub(crate) hindi_name: Option<&'a str>,
    pub(crate) latitude: Option<BigDecimal>,
    pub(crate) longitude: Option<BigDecimal>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationForUpdate<'a> {
    pub(crate) code: Option<&'a str>,
    pub(crate) name: Option<&'a str>,
    pub(crate) zone_code: Option<&'a str>,
    pub(crate) state_name: Option<&'a str>,
    pub(crate) alternate_name: Option<DbOption<&'a str>>,
    pub(crate) station_type: Option<StationType>,
    pub(crate) number_of_platform: Option<i16>,
    pub(crate) hindi_name: Option<DbOption<&'a str>>,
    pub(crate) latitude: Option<DbOption<BigDecimal>>,
    pub(crate) longitude: Option<DbOption<BigDecimal>>,
}

pub struct StationBmc;

impl StationBmc {
    pub async fn create(
        mm: &ModelManager,
        zone_c: StationForCreate<'_>,
    ) -> Result<Station> {
        let StationForCreate {
            name,
            code,
            zone_code,
            state_name,
            alternate_name,
            station_type,
            number_of_platform,
            hindi_name,
            latitude,
            longitude,
        } = zone_c;
        let station_type: &'static str = station_type.into();

        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let station_serial_id = sqlx::query!(
            "insert into station (
                name, code, alternate_name, number_of_platform, hindi_name,
                latitude, longitude, state_serial_id, zone_serial_id,
                station_type_serial_id)
                values ( $1, $2, $3, $4, $5, $6, $7,
                (select serial_id from state s where s.name = $8 limit 1),
                (select serial_id from zone z where z.code = $9 limit 1),
                (select serial_id from station_type st where st.typ = $10 limit 1))
            returning serial_id;",
            name,
            code,
            alternate_name,
            number_of_platform,
            hindi_name,
            latitude,
            longitude,
            state_name,
            zone_code,
            station_type,
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?.serial_id;

        mm.dbx().commit_txn().await?;

        let station = Self::get_by_serial_id(&mm, station_serial_id).await?;

        Ok(station)
    }

    pub(crate) async fn get_by_serial_id(
        mm: &ModelManager,
        serial_id: i32,
    ) -> Result<Station> {
        let station = sqlx::query_as!(
            Station,
            "select s.serial_id, s.name, s.code, z.code as zone_code, st.name as state_name, s.alternate_name,
                stt.typ as station_type, s.number_of_platform, s.hindi_name, s.latitude, s.longitude, s.mtime
             from station s
             inner join state st on st.serial_id = s.state_serial_id
             inner join zone z on z.serial_id = s.zone_serial_id
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where
                 s.serial_id = $1
             limit 1;",
             serial_id
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(station)
    }

    pub async fn get_by_code(mm: &ModelManager, code: &str) -> Result<Station> {
        let station = sqlx::query_as!(
            Station,
            "select s.serial_id, s.name, s.code, z.code as zone_code, st.name as state_name, s.alternate_name,
                stt.typ as station_type, s.number_of_platform, s.hindi_name, s.latitude, s.longitude, s.mtime
             from station s
             inner join state st on st.serial_id = s.state_serial_id
             inner join zone z on z.serial_id = s.zone_serial_id
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where
                 s.code = $1
             limit 1;",
             code
        )
        .fetch_optional(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?
        .ok_or_else(|| Error::EntityNotFound { entity_id: code.to_string() })?;

        Ok(station)
    }

    pub async fn get_many_by_code(
        mm: &ModelManager,
        codes: Vec<String>,
    ) -> Result<Vec<Station>> {
        let codes = codes.into_iter().take(10).collect::<Vec<String>>();

        let stations = sqlx::query_as!(
            Station,
            "select s.serial_id, s.name, s.code, z.code as zone_code, st.name as state_name, s.alternate_name,
                stt.typ as station_type, s.number_of_platform, s.hindi_name, s.latitude, s.longitude, s.mtime
             from station s
             inner join state st on st.serial_id = s.state_serial_id
             inner join zone z on z.serial_id = s.zone_serial_id
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where s.code in (select unnest($1::text[]));",
             &codes
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(stations)
    }

    pub(crate) async fn get_many_by_serial_id(
        mm: &ModelManager,
        serial_ids: Vec<i32>,
    ) -> Result<Vec<Station>> {
        let stations = sqlx::query_as!(
            Station,
            "select s.serial_id, s.name, s.code, z.code as zone_code, st.name as state_name, s.alternate_name,
                stt.typ as station_type, s.number_of_platform, s.hindi_name, s.latitude, s.longitude, s.mtime
             from station s
             inner join state st on st.serial_id = s.state_serial_id
             inner join zone z on z.serial_id = s.zone_serial_id
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where s.serial_id in (select unnest($1::int[]));",
             &serial_ids
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(stations)
    }

    pub async fn get_by_code_short(
        mm: &ModelManager,
        code: &str,
    ) -> Result<StationShort> {
        let station = sqlx::query_as!(
            StationShort,
            "select s.serial_id, s.name, s.code, stt.typ as station_type, s.number_of_platform
             from station s
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where
                 s.code = $1
             limit 1;",
             code
        )
        .fetch_optional(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?
        .ok_or_else(|| Error::EntityNotFound { entity_id: code.to_string() })?;

        Ok(station)
    }

    pub async fn get_many_by_code_short(
        mm: &ModelManager,
        code: Vec<String>,
    ) -> Result<Vec<StationShort>> {
        let code = code.into_iter().take(10).collect::<Vec<String>>();

        let stations = sqlx::query_as!(
            StationShort,
            "select s.serial_id, s.name, s.code, stt.typ as station_type, s.number_of_platform
             from station s
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
             where s.code in (select unnest($1::text[]));",
             &code
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(stations)
    }

    pub async fn get_like(
        mm: &ModelManager,
        q: &str,
        limit: Limit,
    ) -> Result<Vec<StationShort>> {
        let query_param = [
            format!("%{q}%"),
            q.to_string(),
            format!("{q}%"),
            format!("%{q}"),
        ];

        let stations = sqlx::query_as!(
            StationShort,
            "select s.serial_id, s.name, s.code, stt.typ as station_type, s.number_of_platform
             from station s
             inner join station_type stt on stt.serial_id = s.station_type_serial_id
                where code ilike $1 
                    or name ilike $1
                    order by case
                        when code ilike $2 then 1
                        when code ilike $3 then 2
                        when code ilike $4 then 3
                        when name ilike $2 then 4
                        when name ilike $3 then 5
                        when name ilike $4 then 6
                        else 7
                    end 
             limit $5;",
            query_param[0],
            query_param[1],
            query_param[2],
            query_param[3],
            limit.inner() as i64
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(stations)
    }

    pub async fn update(
        mm: &ModelManager,
        station_serial_id: i32,
        station_u: StationForUpdate<'_>,
    ) -> Result<Station> {
        let mm_with_txn = mm.new_with_txn();
        mm_with_txn.dbx().begin_txn().await?;

        let station =
            Self::get_by_serial_id(&mm_with_txn, station_serial_id).await?;

        let StationForUpdate {
            code,
            name,
            zone_code,
            state_name,
            alternate_name,
            station_type,
            number_of_platform,
            hindi_name,
            latitude,
            longitude,
        } = station_u;

        let code = code.unwrap_or(station.code.as_str());
        let name = name.unwrap_or(station.name.as_str());
        let zone_code = zone_code.unwrap_or(station.zone_code.as_str());
        let state_name = state_name.unwrap_or(station.state_name.as_str());
        let station_type = station_type.unwrap_or(station.station_type);
        let number_of_platform =
            number_of_platform.unwrap_or(station.number_of_platform);

        let alternate_name = match alternate_name {
            Some(DbOption::Value(v)) => Some(v),
            Some(DbOption::Null) => None,
            None => station.alternate_name.as_deref(),
        };
        let hindi_name = match hindi_name {
            Some(DbOption::Value(v)) => Some(v),
            Some(DbOption::Null) => None,
            None => station.hindi_name.as_deref(),
        };
        let latitude = match latitude {
            Some(DbOption::Value(v)) => Some(v),
            Some(DbOption::Null) => None,
            None => station.latitude,
        };
        let longitude = match longitude {
            Some(DbOption::Value(v)) => Some(v),
            Some(DbOption::Null) => None,
            None => station.longitude,
        };

        let station_type: &'static str = station_type.into();

        sqlx::query!(
            "update station set
                name = $2,
                code = $3,
                alternate_name = $4,
                number_of_platform = $5,
                hindi_name = $6,
                latitude = $7,
                longitude = $8,
                state_serial_id = (select serial_id from state s where s.name = $9 limit 1),
                zone_serial_id = (select serial_id from zone z where z.code = $10 limit 1),
                station_type_serial_id = (select serial_id from station_type st where st.typ = $11 limit 1),
                mtime = current_timestamp
            where serial_id = $1;",
            station_serial_id,
            code,
            name,
            alternate_name,
            number_of_platform,
            hindi_name,
            latitude,
            longitude,
            state_name,
            zone_code,
            station_type,
        )
        .fetch_one(mm_with_txn.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm_with_txn.dbx().commit_txn().await?;

        let station = Self::get_by_serial_id(mm, station_serial_id).await?;

        Ok(station)
    }

    pub async fn delete(
        mm: &ModelManager,
        station_serial_id: i32,
    ) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            TrainType,
            "delete from station where serial_id = $1;",
            station_serial_id,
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

    use crate::{
        _dev_utils,
        model::{state::StateBmc, zone::ZoneBmc},
        test_helper::{FakeStation, FakeStationTestDate},
    };

    use super::*;
    use sqlx::{Pool, Postgres};

    async fn create_station(
        mm: &'_ ModelManager,
    ) -> Result<(StationForCreate<'_>, Station)> {
        let FakeStationTestDate {
            state: state_fixture,
            zone: zone_fixture,
            station: station_fixture,
        } = FakeStation::generate_create();

        let _state = StateBmc::create(mm, state_fixture).await?;
        let _zone = ZoneBmc::create(mm, zone_fixture).await?;

        Ok((
            station_fixture.clone(),
            StationBmc::create(mm, station_fixture).await?,
        ))
    }

    #[sqlx::test]
    async fn create_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;

        let (station_fixture, station) = create_station(&mm).await?;

        assert_eq!(station.code, station_fixture.code);
        assert_eq!(station.name, station_fixture.name);
        assert_eq!(station.station_type, station_fixture.station_type);
        assert_eq!(
            station.number_of_platform,
            station_fixture.number_of_platform
        );

        Ok(())
    }

    #[sqlx::test]
    async fn get_by_serial_id_ok(pool: Pool<Postgres>) -> Result<()> {
        let mm = _dev_utils::init_test_db(pool).await?;
        let (_, station) = create_station(&mm).await?;

        let returned_station =
            StationBmc::get_by_serial_id(&mm, station.serial_id).await?;

        assert_eq!(station.code, returned_station.code);
        assert_eq!(station.name, returned_station.name);

        Ok(())
    }

    // TODO: test for updating station with partial data provided
}

// endregion: --- Tests
