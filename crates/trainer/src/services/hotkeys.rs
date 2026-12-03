//! 全局热键注册与事件轮询。

use anyhow::{Context, Result};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::collections::HashMap;

use crate::config::feature::{FEATURES, FeatureAction};

pub struct HotkeyService {
    manager: GlobalHotKeyManager,
    actions: HashMap<u32, FeatureAction>,
}

impl HotkeyService {
    pub fn register() -> Result<(Self, Vec<String>)> {
        let mut service = Self {
            manager: GlobalHotKeyManager::new().context("无法创建全局热键管理器")?,
            actions: HashMap::new(),
        };
        let mut failed = Vec::new();

        for feature in FEATURES {
            let hotkey = HotKey::new(None, feature.hotkey);
            // 被其他程序占用的热键只记录下来，由启动流程提示用户。
            match service.manager.register(hotkey) {
                Ok(()) => {
                    service.actions.insert(hotkey.id(), feature.action);
                }
                Err(global_hotkey::Error::AlreadyRegistered(_)) => {
                    failed.push(feature.hotkey.to_string())
                }
                Err(error) => return Err(error.into()),
            }
        }

        Ok((service, failed))
    }

    pub fn poll(&self) -> Vec<FeatureAction> {
        let receiver = GlobalHotKeyEvent::receiver();
        let mut pressed = Vec::new();

        // 每次轮询清空事件队列，只处理按下状态。
        while let Ok(event) = receiver.try_recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }
            if let Some(action) = self.actions.get(&event.id) {
                pressed.push(*action);
            }
        }

        pressed
    }
}
