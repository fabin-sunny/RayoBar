//! DXGI's process-local memory usage is not adapter-wide usage. Use the PDH wildcard
//! for aggregate dedicated memory while sysinfo collects GPU Engine utilization.
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::{
    Performance::*,
    Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
};

pub fn battery() -> Option<u8> {
    let mut s = SYSTEM_POWER_STATUS::default();
    // SAFETY: Windows receives a valid writable SYSTEM_POWER_STATUS.
    let ok = unsafe { GetSystemPowerStatus(&mut s) };
    (ok != 0 && s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100)
        .then_some(s.BatteryLifePercent)
}

struct Query(PDH_HQUERY);
impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: This guard exclusively owns the successful PdhOpenQueryW handle.
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

pub fn gpu_memory() -> Option<u64> {
    let key: Vec<u16> = r"\GPU Adapter Memory(*)\Dedicated Usage"
        .encode_utf16()
        .chain([0])
        .collect();
    let mut handle = null_mut();
    // SAFETY: All input strings are NUL terminated, handles are checked before use,
    // and the second query receives an aligned buffer at least as large as requested.
    unsafe {
        if PdhOpenQueryW(null(), 0, &mut handle) != 0 {
            return None;
        }
        let query = Query(handle);
        let mut counter = null_mut();
        if PdhAddEnglishCounterW(query.0, key.as_ptr(), 0, &mut counter) != 0
            || PdhCollectQueryData(query.0) != 0
        {
            return None;
        }
        let (mut bytes, mut count) = (0, 0);
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut bytes, &mut count, null_mut())
            != PDH_MORE_DATA
            || bytes > 16 * 1024 * 1024
        {
            return None;
        }
        let mut rows = vec![
            PDH_FMT_COUNTERVALUE_ITEM_W::default();
            (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())
        ];
        if rows.is_empty()
            || PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_LARGE,
                &mut bytes,
                &mut count,
                rows.as_mut_ptr(),
            ) != 0
        {
            return None;
        }
        let mut values = rows
            .get(..count as usize)?
            .iter()
            .filter(|r| r.FmtValue.CStatus <= 1)
            .filter_map(|r| u64::try_from(r.FmtValue.Anonymous.largeValue).ok());
        let first = values.next()?;
        Some(values.fold(first, u64::saturating_add))
    }
}
