use std::fmt::{self, Display};

use iced::widget::{Column, checkbox, column, pick_list, row, text_input};
use wallie_lib::dataset::Tag;

use crate::Interaction;

#[derive(Default)]
pub struct RuleEditor {
    name: String,
    weight: String,
    level: String,
    transparent: bool,
    _tags: Vec<Tag>,
    condition: Option<ConditionChoice>,
}

#[allow(unused)]
#[derive(Clone)]
pub enum RuleEditorActions {
    InputName(String),
    InputWeight(String),
    InputLevel(String),
    SetTransparency(bool),
    ChooseCondition(ConditionChoice),
}

#[derive(PartialEq, Clone, Copy)]
pub enum ConditionChoice {
    Always,
    TimeDaily,
    TimeWeekday,
    TimeMonth,
    TimeDate,
}

impl Display for ConditionChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let result = match self {
            ConditionChoice::Always => "Always",
            ConditionChoice::TimeDaily => "Daily",
            ConditionChoice::TimeWeekday => "Weekday",
            ConditionChoice::TimeMonth => "Month",
            ConditionChoice::TimeDate => "Date",
        };
        write!(f, "{}", result)
    }
}

const CONDITION_CHOICES: [ConditionChoice; 5] = [
    ConditionChoice::Always,
    ConditionChoice::TimeDaily,
    ConditionChoice::TimeWeekday,
    ConditionChoice::TimeMonth,
    ConditionChoice::TimeDate,
];

impl RuleEditor {
    pub fn view<'frame>(&self) -> Column<'frame, Interaction> {
        column![
            text_input("Name", &self.name),
            row![
                text_input("Weight", &self.weight),
                text_input("Level", &self.level),
                checkbox(self.transparent).label("Transparent"),
            ],
            pick_list(CONDITION_CHOICES, self.condition, |cond| {
                Interaction::RuleEditor(RuleEditorActions::ChooseCondition(cond))
            }),
        ]
    }

    pub fn update(&mut self, action: RuleEditorActions) {
        match action {
            RuleEditorActions::InputName(name) => self.name = name,
            RuleEditorActions::InputWeight(weight) => self.weight = weight,
            RuleEditorActions::InputLevel(level) => self.level = level,
            RuleEditorActions::SetTransparency(transparency) => self.transparent = transparency,
            RuleEditorActions::ChooseCondition(condition_choice) => {
                self.condition = Some(condition_choice)
            }
        }
    }
}
