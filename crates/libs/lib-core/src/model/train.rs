use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Debug,
    Default,
    Deserialize,
    Serialize,
    strum_macros::IntoStaticStr,
    strum_macros::EnumString,
)]
#[strum(ascii_case_insensitive)]
pub enum TrainType {
    #[default]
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
    UKN,
}

impl std::fmt::Display for TrainType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let t: &'static str = match self {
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
        };

        write!(f, "{}", t)
    }
}
