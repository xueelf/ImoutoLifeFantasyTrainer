//! 用户主动检查更新时，读取 GitHub 最新发布页的版本标签。

use anyhow::{Context, Result, ensure};
use semver::Version;
use std::thread::{self, JoinHandle};
use windows::Win32::Networking::WinHttp::{
    IWinHttpRequest, WinHttpRequest, WinHttpRequestOption_EnableRedirects,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Variant::VARIANT;

use crate::config::{LATEST_RELEASE_URL, VERSION};

#[derive(Debug, Default, PartialEq, Eq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    Current,
    Available(String),
    Failed,
}

#[derive(Default)]
pub struct UpdateChecker {
    status: UpdateStatus,
    worker: Option<JoinHandle<UpdateStatus>>,
}

impl UpdateChecker {
    pub fn check(&mut self) {
        if self.worker.is_none() {
            self.status = UpdateStatus::Checking;
            self.worker = Some(thread::spawn(|| {
                check_latest().unwrap_or(UpdateStatus::Failed)
            }));
        }
    }

    pub fn status(&mut self) -> &UpdateStatus {
        if let Some(worker) = self.worker.take_if(|worker| worker.is_finished()) {
            self.status = worker.join().unwrap_or(UpdateStatus::Failed);
        }
        &self.status
    }
}

fn check_latest() -> Result<UpdateStatus> {
    // SAFETY: 在本次检查的独立线程初始化 COM，请求对象在反初始化前释放。
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let location = release_redirect();
    // SAFETY: 与此线程上成功的 CoInitializeEx 一一配对。
    unsafe { CoUninitialize() };
    compare_release(VERSION, &location?)
}

fn release_redirect() -> Result<String> {
    // SAFETY: 请求只在当前已初始化 COM 的线程使用，参数在同步调用期间有效。
    unsafe {
        let request: IWinHttpRequest =
            CoCreateInstance(&WinHttpRequest, None, CLSCTX_INPROC_SERVER)?;
        request.SetTimeouts(5_000, 5_000, 5_000, 5_000)?;
        request.Open(&"HEAD".into(), &LATEST_RELEASE_URL.into(), &false.into())?;
        request.put_Option(WinHttpRequestOption_EnableRedirects, &false.into())?;
        request.Send(&VARIANT::default())?;
        ensure!(
            (300..400).contains(&request.Status()?),
            "expected a release redirect"
        );
        Ok(request.GetResponseHeader(&"Location".into())?.to_string())
    }
}

fn compare_release(current: &str, location: &str) -> Result<UpdateStatus> {
    let tag = location
        .strip_prefix(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/tag/"))
        .context("expected a release tag in this repository")?;
    let latest = Version::parse(tag.strip_prefix('v').context("expected a v-prefixed tag")?)?;
    if latest.cmp_precedence(&Version::parse(current)?).is_gt() {
        Ok(UpdateStatus::Available(tag.to_owned()))
    } else {
        Ok(UpdateStatus::Current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_only_newer_release_versions() {
        let release = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/tag/v2.10.0");
        assert_eq!(
            compare_release("2.9.9", release).unwrap(),
            UpdateStatus::Available("v2.10.0".into())
        );
        assert_eq!(
            compare_release("2.10.0", release).unwrap(),
            UpdateStatus::Current
        );
        assert_eq!(
            compare_release("3.0.0", release).unwrap(),
            UpdateStatus::Current
        );
        assert!(compare_release("2.9.9", LATEST_RELEASE_URL).is_err());
    }
}
