//! 一次游戏会话：把内存读写、冻结和变速服务串在一起。

use anyhow::{Result, bail};

use crate::config::feature::FeatureAction;
use crate::config::pointer::{
    BATTLE_SCORE_OFFSET, BATTLE_WINNER_OFFSET, FieldId, HAD_TEA_OFFSET, TOOK_BATH_OFFSET,
};
use crate::services::freeze::FreezeService;
use crate::services::process::GameProcess;
use crate::services::speedhack::SpeedhackService;

pub struct GameSession {
    speedhack: SpeedhackService,
    freeze: FreezeService,
    pub process: GameProcess,
    shutdown_done: bool,
}

impl GameSession {
    /// process 必须已经通过 probe 的代码特征和字段检查。
    pub fn new(process: GameProcess, speedhack_unknown: bool) -> Self {
        let freeze = FreezeService::new(&process);
        let speedhack = SpeedhackService::new(&process, speedhack_unknown);

        Self {
            speedhack,
            freeze,
            process,
            shutdown_done: false,
        }
    }

    pub fn speedhack_unknown(&self) -> bool {
        self.speedhack.state_unknown()
    }

    pub fn take_freeze_error(&self) -> Option<String> {
        self.freeze.take_error()
    }

    pub fn write_field(&self, field: FieldId, value: i32) -> Result<Option<i32>> {
        let (min, max) = field.bounds();
        if !(min..=max).contains(&value) {
            bail!("数值超出范围：{min}..={max}");
        }
        self.freeze.write_value(field, value)
    }

    pub fn shutdown(&mut self) -> Result<()> {
        // 先停止冻结，避免 speedhack 远程调用超时期间继续写内存。
        self.freeze.unlock_all();
        self.shutdown_done = true;
        self.speedhack.disable()
    }

    pub fn set_feature(&mut self, action: FeatureAction, enabled: bool) -> Result<()> {
        let (offset, value) = match action {
            FeatureAction::InstantWin => (BATTLE_WINNER_OFFSET, 1),
            FeatureAction::Invincibility => (BATTLE_SCORE_OFFSET, 114_514),
            FeatureAction::UnlimitedBaths => (TOOK_BATH_OFFSET, 0),
            FeatureAction::UnlimitedTea => (HAD_TEA_OFFSET, 0),
            FeatureAction::TimeStop => return self.freeze.set_time_lock(enabled),
            FeatureAction::TripleSpeed => {
                return if enabled {
                    self.speedhack.enable()
                } else {
                    self.speedhack.disable()
                };
            }
        };
        self.freeze.set_lock(offset, value, enabled)
    }
}

impl Drop for GameSession {
    fn drop(&mut self) {
        if !self.shutdown_done {
            let _ = self.shutdown();
        }
    }
}
