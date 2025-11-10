use serde::Serialize;
use time::Time;

pub use error::{Error, Result};

use crate::{
    helpers::{DateString, RunningDays},
    model::{
        ModelManager,
        schedule::{Schedule, ScheduleBmc},
        station::{Station, StationBmc},
        train::{self, Train, TrainBmc},
    },
};

mod error {
    use crate::model::{
        schedule, station,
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

        StationError(#[from] station::Error),
        TrainError(#[from] train::Error),
        ScheduleError(#[from] schedule::Error),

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

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrainsBtwStations {
    stations: Vec<Station>,
    date: DateString,
    trains_on_date: Vec<Train>,
    trains_on_alternate_date: Option<Vec<Train>>,
}

pub struct TrainBtwStationBmc;

impl TrainBtwStationBmc {
    // TODO: OPTIMIZE: replace use of unwrap with better error
    async fn construct_return_data(
        station_from: Station,
        station_to: Station,
        schedule_rows: Vec<Schedule>,
        trains: Vec<Train>,
        date: DateString,
        flexible: bool,
    ) -> TrainsBtwStations {
        let mut trains_btw_s = TrainsBtwStations {
            stations: Vec::new(),
            date,
            trains_on_date: Vec::new(),
            trains_on_alternate_date: None,
        };

        let mut trains_on_alternate_date: Vec<Train> = Vec::new();

        trains_btw_s.stations.push(station_from.clone());
        trains_btw_s.stations.push(station_to.clone());

        trains.into_iter().for_each(|mut train| {
            let i = schedule_rows
                .iter()
                .position(|x| {
                    train.serial_id == x.train_serial_id
                        && x.station.serial_id == station_from.serial_id
                })
                .unwrap();

            let schedule_station_from = schedule_rows[i].clone();

            let i = schedule_rows
                .iter()
                .position(|x| {
                    train.serial_id == x.train_serial_id
                        && x.station.serial_id == station_to.serial_id
                })
                .unwrap();
            let schedule_station_to = schedule_rows[i].clone();

            let distance_km = schedule_station_to.distance_km
                - schedule_station_from.distance_km;

            if distance_km <= 0.0 {
                return;
            }

            let number_of_days =
                schedule_station_to.day_count - schedule_station_from.day_count;
            let duration_sec = calculate_duration(
                schedule_station_to.arrival,
                schedule_station_from.departure,
                number_of_days as u16,
            );

            train.duration_sec = duration_sec as i32;

            let train_running_day =
                train.runs_on.add_days(schedule_station_from.day_count - 1);

            if does_train_run_on_date(&date, &train_running_day) {
                trains_btw_s.trains_on_date.push(train);
                return;
            }

            if !flexible {
                return;
            }

            trains_on_alternate_date.push(train)
        });

        trains_btw_s
    }

    pub async fn get(
        mm: &ModelManager,
        station_from_code: &str,
        station_to_code: &str,
        date: DateString,
        all_trains: bool,
        flexible: bool,
    ) -> Result<TrainsBtwStations> {
        let stations = StationBmc::get_many_by_code(
            mm,
            [station_from_code.to_owned(), station_to_code.to_owned()].to_vec(),
        )
        .await?;

        if stations.len() != 2 {
            return Err(train::Error::ReturnedStationLenNotTwo.into());
        }

        let station_from = stations
            .iter()
            .find(|v| v.code == station_from_code)
            .ok_or(train::Error::ReturnedToFromStationNotFound)?
            .to_owned();

        let station_to = stations
            .iter()
            .find(|v| v.code == station_to_code)
            .ok_or(train::Error::ReturnedToFromStationNotFound)?
            .to_owned();

        let schedule_rows = ScheduleBmc::get_two_schedule_row(
            mm,
            station_from.serial_id,
            station_to.serial_id,
        )
        .await?;

        let train_serial_ids: Vec<i32> =
            schedule_rows.iter().map(|x| x.train_serial_id).collect();

        let trains =
            TrainBmc::get_many_by_serial_id(mm, &train_serial_ids, all_trains)
                .await?;

        Ok(Self::construct_return_data(
            station_from,
            station_to,
            schedule_rows,
            trains,
            date,
            flexible,
        )
        .await)
    }
}

const NUMBER_OF_SECONDS_IN_A_DAY: u32 = 24 * 60 * 60;
fn calculate_duration(
    final_time: Time,
    initial_time: Time,
    number_of_days: u16,
) -> i64 {
    let station_to_time: i64 =
        Time::MIDNIGHT.duration_until(final_time).whole_seconds()
            + (number_of_days as i64 * NUMBER_OF_SECONDS_IN_A_DAY as i64);
    let station_from_time =
        Time::MIDNIGHT.duration_until(initial_time).whole_seconds();

    station_to_time - station_from_time
}

fn does_train_run_on_date(
    date: &DateString,
    train_running_days: &RunningDays,
) -> bool {
    let day = date.inner().weekday();
    train_running_days.runs_on_weekday(&day)
}

#[cfg(test)]
mod tests {
    use time::macros::format_description;

    use super::*;

    #[test]
    fn duration_calculation() {
        let my_format = format_description!("[hour]:[minute]:[second]");

        let result = calculate_duration(
            Time::parse("12:12:30", my_format).unwrap(),
            Time::parse("11:12:30", my_format).unwrap(),
            0,
        );
        assert_eq!(result, 3600);

        let result = calculate_duration(
            Time::parse("11:12:30", my_format).unwrap(),
            Time::parse("12:12:30", my_format).unwrap(),
            1,
        );
        assert_eq!(result, (NUMBER_OF_SECONDS_IN_A_DAY - 3600) as i64);

        let result = calculate_duration(
            Time::parse("11:12:30", my_format).unwrap(),
            Time::parse("12:12:30", my_format).unwrap(),
            2,
        );
        assert_eq!(result, (2 * NUMBER_OF_SECONDS_IN_A_DAY - 3600) as i64);
    }
}
