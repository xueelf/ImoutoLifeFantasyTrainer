//! 功能开关及对应的全局热键。

use global_hotkey::hotkey::Code;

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
pub struct FeatureDefinition {
    pub action: FeatureAction,
    pub hotkey: Code,
}

pub const FEATURES: &[FeatureDefinition] = &[
    // 顺序决定功能列表和热键注册顺序。
    FeatureDefinition {
        action: FeatureAction::InstantWin,
        hotkey: Code::F1,
    },
    FeatureDefinition {
        action: FeatureAction::Invincibility,
        hotkey: Code::F2,
    },
    FeatureDefinition {
        action: FeatureAction::TripleSpeed,
        hotkey: Code::F3,
    },
    FeatureDefinition {
        action: FeatureAction::TimeStop,
        hotkey: Code::F9,
    },
    FeatureDefinition {
        action: FeatureAction::UnlimitedBaths,
        hotkey: Code::F10,
    },
    FeatureDefinition {
        action: FeatureAction::UnlimitedTea,
        hotkey: Code::F11,
    },
];
