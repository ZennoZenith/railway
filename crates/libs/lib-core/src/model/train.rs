use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use lib_utils::time::TimeRfc3339;
use serde::{Deserialize, Serialize};

mod error {
    use crate::model::{
        station,
        store::dbx::{self, UniqueViolation},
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

        ReturnedStationLenNotTwo,

        ReturnedToFromStationNotFound,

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
use time::Time;

use crate::{
    helpers::{DbOption, DbOptionResolve, Limit, RunningDays},
    model::{
        ModelManager,
        station::{Station, StationBmc},
        store::dbx,
    },
};

#[derive(
    Clone,
    Debug,
    Default,
    Deserialize,
    Serialize,
    strum_macros::IntoStaticStr,
    strum_macros::Display,
    strum_macros::EnumString,
    PartialEq,
    Eq,
)]
#[strum(ascii_case_insensitive)]
#[non_exhaustive]
pub enum TrainType {
    #[default]
    UKN,
    EXP,
    ANT,
    DEMU,
    DRNT,
    GR,
    HMS,
    JSHTB,
    MEMU,
    OTHER,
    PASS,
    RAJ,
    SF,
    SHTB,
    SKR,
    SVD,
    T18,
    TJS,
    TOY,
}

impl TrainType {
    pub fn name(&self) -> &'static str {
        match self {
            TrainType::EXP => "Mail/Express",
            TrainType::ANT => "Antyodaya",
            TrainType::DEMU => "DEMU",
            TrainType::DRNT => "Duronto",
            TrainType::GR => "Garib Rath",
            TrainType::HMS => "Humsafar",
            TrainType::JSHTB => "Jan Shatabdi",
            TrainType::MEMU => "MEMU",
            TrainType::OTHER => "Others",
            TrainType::PASS => "Passenger",
            TrainType::RAJ => "Rajdhani",
            TrainType::SF => "SuperFast",
            TrainType::SHTB => "Shatabdi",
            TrainType::SKR => "Sampark Kranti",
            TrainType::SVD => "Suvidha",
            TrainType::T18 => "Vande Bharat",
            TrainType::TJS => "Tejas",
            TrainType::TOY => "Hill Train",
            TrainType::UKN => "Unknown",
        }
    }

    pub fn code(&self) -> &'static str {
        self.into()
    }
}

