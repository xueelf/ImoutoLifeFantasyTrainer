//! 用命名互斥锁限制同时只运行一个修改器。

use std::os::windows::io::{FromRawHandle, OwnedHandle};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::{Result, w};

pub fn acquire() -> Result<Option<OwnedHandle>> {
    // SAFETY: 名称是静态、以 NUL 结尾的 UTF-16 字符串。
    let handle = unsafe { CreateMutexW(None, false, w!("Local\\ImoutoLifeFantasyTrainer")) }?;

    // SAFETY: 紧接 CreateMutexW 读取当前线程的错误码。
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // SAFETY: 即使互斥锁已存在，CreateMutexW 也返回一个属于调用方的句柄。
    let mutex = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    Ok((!already_running).then_some(mutex))
}
