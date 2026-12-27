use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    PluggedIn,
    Full,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct BatteryInfo {
    pub state: BatteryState,
    pub percent: Option<u8>,
    pub health: Option<u8>,
    pub time_to_full: Option<Duration>,
    pub remaining: Option<Duration>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemUsage {
    pub cpu_percent: Option<u8>,
    pub memory_percent: Option<u8>,
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::mem::size_of;
    use std::ptr;
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, GUID_DEVCLASS_BATTERY, SP_DEVICE_INTERFACE_DATA,
        SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList,
        SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, FILETIME, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Power::{
        BATTERY_CHARGING, BATTERY_DISCHARGING, BATTERY_INFORMATION, BATTERY_POWER_ON_LINE,
        BATTERY_QUERY_INFORMATION, BATTERY_STATUS, BATTERY_SYSTEM_BATTERY, BATTERY_UNKNOWN_CAPACITY,
        BATTERY_UNKNOWN_RATE, BATTERY_UNKNOWN_TIME, BATTERY_WAIT_STATUS, BatteryEstimatedTime,
        BatteryInformation, GetSystemPowerStatus, IOCTL_BATTERY_QUERY_INFORMATION,
        IOCTL_BATTERY_QUERY_STATUS, IOCTL_BATTERY_QUERY_TAG, SYSTEM_POWER_STATUS,
    };
    use windows_sys::Win32::System::SystemInformation::{
        GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    };
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    struct DeviceBattery {
        info: BATTERY_INFORMATION,
        status: BATTERY_STATUS,
        estimated: Option<Duration>,
    }

    pub fn uptime() -> Duration {
        Duration::from_millis(unsafe { GetTickCount64() })
    }

    pub struct SystemSampler {
        last_cpu: Option<(u64, u64, u64)>,
    }

    impl SystemSampler {
        pub fn new() -> Self {
            Self { last_cpu: None }
        }

        pub fn sample(&mut self) -> SystemUsage {
            SystemUsage {
                cpu_percent: self.cpu_percent(),
                memory_percent: memory_percent(),
            }
        }

        fn cpu_percent(&mut self) -> Option<u8> {
            let mut idle = FILETIME::default();
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
                return None;
            }
            let snapshot = (filetime(idle), filetime(kernel), filetime(user));
            let previous = self.last_cpu.replace(snapshot)?;
            let idle = snapshot.0.checked_sub(previous.0)?;
            let kernel = snapshot.1.checked_sub(previous.1)?;
            let user = snapshot.2.checked_sub(previous.2)?;
            let total = kernel.checked_add(user)?;
            if total == 0 {
                return None;
            }
            let busy = total.saturating_sub(idle);
            Some(((busy as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8)
        }
    }

    fn filetime(value: FILETIME) -> u64 {
        (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
    }

    fn memory_percent() -> Option<u8> {
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 || status.ullTotalPhys == 0 {
            return None;
        }
        let used = status.ullTotalPhys.saturating_sub(status.ullAvailPhys);
        Some(((used as f64 / status.ullTotalPhys as f64) * 100.0).round().clamp(0.0, 100.0) as u8)
    }

    fn sane_duration(seconds: f64) -> Option<Duration> {
        if seconds.is_finite() && seconds >= 1.0 && seconds <= 60.0 * 60.0 * 48.0 {
            Some(Duration::from_secs_f64(seconds))
        } else {
            None
        }
    }

    unsafe fn read_device_battery() -> Option<DeviceBattery> {
        let set = unsafe {
            SetupDiGetClassDevsW(
                &GUID_DEVCLASS_BATTERY,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        };
        if set == 0 || set == -1 {
            return None;
        }

        let mut result = None;
        let mut index = 0u32;
        loop {
            let mut iface = SP_DEVICE_INTERFACE_DATA::default();
            iface.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            let found = unsafe {
                SetupDiEnumDeviceInterfaces(
                    set,
                    ptr::null(),
                    &GUID_DEVCLASS_BATTERY,
                    index,
                    &mut iface,
                )
            };
            if found == 0 {
                break;
            }
            index += 1;

            let mut required = 0u32;
            unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    ptr::null_mut(),
                    0,
                    &mut required,
                    ptr::null_mut(),
                );
            }
            if required < 4 {
                continue;
            }

            let mut buffer = vec![0u64; (required as usize).div_ceil(8)];
            let detail = buffer
                .as_mut_ptr()
                .cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
            unsafe {
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            }
            let ok = unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    required,
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                continue;
            }

            let char_count = (required as usize - 4) / 2;
            let mut path = Vec::with_capacity(char_count + 1);
            unsafe {
                let chars = ptr::slice_from_raw_parts((detail as *const u8).add(4) as *const u16, char_count);
                for &ch in (*chars).iter() {
                    if ch == 0 {
                        break;
                    }
                    path.push(ch);
                }
            }
            path.push(0);

            let handle = unsafe {
                CreateFileW(
                    path.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    ptr::null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    ptr::null_mut(),
                )
            };
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                continue;
            }

            let mut tag = 0u32;
            let mut returned = 0u32;
            let ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_TAG,
                    ptr::null(),
                    0,
                    ptr::from_mut(&mut tag).cast(),
                    size_of::<u32>() as u32,
                    &mut returned,
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                unsafe {
                    CloseHandle(handle);
                }
                continue;
            }

            let mut info = BATTERY_INFORMATION::default();
            let query = BATTERY_QUERY_INFORMATION {
                BatteryTag: tag,
                InformationLevel: BatteryInformation,
                AtRate: 0,
            };
            let ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_INFORMATION,
                    ptr::from_ref(&query).cast(),
                    size_of::<BATTERY_QUERY_INFORMATION>() as u32,
                    ptr::from_mut(&mut info).cast(),
                    size_of::<BATTERY_INFORMATION>() as u32,
                    &mut returned,
                    ptr::null_mut(),
                )
            };
            if ok == 0 || info.Capabilities & BATTERY_SYSTEM_BATTERY == 0 {
                unsafe {
                    CloseHandle(handle);
                }
                continue;
            }

            let mut estimate_seconds = BATTERY_UNKNOWN_TIME;
            let estimate_query = BATTERY_QUERY_INFORMATION {
                BatteryTag: tag,
                InformationLevel: BatteryEstimatedTime,
                AtRate: 0,
            };
            let estimate_ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_INFORMATION,
                    ptr::from_ref(&estimate_query).cast(),
                    size_of::<BATTERY_QUERY_INFORMATION>() as u32,
                    ptr::from_mut(&mut estimate_seconds).cast(),
                    size_of::<u32>() as u32,
                    &mut returned,
                    ptr::null_mut(),
                )
            };
            let estimated = (estimate_ok != 0).then_some(estimate_seconds).and_then(|s| {
                if s == BATTERY_UNKNOWN_TIME || s == 0 {
                    None
                } else {
                    sane_duration(f64::from(s))
                }
            });

            let wait = BATTERY_WAIT_STATUS {
                BatteryTag: tag,
                ..Default::default()
            };
            let mut status = BATTERY_STATUS::default();
            let ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_STATUS,
                    ptr::from_ref(&wait).cast(),
                    size_of::<BATTERY_WAIT_STATUS>() as u32,
                    ptr::from_mut(&mut status).cast(),
                    size_of::<BATTERY_STATUS>() as u32,
                    &mut returned,
                    ptr::null_mut(),
                )
            };
            unsafe {
                CloseHandle(handle);
            }
            if ok != 0 {
                result = Some(DeviceBattery {
                    info,
                    status,
                    estimated,
                });
                break;
            }
        }

        unsafe {
            SetupDiDestroyDeviceInfoList(set);
        }
        result
    }

    pub fn battery() -> Option<BatteryInfo> {
        let mut power = SYSTEM_POWER_STATUS::default();
        let power = if unsafe { GetSystemPowerStatus(&mut power) } != 0 {
            Some(power)
        } else {
            None
        };
        let device = unsafe { read_device_battery() };
        let power_has_battery = power.is_some_and(|p| p.BatteryFlag != 255 && p.BatteryFlag & 128 == 0);
        if device.is_none() && !power_has_battery {
            return None;
        }

        let ac_line = power.map_or(255, |p| p.ACLineStatus);
        let full = device.as_ref().map(|d| d.info.FullChargedCapacity);
        let full_valid = full.is_some_and(|v| v != 0 && v != BATTERY_UNKNOWN_CAPACITY);
        let capacity = device.as_ref().map(|d| d.status.Capacity);
        let capacity_valid = capacity.is_some_and(|v| v != BATTERY_UNKNOWN_CAPACITY);

        let percent = if let (Some(full), Some(capacity)) = (full, capacity)
            && full_valid
            && capacity_valid
        {
            Some(
                ((capacity as f64 * 100.0 / full as f64).floor().clamp(0.0, 100.0)) as u8,
            )
        } else {
            power
                .filter(|p| p.BatteryLifePercent <= 100)
                .map(|p| p.BatteryLifePercent)
        };

        let health = device.as_ref().and_then(|d| {
            let designed = d.info.DesignedCapacity;
            if full_valid
                && designed != 0
                && designed != BATTERY_UNKNOWN_CAPACITY
            {
                Some(
                    ((d.info.FullChargedCapacity as f64 * 100.0 / designed as f64)
                        .round()
                        .clamp(0.0, 100.0)) as u8,
                )
            } else {
                None
            }
        });

        let power_state = device.as_ref().map_or(0, |d| d.status.PowerState);
        let on_line = ac_line == 1 || power_state & BATTERY_POWER_ON_LINE != 0;
        let charging_flag =
            power_state & BATTERY_CHARGING != 0 || power.is_some_and(|p| p.BatteryFlag & 8 != 0);
        let discharging_flag = power_state & BATTERY_DISCHARGING != 0;

        let state = if charging_flag && percent.is_none_or(|p| p < 100) {
            BatteryState::Charging
        } else if discharging_flag || (ac_line == 0 && !charging_flag) {
            BatteryState::Discharging
        } else if on_line {
            if percent.is_some_and(|p| p >= 100) {
                BatteryState::Full
            } else {
                BatteryState::PluggedIn
            }
        } else if percent.is_some_and(|p| p >= 100) && charging_flag {
            BatteryState::Full
        } else {
            BatteryState::Unknown
        };

        let rate = device.as_ref().map_or(BATTERY_UNKNOWN_RATE as i32, |d| d.status.Rate);
        let rate_valid = rate != BATTERY_UNKNOWN_RATE as i32 && rate != 0;
        let milliwatts = (rate as f64).abs();

        let mut time_to_full = None;
        let mut remaining = None;
        match state {
            BatteryState::Charging => {
                if let (Some(full), Some(capacity)) = (full, capacity)
                    && full_valid
                    && capacity_valid
                    && full > capacity
                    && rate_valid
                {
                    time_to_full =
                        sane_duration((full - capacity) as f64 / milliwatts * 3600.0);
                }
                if time_to_full.is_none() {
                    time_to_full = device.as_ref().and_then(|d| d.estimated);
                }
            }
            BatteryState::Discharging => {
                if let Some(capacity) = capacity
                    && capacity_valid
                    && rate_valid
                {
                    remaining = sane_duration(capacity as f64 / milliwatts * 3600.0);
                }
                if remaining.is_none() {
                    remaining = device.as_ref().and_then(|d| d.estimated);
                }
                if remaining.is_none() {
                    remaining = power
                        .filter(|p| p.BatteryLifeTime != u32::MAX && p.BatteryLifeTime > 0)
                        .and_then(|p| sane_duration(f64::from(p.BatteryLifeTime)));
                }
            }
            _ => {}
        }

        Some(BatteryInfo {
            state,
            percent,
            health,
            time_to_full,
            remaining,
        })
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn uptime() -> Duration {
        let seconds = std::fs::read_to_string("/proc/uptime")
            .ok()
            .and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok())
            .unwrap_or(0.0);
        Duration::from_secs_f64(seconds.max(0.0))
    }

    pub fn battery() -> Option<BatteryInfo> {
        None
    }

    pub struct SystemSampler {
        last_cpu: Option<(u64, u64)>,
    }

    impl SystemSampler {
        pub fn new() -> Self {
            Self { last_cpu: None }
        }

        pub fn sample(&mut self) -> SystemUsage {
            SystemUsage {
                cpu_percent: self.cpu_percent(),
                memory_percent: memory_percent(),
            }
        }

        fn cpu_percent(&mut self) -> Option<u8> {
            let text = std::fs::read_to_string("/proc/stat").ok()?;
            let line = text.lines().next()?.strip_prefix("cpu ")?.trim();
            let values: Vec<u64> = line
                .split_whitespace()
                .take(8)
                .filter_map(|value| value.parse().ok())
                .collect();
            if values.len() < 4 {
                return None;
            }
            let idle = values[3] + values.get(4).copied().unwrap_or(0);
            let total: u64 = values.iter().sum();
            let previous = self.last_cpu.replace((idle, total))?;
            let idle = idle.checked_sub(previous.0)?;
            let total = total.checked_sub(previous.1)?;
            if total == 0 {
                return None;
            }
            let busy = total.saturating_sub(idle);
            Some(((busy as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8)
        }
    }

    fn memory_percent() -> Option<u8> {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let mut total = None;
        let mut available = None;
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let Some(key) = fields.next() else {
                continue;
            };
            match key {
                "MemTotal:" => total = fields.next()?.parse::<u64>().ok(),
                "MemAvailable:" => available = fields.next()?.parse::<u64>().ok(),
                _ => {}
            }
        }
        let total = total?;
        let available = available?;
        if total == 0 {
            return None;
        }
        let used = total.saturating_sub(available);
        Some(((used as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8)
    }
}

pub use imp::{SystemSampler, battery, uptime};