impl From<String> for TrainType {
    fn from(value: String) -> Self {
        Self::from_str(&value).unwrap_or_default()
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for TrainType
where
    // we want to delegate some of the work to string decoding so let's make sure strings
    // are supported by the database
    &'r str: sqlx::Decode<'r, sqlx::Postgres>,
{
    fn decode(
        value: <sqlx::Postgres as sqlx::Database>::ValueRef<'r>,
    ) -> std::result::Result<
        TrainType,
        Box<dyn std::error::Error + 'static + Send + Sync>,
    > {
        // the interface of ValueRef is largely unstable at the moment
        // so this is not directly implementable

        // however, you can delegate to a type that matches the format of the type you want
        // to decode (such as a UTF-8 string)

        let value = <&str as sqlx::Decode<sqlx::Postgres>>::decode(value)?;

        // now you can parse this into your type (assuming there is a `FromStr`)

        Ok(match TrainType::from_str(value) {
            Ok(v) => v,
            Err(_) => {
                tracing::warn!("Invalid train type: {value}");
                Self::default()
            }
        })
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for TrainType {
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
impl rand::distr::Distribution<TrainType> for rand::distr::StandardUniform {
    fn sample<R: rand::Rng + ?Sized>(&self, rng: &mut R) -> TrainType {
        match rng.random_range(0..=18) {
            0 => TrainType::EXP,
            1 => TrainType::ANT,
            2 => TrainType::DEMU,
            3 => TrainType::DRNT,
            4 => TrainType::GR,
            5 => TrainType::HMS,
            6 => TrainType::JSHTB,
            7 => TrainType::MEMU,
            8 => TrainType::OTHER,
            9 => TrainType::PASS,
            10 => TrainType::RAJ,
            11 => TrainType::SF,
            12 => TrainType::SHTB,
            13 => TrainType::SKR,
            14 => TrainType::SVD,
            15 => TrainType::T18,
            16 => TrainType::TJS,
            17 => TrainType::TOY,
            18 => TrainType::UKN,
            _ => unreachable!(),
        }
    }
}

#[derive(sqlx::FromRow, Debug, Clone)]
struct TrainRaw {
    serial_id: i32,
    number: String,
    name: String,
    full_name: Option<String>,
    runs_on: RunningDays,
    classes: Option<String>,
    pantry: bool,
    train_type_code: TrainType,
    return_number: Option<String>,
    station_from_serial_id: i32,
    station_to_serial_id: i32,
    departure: Time,
    arrival: Time,
    duration_sec: i32,
    distance_km: f32,
    avg_speed_kmph: f32,
    number_of_stop: i16,
    active: bool,
    mtime: TimeRfc3339,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Train {
    pub(crate) serial_id: i32,
    pub(crate) number: String,
    pub(crate) name: String,
    full_name: Option<String>,
    pub(crate) runs_on: RunningDays,
    classes: Option<String>,
    pantry: bool,
    pub(crate) train_type_code: TrainType,
    return_number: Option<String>,
    station_from: Station,
    station_to: Station,
    departure: Time,
    arrival: Time,
    pub(crate) duration_sec: i32,
    distance_km: f32,
    avg_speed_kmph: f32,
    number_of_stop: i16,
    active: bool,
    mtime: TimeRfc3339,
}

impl Train {
    fn from_train_raw(
        train_raw: TrainRaw,
        station_from: Station,
        station_to: Station,
    ) -> Self {
        Self {
            serial_id: train_raw.serial_id,
            number: train_raw.number,
            name: train_raw.name,
            full_name: train_raw.full_name,
            runs_on: train_raw.runs_on,
            classes: train_raw.classes,
            pantry: train_raw.pantry,
            train_type_code: train_raw.train_type_code,
            return_number: train_raw.return_number,
            station_from,
            station_to,
            departure: train_raw.departure,
            arrival: train_raw.arrival,
            duration_sec: train_raw.duration_sec,
            distance_km: train_raw.distance_km,
            avg_speed_kmph: train_raw.avg_speed_kmph,
            number_of_stop: train_raw.number_of_stop,
            active: train_raw.active,
            mtime: train_raw.mtime,
        }
    }
}

#[derive(sqlx::FromRow, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainShort {
    serial_id: i32,
    number: String,
    name: String,
    train_type_code: TrainType,
    active: bool,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainForCreate<'a> {
    pub(crate) number: &'a str,
    pub(crate) name: &'a str,
    pub(crate) full_name: Option<&'a str>,
    pub(crate) runs_on: RunningDays,
    pub(crate) classes: Option<&'a str>,
    pub(crate) pantry: bool,
    pub(crate) train_type: TrainType,
    pub(crate) return_number: Option<&'a str>,
    pub(crate) station_from_code: &'a str,
    pub(crate) station_to_code: &'a str,
    pub(crate) departure: Time,
    pub(crate) arrival: Time,
    pub(crate) duration_sec: i32,
    pub(crate) distance_km: f32,
    pub(crate) avg_speed_kmph: f32,
    pub(crate) number_of_stop: i16,
    pub(crate) active: bool,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrainForUpdate<'a> {
    pub(crate) number: Option<&'a str>,
    pub(crate) name: Option<&'a str>,
    pub(crate) full_name: Option<DbOption<&'a str>>,
    pub(crate) runs_on: Option<RunningDays>,
    pub(crate) classes: Option<DbOption<&'a str>>,
    pub(crate) pantry: Option<bool>,
    pub(crate) train_type_code: Option<TrainType>,
    pub(crate) return_number: Option<DbOption<&'a str>>,
    pub(crate) station_from_code: Option<&'a str>,
    pub(crate) station_to_code: Option<&'a str>,
    pub(crate) departure: Option<Time>,
    pub(crate) arrival: Option<Time>,
    pub(crate) duration_sec: Option<i32>,
    pub(crate) distance_km: Option<f32>,
    pub(crate) avg_speed_kmph: Option<f32>,
    pub(crate) number_of_stop: Option<i16>,
    pub(crate) active: Option<bool>,
}

pub struct TrainBmc;

impl TrainBmc {
    pub async fn create(
        mm: &ModelManager,
        train_c: TrainForCreate<'_>,
    ) -> Result<Train> {
        let TrainForCreate {
            number,
            name,
            full_name,
            runs_on,
            classes,
            pantry,
            train_type,
            return_number,
            station_from_code,
            station_to_code,
            departure,
            arrival,
            duration_sec,
            distance_km,
            avg_speed_kmph,
            number_of_stop,
            active,
        } = train_c;
        let train_type = Into::<&'static str>::into(train_type).to_lowercase();

        let mm_with_trx = mm.new_with_txn();
        mm_with_trx.dbx().begin_txn().await?;

        let train_serial_id = sqlx::query!(
            "insert into train (number, name, full_name, runs_on, classes,
                pantry, return_number, departure, arrival, duration_sec,
                distance_km, avg_speed_kmph, number_of_stop,
                active, train_type_serial_id, station_from_serial_id,
                station_to_serial_id)
                values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                    (select serial_id from train_type tt where tt.code = $15 limit 1),
                    (select serial_id from station s1 where s1.code = $16 limit 1),
                    (select serial_id from station s2 where s2.code = $17 limit 1)
                ) returning serial_id;",
            number,
            name,
            full_name,
            runs_on.to_bit_vec(),
            classes,
            pantry,
            return_number,
            departure,
            arrival,
            duration_sec,
            distance_km,
            avg_speed_kmph,
            number_of_stop,
            active,
            train_type,
            station_from_code,
            station_to_code,
        )
        .fetch_one(mm_with_trx.dbx().db())
        .await
        .map_err(dbx::Error::from)?.serial_id;

        mm_with_trx.dbx().commit_txn().await?;

        let train = Self::get_by_serial_id(mm, train_serial_id).await?;

        Ok(train)
    }

    pub(crate) async fn get_serial_id_from_number(
        mm: &ModelManager,
        train_number: &str,
    ) -> Result<i32> {
        let train_serial_id = sqlx::query!(
            "select serial_id from train where number ilike $1::text limit 1;",
            train_number
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?
        .serial_id;

        Ok(train_serial_id)
    }

    async fn get_from_to_station(
        mm: &ModelManager,
        station_from_serial_id: i32,
        station_to_serial_id: i32,
    ) -> Result<(Station, Station)> {
        let stations = StationBmc::get_many_by_serial_id(
            mm,
            &[station_from_serial_id, station_to_serial_id],
        )
        .await?;

        if stations.len() != 2 {
            return Err(Error::ReturnedStationLenNotTwo);
        }

        let station_from = stations
            .iter()
            .find(|v| v.serial_id == station_from_serial_id)
            .ok_or(Error::ReturnedToFromStationNotFound)?
            .to_owned();

        let station_to = stations
            .iter()
            .find(|v| v.serial_id == station_to_serial_id)
            .ok_or(Error::ReturnedToFromStationNotFound)?
            .to_owned();

        Ok((station_from, station_to))
    }

    pub(crate) async fn get_by_serial_id(
        mm: &ModelManager,
        serial_id: i32,
    ) -> Result<Train> {
        let train_raw = sqlx::query_as!(
            TrainRaw,
            "select t.serial_id, t.number, t.name, t.full_name,
                t.runs_on, t.classes, t.pantry, tt.code as train_type_code, t.return_number,
                t.station_from_serial_id, t.station_to_serial_id,
                t.departure, t.arrival, t.duration_sec,
                t.distance_km, t.avg_speed_kmph, t.number_of_stop,
                t.active, t.mtime
             from train t
             inner join train_type tt on tt.serial_id = t.train_type_serial_id
             where
                 t.serial_id = $1
             limit 1;",
             serial_id
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        let (station_from, station_to) = Self::get_from_to_station(
            mm,
            train_raw.station_from_serial_id,
            train_raw.station_to_serial_id,
        )
        .await?;

        Ok(Train::from_train_raw(train_raw, station_from, station_to))
    }

    pub async fn get_by_train_number(
        mm: &ModelManager,
        train_number: &str,
    ) -> Result<Train> {
        let train_raw = sqlx::query_as!(
            TrainRaw,
            "select t.serial_id, t.number, t.name, t.full_name,
                t.runs_on, t.classes, t.pantry, tt.code as train_type_code, t.return_number,
                t.station_from_serial_id, t.station_to_serial_id,
                t.departure, t.arrival, t.duration_sec,
                t.distance_km, t.avg_speed_kmph, t.number_of_stop,
                t.active, t.mtime
             from train t
             inner join train_type tt on tt.serial_id = t.train_type_serial_id
             where
                 t.number = $1
             limit 1;",
             train_number
        )
        .fetch_one(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        let (station_from, station_to) = Self::get_from_to_station(
            mm,
            train_raw.station_from_serial_id,
            train_raw.station_to_serial_id,
        )
        .await?;

        Ok(Train::from_train_raw(train_raw, station_from, station_to))
    }

    async fn station_id_station_map(
        mm: &ModelManager,
        serial_ids: &[i32],
    ) -> Result<HashMap<i32, Station>> {
        Ok(StationBmc::get_many_by_serial_id(mm, serial_ids)
            .await?
            .into_iter()
            .map(|v| (v.serial_id, v))
            .collect())
    }

    pub async fn get_many_by_serial_id(
        mm: &ModelManager,
        serial_ids: &[i32],
        all_trains: bool,
    ) -> Result<Vec<Train>> {
        let is_active = match all_trains {
            true => (true, false),
            false => (true, true),
        };

        let train_raws = sqlx::query_as!(
            TrainRaw,
            "select t.serial_id, t.number, t.name, t.full_name,
                t.runs_on, t.classes, t.pantry, tt.code as train_type_code, t.return_number,
                t.station_from_serial_id, t.station_to_serial_id,
                t.departure, t.arrival, t.duration_sec,
                t.distance_km, t.avg_speed_kmph, t.number_of_stop,
                t.active, t.mtime
             from train t
             inner join train_type tt on tt.serial_id = t.train_type_serial_id
             where t.serial_id in (select unnest($1::int[])) and t.active in ($2, $3);",
             serial_ids,
             is_active.0,
             is_active.1,
        )
        .fetch_all(mm.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        let station_ids: Vec<i32> = train_raws
            .iter()
            .flat_map(|v| [v.station_from_serial_id, v.station_to_serial_id])
            .collect::<HashSet<i32>>()
            .into_iter()
            .collect();

        let station_id_station_map =
            Self::station_id_station_map(mm, &station_ids).await?;

        let trains = train_raws
            .into_iter()
            .map(|v| {
                let station_from =
                    station_id_station_map.get(&v.station_from_serial_id);
                let station_to =
                    station_id_station_map.get(&v.station_to_serial_id);

                match (station_from, station_to) {
                    (Some(a), Some(b)) => Ok((v, a, b)),
                    _ => Err(Error::ReturnedToFromStationNotFound),
                }
            })
            .collect::<Result<Vec<(TrainRaw, &Station, &Station)>>>()?
            .into_iter()
            .map(|(train_raw, station_from, station_to)| {
                Train::from_train_raw(
                    train_raw,
                    station_from.to_owned(),
                    station_to.to_owned(),
                )
            })
            .collect();

        Ok(trains)
    }

    pub async fn get_like(
        mm: &ModelManager,
        q: &str,
        limit: Limit,
    ) -> Result<Vec<TrainShort>> {
        let query_param = [
            format!("%{q}%"),
            q.to_string(),
            format!("{q}%"),
            format!("%{q}"),
        ];

        let trains = sqlx::query_as!(
            TrainShort,
            "select t.serial_id, t.number, t.name, tt.code as train_type_code, t.active
                from train t
             inner join train_type tt on tt.serial_id = t.train_type_serial_id
                where t.number ilike $1 
                    or t.name ilike $1
                    order by case
                        when t.number ilike $2 then 1
                        when t.number ilike $3 then 2
                        when t.number ilike $4 then 3
                        when t.name ilike $2 then 4
                        when t.name ilike $3 then 5
                        when t.name ilike $4 then 6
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

        Ok(trains)
    }

    pub async fn update(
        mm: &ModelManager,
        train_serial_id: i32,
        train_u: TrainForUpdate<'_>,
    ) -> Result<Train> {
        let mm_with_txn = mm.new_with_txn();
        mm_with_txn.dbx().begin_txn().await?;

        let train =
            Self::get_by_serial_id(&mm_with_txn, train_serial_id).await?;

        let TrainForUpdate {
            number,
            name,
            full_name,
            runs_on,
            classes,
            pantry,
            train_type_code,
            return_number,
            station_from_code,
            station_to_code,
            departure,
            arrival,
            duration_sec,
            distance_km,
            avg_speed_kmph,
            number_of_stop,
            active,
        } = train_u;

        let number = number.unwrap_or(train.number.as_str());
        let name = name.unwrap_or(train.name.as_str());
        let full_name = full_name.resolve_or(train.full_name.as_deref());
        let runs_on = runs_on.unwrap_or(train.runs_on).to_bit_vec();
        let classes = classes.resolve_or(train.classes.as_deref());
        let pantry = pantry.unwrap_or(train.pantry);
        let train_type_code = train_type_code.unwrap_or(train.train_type_code);
        let return_number =
            return_number.resolve_or(train.return_number.as_deref());
        let station_from_code =
            station_from_code.unwrap_or(&train.station_from.code);
        let station_to_code = station_to_code.unwrap_or(&train.station_to.code);
        let departure = departure.unwrap_or(train.departure);
        let arrival = arrival.unwrap_or(train.arrival);
        let duration_sec = duration_sec.unwrap_or(train.duration_sec);
        let distance_km = distance_km.unwrap_or(train.distance_km);
        let avg_speed_kmph = avg_speed_kmph.unwrap_or(train.avg_speed_kmph);
        let number_of_stop = number_of_stop.unwrap_or(train.number_of_stop);
        let active = active.unwrap_or(train.active);

        let train_type_code: &'static str = train_type_code.into();

        sqlx::query!(
            "update train set
                number = $2,
                name = $3,
                full_name = $4,
                runs_on = $5,
                classes = $6,
                pantry = $7,
                return_number = $8,
                departure = $9,
                arrival = $10,
                duration_sec = $11,
                distance_km = $12,
                avg_speed_kmph = $13,
                number_of_stop = $14,
                active = $15,
                station_from_serial_id = (select serial_id from station s1 where s1.code = $16 limit 1),
                station_to_serial_id = (select serial_id from station s2 where s2.code = $17 limit 1),
                train_type_serial_id = (select serial_id from train_type tt where tt.code = $18 limit 1),
                mtime = current_timestamp
            where serial_id = $1;",
            train_serial_id,
            number,
            name,
            full_name,
            runs_on,
            classes,
            pantry,
            return_number,
            departure,
            arrival,
            duration_sec,
            distance_km,
            avg_speed_kmph,
            number_of_stop,
            active,
            station_from_code,
            station_to_code,
            train_type_code,
        )
        .execute(mm_with_txn.dbx().db())
        .await
        .map_err(dbx::Error::from)?;

        mm_with_txn.dbx().commit_txn().await?;

        let train = Self::get_by_serial_id(mm, train_serial_id).await?;

        Ok(train)
    }

    pub async fn delete(mm: &ModelManager, train_serial_id: i32) -> Result<()> {
        let mm = mm.new_with_txn();
        mm.dbx().begin_txn().await?;

        let _pg_query_result = sqlx::query_as!(
            TrainType,
            "delete from train where serial_id = $1;",
            train_serial_id,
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
