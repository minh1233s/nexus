// Nexus SDK - Reconstructed from binary analysis


use crate::utils::offsets::Offsets;
use anyhow::Result;
use std::sync::Arc;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_VM_READ, PROCESS_VM_WRITE, PROCESS_VM_OPERATION};

pub mod instance;
pub mod cache;

pub use instance::Instance;
pub use cache::InstanceCache;

/// Process memory wrapper for external reading
pub struct ProcessMemory {
    pub process_handle: HANDLE,
    pub process_id: u32,
    pub base_address: usize,
}

impl ProcessMemory {
    pub fn new(process_name: &str) -> Result<Self> {
        // Find process ID
        let process_id = Self::find_process(process_name)?;

        // Open with VM_READ access
        let handle = unsafe { OpenProcess(PROCESS_VM_READ, false, process_id)? };

        // Get base address
        let base_address = Self::get_base_address(handle, process_id)?;

        Ok(Self {
            process_handle: handle,
            process_id,
            base_address,
        })
    }

    fn find_process(name: &str) -> Result<u32> {
        use windows::Win32::System::Diagnostics::ToolHelp::*;
        use windows::Win32::Foundation::*;

        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)? };
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
            loop {
                let exe_name = String::from_utf16_lossy(&entry.szExeFile)
                    .trim_end_matches('\0')
                    .to_string();

                if exe_name.eq_ignore_ascii_case(name) {
                    return Ok(entry.th32ProcessID);
                }

                if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                    break;
                }
            }
        }

        Err(anyhow::anyhow!("Process not found: {}", name))
    }

    fn get_base_address(handle: HANDLE, pid: u32) -> Result<usize> {
        use windows::Win32::System::Diagnostics::ToolHelp::*;

        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)? };
        let mut entry = MODULEENTRY32W::default();
        entry.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;

        if unsafe { Module32FirstW(snapshot, &mut entry) }.is_ok() {
            return Ok(entry.modBaseAddr as usize);
        }

        Err(anyhow::anyhow!("Failed to get base address"))
    }

    /// Read bytes from process memory
    pub fn read_bytes(&self, address: usize, size: usize) -> Result<Vec<u8>> {
        let mut buffer = vec![0u8; size];
        let mut bytes_read = 0usize;

        unsafe {
            ReadProcessMemory(
                self.process_handle,
                address as *const _,
                buffer.as_mut_ptr() as *mut _,
                size,
                Some(&mut bytes_read),
            )?;
        }

        if bytes_read != size {
            return Err(anyhow::anyhow!("Partial read: {} of {} bytes", bytes_read, size));
        }

        Ok(buffer)
    }

    /// Read typed value
    pub fn read<T: Copy>(&self, address: usize) -> Result<T> {
        let size = std::mem::size_of::<T>();
        let bytes = self.read_bytes(address, size)?;
        let value = unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) };
        Ok(value)
    }

    pub fn read_u8(&self, address: usize) -> Result<u8> { self.read(address) }
    pub fn read_u16(&self, address: usize) -> Result<u16> { self.read(address) }
    pub fn read_u32(&self, address: usize) -> Result<u32> { self.read(address) }
    pub fn read_u64(&self, address: usize) -> Result<u64> { self.read(address) }
    pub fn read_i32(&self, address: usize) -> Result<i32> { self.read(address) }
    pub fn read_f32(&self, address: usize) -> Result<f32> { self.read(address) }
    pub fn read_f64(&self, address: usize) -> Result<f64> { self.read(address) }
    pub fn read_usize(&self, address: usize) -> Result<usize> { self.read(address) }

    /// Read null-terminated string
    pub fn read_string(&self, address: usize) -> Result<Option<String>> {
        let mut result = String::new();
        let mut offset = 0;
        const MAX_LEN: usize = 1024;

        loop {
            if offset >= MAX_LEN {
                return Ok(None);
            }

            let byte = self.read_u8(address + offset)?;
            if byte == 0 {
                break;
            }
            result.push(byte as char);
            offset += 1;
        }

        Ok(Some(result))
    }

    /// Pattern scan for byte signature
    pub fn pattern_scan(&self, pattern: &[u8]) -> Result<Vec<usize>> {
        // Simplified - would scan memory regions
        // In practice, this scans committed memory regions for the pattern
        Ok(Vec::new())
    }

    /// Write bytes to process memory (requires PROCESS_VM_WRITE)
    pub fn write_bytes(&self, address: usize, data: &[u8]) -> Result<()> {
        let handle = unsafe { OpenProcess(PROCESS_VM_WRITE | PROCESS_VM_OPERATION, false, self.process_id)? };
        let mut bytes_written = 0usize;

        unsafe {
            WriteProcessMemory(
                handle,
                address as *mut _,
                data.as_ptr() as *const _,
                data.len(),
                Some(&mut bytes_written),
            )?;
        }

        if bytes_written != data.len() {
            return Err(anyhow::anyhow!("Partial write"));
        }

        Ok(())
    }

    pub fn write<T: Copy>(&self, address: usize, value: T) -> Result<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts(&value as *const T as *const u8, std::mem::size_of::<T>())
        };
        self.write_bytes(address, bytes)
    }

    pub fn write_u8(&self, address: usize, value: u8) -> Result<()> { self.write(address, value) }
    pub fn write_u16(&self, address: usize, value: u16) -> Result<()> { self.write(address, value) }
    pub fn write_u32(&self, address: usize, value: u32) -> Result<()> { self.write(address, value) }
    pub fn write_u64(&self, address: usize, value: u64) -> Result<()> { self.write(address, value) }
    pub fn write_f32(&self, address: usize, value: f32) -> Result<()> { self.write(address, value) }
    pub fn write_f64(&self, address: usize, value: f64) -> Result<()> { self.write(address, value) }
    pub fn write_usize(&self, address: usize, value: usize) -> Result<()> { self.write(address, value) }
}

impl Drop for ProcessMemory {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.process_handle);
        }
    }
}

/// Global SDK context
pub struct SdkContext {
    pub process: Arc<ProcessMemory>,
    pub cache: InstanceCache,
    pub offsets: Arc<Offsets>,
}

impl SdkContext {
    pub fn new(process_name: &str) -> Result<Self> {
        let process = Arc::new(ProcessMemory::new(process_name)?);
        let cache = InstanceCache::new(process.clone());
        let offsets = Arc::new(Offsets::load_or_scan(process.clone())?);

        Ok(Self { process, cache, offsets })
    }

    pub fn find_instance(&self, name: &str) -> Option<Instance> {
        self.cache.find_by_name(name)
    }

    pub fn get_local_player(&self) -> Option<Instance> {
        self.cache.get_local_player()
    }

    pub fn get_camera(&self) -> Option<Instance> {
        self.cache.get_camera()
    }
}