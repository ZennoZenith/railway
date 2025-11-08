use bigdecimal::{BigDecimal, FromPrimitive};
use fake::{Fake, faker::address::en};

use crate::model::{
    state::{StateForCreate, StateForUpdate},
    station::StationForCreate,
    station_type::{StationTypeForCreate, StationTypeForUpdate},
    train_type::{TrainTypeCreate, TrainTypeUpdate},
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

pub(crate) struct FakeStationType;

impl FakeStationType {
    pub(crate) fn generate_create<'a>() -> StationTypeForCreate<'a> {
        StationTypeForCreate {
            typ: en::StateAbbr().fake(),
        }
    }

    pub(crate) fn generate_update<'a>() -> StationTypeForUpdate<'a> {
        StationTypeForUpdate {
            typ: en::StateAbbr().fake(),
        }
    }
}

pub(crate) struct FakeTrainType;

impl FakeTrainType {
    pub(crate) fn generate_create<'a>() -> TrainTypeCreate<'a> {
        TrainTypeCreate {
            code: en::CountryCode().fake(),
            name: en::StateName().fake(),
        }
    }

    pub(crate) fn generate_update<'a>(
        code: bool,
        name: bool,
    ) -> TrainTypeUpdate<'a> {
        TrainTypeUpdate {
            code: code.then_some(en::CountryCode().fake()),
            name: name.then_some(en::StateName().fake()),
        }
    }
}

pub(crate) struct FakeStation;

pub(crate) struct FakeStationTestDate<'a> {
    pub(crate) state: StateForCreate<'a>,
    pub(crate) zone: ZoneForCreate<'a>,
    pub(crate) station_type: StationTypeForCreate<'a>,
    pub(crate) station: StationForCreate<'a>,
}

impl FakeStation {
    pub(crate) fn generate_create<'a>() -> FakeStationTestDate<'a> {
        let state = FakeState::generate_create();
        let zone = FakeZone::generate_create();
        let station_type = FakeStationType::generate_create();

        FakeStationTestDate {
            state: state.clone(),
            zone: zone.clone(),
            station_type: station_type.clone(),

            station: StationForCreate {
                code: en::StateAbbr().fake(),
                name: en::StateName().fake(),
                zone_code: zone.code,
                state_name: state.name,
                alternate_name: Some(en::StateName().fake()),
                station_type: station_type.typ,
                number_of_platform: (0..20).fake::<i16>(),
                hindi_name: Some(en::StateName().fake()),
                latitude: BigDecimal::from_u32((0..20).fake::<u32>()),
                longitude: BigDecimal::from_u32((0..20).fake::<u32>()),
            },
        }
    }
}
