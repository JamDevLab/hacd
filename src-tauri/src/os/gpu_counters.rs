//! Load of the busiest GPU engine on Windows from the PDH counters `\GPU Engine(*)\Utilization
//! Percentage` (Windows 10 1709 and later, every vendor). They carry no temperature.

/// Busiest engine from `(instance, percent)` pairs. Each process has its own instance per engine
/// (`pid_42_luid_0x0_0xD1B2_phys_0_eng_0_engtype_3D`), so the processes of an engine add up.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn busiest_engine(values: &[(String, f64)]) -> Option<f32> {
    let mut engines = std::collections::HashMap::<&str, f64>::new();
    for (instance, percent) in values {
        let engine = instance.find("luid_").map_or("", |at| &instance[at..]);
        *engines.entry(engine).or_default() += percent;
    }
    engines
        .into_values()
        .reduce(f64::max)
        .map(|p| p.clamp(0.0, 100.0) as f32)
}

#[cfg(windows)]
pub use win::EngineLoad;

#[cfg(windows)]
mod win {
    use windows::Win32::System::Performance::*;
    use windows::core::w;

    /// An open query; the load is the average since the previous read.
    pub struct EngineLoad {
        query: PDH_HQUERY,
        counter: PDH_HCOUNTER,
    }

    // SAFETY: PDH handles are not bound to a thread, and `&mut self` keeps the calls apart.
    unsafe impl Send for EngineLoad {}

    impl EngineLoad {
        /// `None` if this Windows has no GPU counters.
        pub fn open() -> Option<Self> {
            let mut query = PDH_HQUERY::default();
            // SAFETY: valid out pointers; `Drop` closes the query, also when the counter fails.
            unsafe {
                if PdhOpenQueryW(None, 0, &mut query) != 0 {
                    return None;
                }
                let mut this = Self {
                    query,
                    counter: PDH_HCOUNTER::default(),
                };
                let path = w!("\\GPU Engine(*)\\Utilization Percentage");
                if PdhAddEnglishCounterW(query, path, 0, &mut this.counter) != 0
                    || PdhCollectQueryData(query) != 0
                {
                    return None;
                }
                // A rate needs two samples; without the pause the first reading would be empty.
                std::thread::sleep(std::time::Duration::from_secs(1));
                Some(this)
            }
        }

        pub fn read(&mut self) -> Option<f32> {
            // SAFETY: the first call asks for the size in bytes, the second fills a buffer of at
            // least that size with the alignment of the items; names point into that buffer.
            unsafe {
                if PdhCollectQueryData(self.query) != 0 {
                    return None;
                }
                let (mut bytes, mut count) = (0u32, 0u32);
                let format = PDH_FMT_DOUBLE;
                let size = PdhGetFormattedCounterArrayW(
                    self.counter,
                    format,
                    &mut bytes,
                    &mut count,
                    None,
                );
                if size != PDH_MORE_DATA {
                    return None;
                }
                let mut buffer = vec![0u64; bytes as usize / 8 + 1];
                let items = buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
                if PdhGetFormattedCounterArrayW(
                    self.counter,
                    format,
                    &mut bytes,
                    &mut count,
                    Some(items),
                ) != 0
                {
                    return None;
                }
                let values: Vec<_> = std::slice::from_raw_parts(items, count as usize)
                    .iter()
                    .filter(|i| i.FmtValue.CStatus <= PDH_CSTATUS_NEW_DATA)
                    .filter_map(|i| {
                        Some((i.szName.to_string().ok()?, i.FmtValue.Anonymous.doubleValue))
                    })
                    .collect();
                super::busiest_engine(&values)
            }
        }
    }

    impl Drop for EngineLoad {
        fn drop(&mut self) {
            // SAFETY: opened in `open`, closed once.
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_add_up_and_the_busiest_engine_wins() {
        let v = |pid: u32, engine: &str, p: f64| {
            (format!("pid_{pid}_luid_0x0_0xD1B2_phys_0_{engine}"), p)
        };
        let values = [
            v(4, "eng_0_engtype_3D", 20.0),
            v(8, "eng_0_engtype_3D", 15.5),
            v(8, "eng_1_engtype_Copy", 30.0),
        ];
        assert_eq!(busiest_engine(&values), Some(35.5));
        assert_eq!(busiest_engine(&[v(4, "eng_0", 180.0)]), Some(100.0));
        assert_eq!(busiest_engine(&[]), None);
    }
}
