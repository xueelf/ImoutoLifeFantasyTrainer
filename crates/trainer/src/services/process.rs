//! 打开游戏进程并读取主模块基址。内存访问者共享同一个进程句柄。

use anyhow::{Context, Result};
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;
use windows::Win32::Foundation::{HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, TH32CS_SNAPMODULE,
    TH32CS_SNAPMODULE32,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_CREATE_THREAD, PROCESS_DUP_HANDLE, PROCESS_QUERY_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
    WaitForSingleObject,
};

#[derive(Clone)]
pub struct GameProcess {
    handle: Arc<OwnedHandle>,
    pub pid: u32,
    pub(super) module_base: u32,
}

impl GameProcess {
    pub fn open(pid: u32) -> Result<Self> {
        let access = PROCESS_CREATE_THREAD
            | PROCESS_VM_OPERATION
            | PROCESS_VM_READ
            | PROCESS_VM_WRITE
            | PROCESS_DUP_HANDLE
            | PROCESS_QUERY_INFORMATION
            | PROCESS_SYNCHRONIZE;

        // SAFETY: OpenProcess 返回一个属于调用方的进程句柄。
        let handle = unsafe { OpenProcess(access, false, pid) }
            .with_context(|| format!("无法打开游戏进程 {pid}"))?;
        // SAFETY: 仅在这里接管一次，OwnedHandle 负责关闭。
        let handle = unsafe { OwnedHandle::from_raw_handle(handle.0) };

        // SAFETY: pid 对应上面打开的进程。
        let snapshot =
            unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) }
                .context("无法创建模块快照")?;
        // SAFETY: 返回的快照句柄归本函数所有。
        let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot.0) };
        let mut entry = MODULEENTRY32W {
            dwSize: size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        // SAFETY: 快照存活，entry.dwSize 已经填好。
        unsafe { Module32FirstW(HANDLE(snapshot.as_raw_handle()), &mut entry) }
            .context("无法读取游戏主模块")?;

        Ok(Self {
            pid,
            handle: Arc::new(handle),
            module_base: entry.modBaseAddr as u32,
        })
    }

    pub fn handle(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }

    pub fn is_alive(&self) -> bool {
        // SAFETY: 进程句柄具有 PROCESS_SYNCHRONIZE 权限，零超时只查询状态。
        unsafe { WaitForSingleObject(self.handle(), 0) == WAIT_TIMEOUT }
    }
}
