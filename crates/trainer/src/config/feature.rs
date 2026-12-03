//! 功能开关及对应的全局热键。

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeatureAction {
    InstantWin,
    Invincibility,
    TripleSpeed,
    TimeStop,
    UnlimitedBaths,
    UnlimitedTea,
}

#[derive(Clone, Copy)]
pub enum Hotkey {
    F1,
    F2,
    F3,
    F9,
    F10,
    F11,
}

impl Hotkey {
    pub fn label(self) -> &'static str {
        match self {
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
        }
    }
}

#[derive(Clone, Copy)]
pub struct FeatureDefinition {
    pub action: FeatureAction,
    pub hotkey: Hotkey,
}

pub const FEATURES: &[FeatureDefinition] = &[
    // 顺序决定功能列表和热键注册顺序。
    FeatureDefinition {
        action: FeatureAction::InstantWin,
        hotkey: Hotkey::F1,
    },
    FeatureDefinition {
        action: FeatureAction::Invincibility,
        hotkey: Hotkey::F2,
    },
    FeatureDefinition {
        action: FeatureAction::TripleSpeed,
        hotkey: Hotkey::F3,
    },
    FeatureDefinition {
        action: FeatureAction::TimeStop,
        hotkey: Hotkey::F9,
    },
    FeatureDefinition {
        action: FeatureAction::UnlimitedBaths,
        hotkey: Hotkey::F10,
    },
    FeatureDefinition {
        action: FeatureAction::UnlimitedTea,
        hotkey: Hotkey::F11,
    },
];
