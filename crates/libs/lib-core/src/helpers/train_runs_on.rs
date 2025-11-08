use bit_vec::BitVec;
use serde::{Deserialize, Serialize};
use time::Weekday;

#[derive(
    Deserialize,
    Serialize,
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
)]
#[serde(rename_all = "camelCase")]
pub struct RunningDays {
    sunday: bool,
    monday: bool,
    tueday: bool,
    wednesday: bool,
    thursday: bool,
    friday: bool,
    saturday: bool,
}

impl From<BitVec> for RunningDays {
    fn from(value: BitVec) -> Self {
        // HACK: check indexing
        if value[0] {
            return Self {
                sunday: true,
                monday: true,
                tueday: true,
                wednesday: true,
                thursday: true,
                friday: true,
                saturday: true,
            };
        }
        Self {
            sunday: value[1],
            monday: value[2],
            tueday: value[3],
            wednesday: value[4],
            thursday: value[5],
            friday: value[6],
            saturday: value[7],
        }
    }
}

impl RunningDays {
    pub fn to_bit_vec(&self) -> BitVec {
        let bits = self.to_bits();
        BitVec::from_fn(7, |i| bits[i])
    }

    pub fn to_bits(&self) -> [bool; 7] {
        let mut bits = [false; 7];
        if self.sunday {
            bits[0] = true;
        }
        if self.monday {
            bits[1] = true;
        }
        if self.tueday {
            bits[2] = true;
        }
        if self.wednesday {
            bits[3] = true;
        }
        if self.thursday {
            bits[4] = true;
        }
        if self.friday {
            bits[5] = true;
        }
        if self.saturday {
            bits[6] = true;
        }
        bits
    }

    pub fn from_bits(bits: [bool; 7]) -> Self {
        let mut a: Self = Self::default();
        if bits[0] {
            a.sunday = true;
        }
        if bits[1] {
            a.monday = true;
        }
        if bits[2] {
            a.tueday = true;
        }
        if bits[3] {
            a.wednesday = true;
        }
        if bits[4] {
            a.thursday = true;
        }
        if bits[5] {
            a.friday = true;
        }
        if bits[6] {
            a.saturday = true;
        }
        a
    }

    pub fn add_days(&self, days_count: i16) -> Self {
        let day_count = (days_count % 7) as usize;
        let bits = self.to_bits();
        let mut new_bits = [false; 7];
        let mut i: usize = 0;
        while i < 7 {
            new_bits[(i + day_count) % 7] = bits[i];
            i += 1;
        }
        Self::from_bits(new_bits)
    }

    pub fn runs_on_weekday(&self, day: &Weekday) -> bool {
        match day {
            Weekday::Monday => self.monday,
            Weekday::Tuesday => self.tueday,
            Weekday::Wednesday => self.wednesday,
            Weekday::Thursday => self.thursday,
            Weekday::Friday => self.friday,
            Weekday::Saturday => self.saturday,
            Weekday::Sunday => self.sunday,
        }
    }
}
