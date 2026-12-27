/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::fmt::{self, Display};

use chrono::{Datelike, Local, Month, NaiveDate, NaiveTime, Weekday};
use serde::{Deserialize, Serialize};

use crate::dataset::Tag;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Rule {
    pub name: String,
    pub weight: u32,
    pub level: u8,
    pub transparent: bool,
    pub tags: Vec<Tag>,
    pub condition: Condition,
}

impl Rule {
    pub fn is_true(&self, applied_marks: &[String]) -> bool {
        self.condition.is_true(applied_marks)
    }

    pub fn load(&self) -> (Vec<Tag>, u32, u8) {
        (self.tags.clone(), self.weight, self.level)
    }

    pub const fn new(
        name: String,
        weight: u32,
        level: u8,
        transparent: bool,
        tags: Vec<Tag>,
        condition: Condition,
    ) -> Self {
        Self {
            name,
            weight,
            level,
            transparent,
            tags,
            condition,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum Condition {
    Never,
    Always,
    Time(Time),
    Mark(String),
    Script(ConditionScript),
}

impl Condition {
    fn is_true(&self, applied_marks: &[String]) -> bool {
        match self {
            Condition::Never => false,
            Condition::Always => true,
            Condition::Time(time) => time.is_true(),
            Condition::Mark(mark) => applied_marks.contains(mark),
            Condition::Script(_script) => {
                eprintln!("Not implemented!");
                false
            }
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Condition::Never => write!(f, "Never"),
            Condition::Always => write!(f, "Always"),
            Condition::Time(time) => write!(f, "{time}"),
            Condition::Mark(mark) => write!(f, "{mark}"),
            Condition::Script(_) => write!(f, "Script"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum Time {
    #[allow(unused)]
    Daytime,
    Daily {
        timerange: TimeRange,
    },
    Weekday {
        days: Vec<Weekday>,
        timerange: TimeRange,
    },
    Month {
        months: Vec<Month>,
        timerange: TimeRange,
    },
    Date {
        date: NaiveDate,
        timerange: TimeRange,
    },
}

impl Time {
    fn is_true(&self) -> bool {
        let now = Local::now();
        match self {
            Time::Daytime => {
                eprintln!("Not implemented!");
                false
            }
            Time::Daily { timerange } => timerange.is_true(),
            Time::Weekday { days, timerange } if days.contains(&now.weekday()) => {
                timerange.is_true()
            }
            Time::Month { months, timerange }
                if months.contains(&Month::try_from(now.month() as u8).unwrap()) =>
            {
                timerange.is_true()
            }
            Time::Date { date, timerange }
                if date.month().eq(&now.month()) && date.day().eq(&now.day()) =>
            {
                timerange.is_true()
            }
            _ => false,
        }
    }
}

impl Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Time::Daytime => write!(f, "At daytime. How did you get here?"),
            Time::Daily { timerange } => write!(f, "{timerange}"),
            Time::Weekday { days, timerange } => {
                write!(
                    f,
                    "on {} at {timerange}",
                    days.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<String>>()
                        .join(", ")
                )
            }
            Time::Month { months, timerange } => {
                write!(
                    f,
                    "in {} at {timerange}",
                    months
                        .iter()
                        .map(Month::name)
                        .collect::<Vec<&str>>()
                        .join(", ")
                )
            }
            Time::Date { date, timerange } => write!(f, "on {date} at {timerange}"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct TimeRange {
    start: NaiveTime,
    end: NaiveTime,
}

impl TimeRange {
    fn is_true(&self) -> bool {
        let now = Local::now().naive_local().time();
        if self.end.gt(&self.start) {
            self.start.le(&now) && self.end.ge(&now)
        } else {
            !(self.end.le(&now) && self.start.ge(&now))
        }
    }

    pub fn new(start: (u8, u8, u8), end: (u8, u8, u8)) -> Self {
        Self {
            start: NaiveTime::from_hms_opt(
                (start.0 % 23).into(),
                (start.1 % 59).into(),
                (start.2 % 59).into(),
            )
            .unwrap(),
            end: NaiveTime::from_hms_opt(
                (end.0 % 23).into(),
                (end.1 % 59).into(),
                (end.2 % 59).into(),
            )
            .unwrap(),
        }
    }
}

impl Display for TimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.start, self.end)
    }
}

#[allow(unused)]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
enum Daytime {
    Night,
    Day,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct ConditionScript {
    script: String,
    script_answer: ScriptAnswer,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
enum ScriptAnswer {
    ExitCode(u8),
    StdOut(String),
}
