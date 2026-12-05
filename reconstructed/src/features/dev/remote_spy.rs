// Remote Spy Module - Reconstructed from binary analysis


use crate::config::Config;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;

pub struct RemoteSpy {
    sdk: Arc<SdkContext>,
    running: bool,
    captured_remotes: Vec<RemoteInfo>,
}

impl RemoteSpy {
    pub fn new(_config: &Config, sdk: Arc<SdkContext>) -> Self {
        Self { sdk, running: false, captured_remotes: Vec::new() }
    }

    pub fn enable(&mut self) -> Result<()> {
        self.running = true;
        log::info!("[RemoteSpy] enabled - remote event/function capture");
        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        self.running = false;
        log::info!("[RemoteSpy] disabled");
        Ok(())
    }

    pub fn capture_remote(&mut self, info: RemoteInfo) {
        self.captured_remotes.push(info);
    }

    pub fn get_captured(&self) -> &[RemoteInfo] {
        &self.captured_remotes
    }
}

#[derive(Debug, Clone)]
pub struct RemoteInfo {
    pub name: String,
    pub remote_type: RemoteType,
    pub arguments: Vec<String>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RemoteType {
    RemoteEvent,
    RemoteFunction,
    UnreliableRemoteEvent,
}