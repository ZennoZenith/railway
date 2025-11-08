use bigdecimal::{BigDecimal, FromPrimitive};
use fake::{Fake, faker::address::en};

use crate::model::{
    state::{StateForCreate, StateForUpdate},
    station::StationForCreate,
    zone::{ZoneForCreate, ZoneForUpdate},
};

pub(crate) struct FakeState;

impl FakeState {
    pub(crate) fn generate_create<'a>() -> StateForCreate<'a> {
        StateForCreate {
            name: en::StateName().fake(),
        }
    }

    pub(crate) fn generate_update<'a>() -> StateForUpdate<'a> {
        StateForUpdate {
            name: en::StateName().fake(),
        }
    }
}

pub(crate) struct FakeZone;

impl FakeZone {
    pub(crate) fn generate_create<'a>() -> ZoneForCreate<'a> {
        ZoneForCreate {
            code: en::StateAbbr().fake(),
            name: en::StateName().fake(),
        }
    }

    pub(crate) fn generate_update<'a>(
        code: bool,
        name: bool,
    ) -> ZoneForUpdate<'a> {
        ZoneForUpdate {
            code: code.then_some(en::StateAbbr().fake()),
            name: name.then_some(en::StateName().fake()),
        }
    }
}

pub(crate) struct FakeStation;

pub(crate) struct FakeStationTestDate<'a> {
    pub(crate) state: StateForCreate<'a>,
    pub(crate) zone: ZoneForCreate<'a>,
    pub(crate) station: StationForCreate<'a>,
}

impl FakeStation {
    pub(crate) fn generate_create<'a>() -> FakeStationTestDate<'a> {
        let state = FakeState::generate_create();
        let zone = FakeZone::generate_create();

        FakeStationTestDate {
            state: state.clone(),
            zone: zone.clone(),
            station: StationForCreate {
                code: en::StateAbbr().fake(),
                name: en::StateName().fake(),
                zone_code: zone.code,
                state_name: state.name,
                alternate_name: Some(en::StateName().fake()),
                station_type: rand::random(),
                number_of_platform: (0..20).fake::<i16>(),
                hindi_name: Some(en::StateName().fake()),
                latitude: BigDecimal::from_u32((0..20).fake::<u32>()),
                longitude: BigDecimal::from_u32((0..20).fake::<u32>()),
            },
        }
    }
}
