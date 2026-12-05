// ESP Cache Module - Reconstructed from binary analysis


use crate::config::Config;
use crate::sdk::SdkContext;
use anyhow::Result;
use std::sync::Arc;
use std::thread;

pub struct EspCache {
    sdk: Arc<SdkContext>,
    running: bool,
    cache_thread: Option<thread::JoinHandle<()>>,
}

impl EspCache {
    pub fn new(_config: &Config, sdk: Arc<SdkContext>) -> Self {
        Self { sdk, running: false, cache_thread: None }
    }

    pub fn enable(&mut self) -> Result<()> {
        if self.running { return Ok(()); }
        self.running = true;
        log::info!("[EspCache] ESP data thread started");

        let sdk = self.sdk.clone();
        let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let r = running.clone();

        self.cache_thread = Some(thread::spawn(move || {
            while r.load(std::sync::atomic::Ordering::Relaxed) {
                // Update ESP cache
                thread::sleep(std::time::Duration::from_millis(16));
            }
        }));

        Ok(())
    }

    pub fn disable(&mut self) -> Result<()> {
        self.running = false;
        if let Some(handle) = self.cache_thread.take() {
            let _ = handle.join();
        }
        log::info!("[EspCache] ESP data thread stopped");
        Ok(())
    }
}