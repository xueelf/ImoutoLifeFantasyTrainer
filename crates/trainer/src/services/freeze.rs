//! 后台线程每两毫秒写回冻结值，没有冻结项时阻塞等待。

use anyhow::Result;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};

use crate::config::pointer::{FieldId, weekday_index};
use crate::services::process::GameProcess;

#[derive(Default)]
struct FreezeState {
    values: BTreeMap<u32, i32>,
    stopping: bool,
    error: Option<String>,
}

#[derive(Default)]
struct Worker {
    state: Mutex<FreezeState>,
    wake: Condvar,
}

impl Worker {
    fn lock(&self) -> MutexGuard<'_, FreezeState> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn run(&self, process: GameProcess) {
        let mut state = self.lock();
        while !state.stopping {
            if state.values.is_empty() {
                state = self
                    .wake
                    .wait(state)
                    .unwrap_or_else(|error| error.into_inner());
                continue;
            }

            // SAFETY: 成功提高精度后，在退出这段活跃期时成对还原。
            let timer_active = unsafe { timeBeginPeriod(1) } == 0;
            while !state.stopping && !state.values.is_empty() {
                let result = process.resolve_root().and_then(|root| {
                    state.values.iter().try_for_each(|(&offset, &value)| {
                        process.write_at_root(root, offset, value)
                    })
                });
                if let Err(error) = result {
                    state.values.clear();
                    if process.is_alive() {
                        state.error.get_or_insert_with(|| error.to_string());
                    }
                    break;
                }

                drop(state);
                thread::sleep(Duration::from_millis(2));
                state = self.lock();
            }
            if timer_active {
                // SAFETY: 与本轮成功的 timeBeginPeriod(1) 配对。
                unsafe { timeEndPeriod(1) };
            }
        }
    }
}

pub struct FreezeService {
    process: GameProcess,
    worker: Arc<Worker>,
    thread: Option<JoinHandle<()>>,
}

impl FreezeService {
    pub fn new(process: &GameProcess) -> Self {
        let worker = Arc::new(Worker::default());
        let thread = {
            let worker = Arc::clone(&worker);
            let process = process.clone();
            thread::spawn(move || worker.run(process))
        };
        Self {
            process: process.clone(),
            worker,
            thread: Some(thread),
        }
    }

    pub fn set_lock(&self, offset: u32, value: i32, enabled: bool) -> Result<()> {
        let mut state = self.worker.lock();
        if enabled {
            let root = self.process.resolve_root()?;
            self.process.write_at_root(root, offset, value)?;
            state.values.insert(offset, value);
            self.worker.wake.notify_one();
        } else {
            state.values.remove(&offset);
        }
        Ok(())
    }

    pub fn set_time_lock(&self, enabled: bool) -> Result<()> {
        const FIELDS: [FieldId; 4] = [
            FieldId::TimeDay,
            FieldId::TimeHour,
            FieldId::TimeMinute,
            FieldId::TimeWeek,
        ];
        let mut state = self.worker.lock();
        if enabled {
            // 从同一快照取得四项时间。读取失败时保留原有冻结状态。
            let root = self.process.resolve_root()?;
            let snapshot = self.process.read_menu_values_at(root)?;
            let entries = FIELDS.map(|field| (field.offset(), snapshot.get(field)));
            for (offset, value) in entries {
                self.process.write_at_root(root, offset, value)?;
            }
            state.values.extend(entries);
            self.worker.wake.notify_one();
        } else {
            for field in FIELDS {
                state.values.remove(&field.offset());
            }
        }
        Ok(())
    }

    pub fn write_value(&self, field: FieldId, value: i32) -> Result<Option<i32>> {
        let mut state = self.worker.lock();
        let root = self.process.resolve_root()?;
        let mut write = |field: FieldId, value| -> Result<()> {
            let offset = field.offset();
            self.process.write_at_root(root, offset, value)?;
            if let Some(locked) = state.values.get_mut(&offset) {
                *locked = value;
            }
            Ok(())
        };
        write(field, value)?;
        let week = (field == FieldId::TimeDay).then(|| weekday_index(value));
        if let Some(week) = week {
            write(FieldId::TimeWeek, week)?;
        }
        Ok(week)
    }

    pub fn unlock_all(&self) {
        self.worker.lock().values.clear();
    }

    pub fn take_error(&self) -> Option<String> {
        let mut state = self.worker.lock();
        let error = state.error.take()?;
        // 同时取消错误发生后、本帧显示错误前新开启的冻结项，与界面同步。
        state.values.clear();
        Some(error)
    }
}

impl Drop for FreezeService {
    fn drop(&mut self) {
        // 退出标志与 wait 使用同一把锁，避免通知发生在检查条件与休眠之间。
        self.worker.lock().stopping = true;
        self.worker.wake.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
