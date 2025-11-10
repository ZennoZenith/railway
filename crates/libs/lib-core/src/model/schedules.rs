use bigdecimal::BigDecimal;
use itertools::MultiUnzip;
use serde::{Deserialize, Serialize};
use time::Time;

pub use error::{Error, Result};

use crate::model::{
    ModelManager,
    station::{StationBmc, StationShort},
    store::dbx,
};

mod error {
    use crate::model::{
        station,
        store::dbx::{self, UniqueViolation},
        train,
    };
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

        StationFetchError(#[from] station::Error),
        TrainFetchError(#[from] train::Error),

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

#[derive(sqlx::FromRow, Debug, Clone)]
pub struct ScheduleRaw {
    serial_id: i64,
    sr_no: BigDecimal,
    station_serial_id: i32,
    code: String,
    name: String,
    station_type: String,
    number_of_platform: i16,
    arrival: Time,
    departure: Time,
    halt_time_sec: i32,
    platform: Option<String>,
    day_count: i16,
    distance_km: f32,
    speed_kmph: f32,
    boarding_disabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Schedule {
    pub(crate) serial_id: i64,
    pub(crate) sr_no: BigDecimal,
    pub(crate) station: StationShort,
    pub(crate) arrival: Time,
    pub(crate) departure: Time,
    pub(crate) halt_time_sec: i32,
    pub(crate) platform: Option<String>,
    pub(crate) day_count: i16,
    pub(crate) distance_km: f32,
    pub(crate) speed_kmph: f32,
    pub(crate) boarding_disabled: bool,
}

impl From<ScheduleRaw> for Schedule {
    fn from(value: ScheduleRaw) -> Self {
        Schedule {
            serial_id: value.serial_id,
            sr_no: value.sr_no,
            station: StationShort {
                serial_id: value.station_serial_id,
                code: value.code,
                name: value.name,
                station_type: value.station_type,
                number_of_platform: value.number_of_platform,
            },
            arrival: value.arrival,
            departure: value.departure,
            halt_time_sec: value.halt_time_sec,
            platform: value.platform,
            day_count: value.day_count,
            distance_km: value.distance_km,
            speed_kmph: value.speed_kmph,
            boarding_disabled: value.boarding_disabled,
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleForCreate<'a> {
    sr_no: BigDecimal,
    station_code: &'a str,
    arrival: Time,
    departure: Time,
    halt_time_sec: i32,
    platform: Option<&'a str>,
    day_count: i16,
    distance_km: f32,
    speed_kmph: f32,
    boarding_disabled: bool,
}

pub struct ScheduleBmc;

impl ScheduleBmc {
    pub async fn create(
        mm: &ModelManager,
        train_number: &str,
        schedule_c: Vec<ScheduleForCreate<'_>>,
    ) -> Result<Vec<Schedule>> {
        type InnerScheduleVecs<'a> = (
            Vec<BigDecimal>,
            Vec<String>,
            Vec<Time>,
            Vec<Time>,
            Vec<i32>,
            Vec<Option<&'a str>>,
            Vec<i16>,
            Vec<f32>,
            Vec<f32>,
            Vec<bool>,
        );

        let (
            sr_no_vec,
            station_code_vec,
            arrival_vec,
            departure_vec,
            halt_time_sec_vec,
            platform_vec,
            day_count_vec,
            distance_km_vec,
            speed_kmph_vec,
            boarding_disabled_vec,
        ): InnerScheduleVecs = schedule_c
            .into_iter()
            .map(|v| {
                (
                    v.sr_no,
                    v.station_code.to_owned(),
                    v.arrival,
                    v.departure,
                    v.halt_time_sec,
                    v.platform,
                    v.day_count,
                    v.distance_km,
                    v.speed_kmph,
                    v.boarding_disabled,
                )
            })
            .multiunzip();

        let mm_with_trx = mm.new_with_txn();
        mm_with_trx.dbx().begin_txn().await?;

        let train_serial_id = sqlx::query!(
            "select serial_id from train where number ilike $1::text limit 1;",
            train_number
        )
        .fetch_one(mm_with_trx.dbx().db())
        .await
        .map_err(dbx::Error::from)?
        .serial_id;

        let station_serial_ids: Vec<i32> =
            StationBmc::get_many_by_code_short(&mm_with_trx, station_code_vec)
                .await?
                .into_iter()
                .map(|v| v.serial_id)
                .collect();

        let _ = sqlx::query!(
            "insert into schedule (train_serial_id, sr_no, station_serial_id,
            arrival, departure, halt_time_sec, platform, day_count, distance_km,
            speed_kmph, boarding_disabled)
            select $1::int, sr_no, station_serial_id, arrival, departure,
                halt_time_sec, platform, day_count, distance_km, speed_kmph,
                boarding_disabled
            from unnest(
                $2::numeric[],
                $3::int[],
                $4::time[],
                $5::time[],
                $6::int[],
                $7::text[],
                $8::smallint[],
                $9::real[],
                $10::real[],
                $11::boolean[]
            ) as t(sr_no, station_serial_id, arrival, departure, halt_time_sec,
            platform, day_count, distance_km, speed_kmph, boarding_disabled);",
            train_serial_id,
            &sr_no_vec,
            &station_serial_ids,
            &arrival_vec,
            &departure_vec,
            &halt_time_sec_vec,
            &platform_vec as &[Option<&str>],
            &day_count_vec,
            &distance_km_vec,
            &speed_kmph_vec,
            &boarding_disabled_vec,
        )
        .fetch_one(mm_with_trx.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm_with_trx.dbx().commit_txn().await?;

        let schedule =
            Self::get_by_train_serial_id(mm, train_serial_id).await?;

        Ok(schedule)
    }

    pub(crate) async fn get_by_train_serial_id(
        mm: &ModelManager,
        train_serial_id: i32,
    ) -> Result<Vec<Schedule>> {
        let schedule_raw = sqlx::query_as!(
            ScheduleRaw,
            "select s.serial_id,s.sr_no, st.serial_id as station_serial_id,
                st.code, st.name, stt.typ as station_type, st.number_of_platform,
                s.arrival, s.departure, s.halt_time_sec, s.platform, s.day_count,
                s.distance_km, s.speed_kmph, s.boarding_disabled
            from schedule s
            inner join station st on st.serial_id = s.station_serial_id
            inner join station_type stt on stt.serial_id = st.station_type_serial_id
            where
                s.train_serial_id = $1
             ",
             train_serial_id
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(schedule_raw
            .into_iter()
            .map(Into::<Schedule>::into)
            .collect())
    }

    pub async fn get_by_train_number(
        mm: &ModelManager,
        train_number: &str,
    ) -> Result<Vec<Schedule>> {
        let schedule_raw = sqlx::query_as!(
            ScheduleRaw,
            "select s.serial_id,s.sr_no, st.serial_id as station_serial_id,
                st.code, st.name, stt.typ as station_type, st.number_of_platform,
                s.arrival, s.departure, s.halt_time_sec, s.platform, s.day_count,
                s.distance_km, s.speed_kmph, s.boarding_disabled
            from schedule s
            inner join station st on st.serial_id = s.station_serial_id
            inner join station_type stt on stt.serial_id = st.station_type_serial_id
            where
             s.train_serial_id = (select serial_id from train where number ilike $1 limit 1)
             ",
             train_number
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        Ok(schedule_raw
            .into_iter()
            .map(Into::<Schedule>::into)
            .collect())
    }
}
