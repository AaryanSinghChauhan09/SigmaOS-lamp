#![forbid(unsafe_code)]
//! SigmaOS-lamp — display backlight & DDC/CI brightness control.
//!
//! Reads/writes /sys/class/backlight entries, lists controls,
//! computes brightness percent, and detects ddcutil/i2c
//! backends for external monitors.

/// One backlight device.
#[derive(Debug, Clone)]
pub struct Backlight {
    pub name: String,
    pub path: String,
    pub max_brightness: u64,
    pub actual_brightness: u64,
    pub brightness: u64, // set value
    pub bl_power: Option<String>,
}

impl Backlight {
    pub fn percent(&self) -> u32 {
        if self.max_brightness == 0 {
            return 0;
        }
        (self.actual_brightness * 100 / self.max_brightness) as u32
    }
}

fn read_u64(path: &std::path::Path, file: &str) -> u64 {
    std::fs::read_to_string(path.join(file))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

/// Enumerate /sys/class/backlight devices.
pub fn devices() -> Vec<Backlight> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/sys/class/backlight") {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            let max = read_u64(&p, "max_brightness");
            if max == 0 {
                continue;
            }
            out.push(Backlight {
                name,
                path: p.to_string_lossy().to_string(),
                max_brightness: max,
                actual_brightness: read_u64(&p, "actual_brightness"),
                brightness: read_u64(&p, "brightness"),
                bl_power: std::fs::read_to_string(p.join("bl_power"))
                    .ok()
                    .map(|s| s.trim().to_string()),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Live device list.
pub fn live() -> Vec<Backlight> {
    devices()
}

/// Set brightness percent (0-100) on a device by name.
/// Returns error string on failure.
pub fn set_percent(name: &str, pct: u32) -> Result<(), String> {
    let devs = devices();
    let dev = devs
        .iter()
        .find(|d| d.name == name)
        .ok_or_else(|| format!("no backlight device '{name}'"))?;
    if pct > 100 {
        return Err("percent must be 0-100".into());
    }
    let val = dev.max_brightness * pct as u64 / 100;
    std::fs::write(format!("{}/brightness", dev.path), val.to_string())
        .map_err(|e| format!("write brightness: {e}"))
}

/// DDC/CI capability: ddcutil or i2c-dev backend present?
pub fn ddc_backend() -> Option<&'static str> {
    for tool in ["ddcutil", "ddccontrol"] {
        if which(tool) {
            return Some(tool);
        }
    }
    if std::path::Path::new("/dev/i2c-0").exists() || std::path::Path::new("/dev/i2c-1").exists() {
        return Some("i2c-dev");
    }
    None
}

fn which(name: &str) -> bool {
    let paths = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    paths
        .split(':')
        .any(|d| std::path::Path::new(d).join(name).exists())
}

/// Ambient light sensors (for auto-brightness).
pub fn als_devices() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/sys/bus/iio/devices") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().join("in_intensity_raw").exists()
                || e.path().join("in_illuminance_input").exists()
            {
                out.push(name);
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_math() {
        let b = Backlight {
            name: "x".into(),
            path: "/x".into(),
            max_brightness: 1000,
            actual_brightness: 500,
            brightness: 500,
            bl_power: None,
        };
        assert_eq!(b.percent(), 50);
    }

    #[test]
    fn live_devices() {
        let d = live();
        // host has intel_backlight
        assert!(d
            .iter()
            .any(|x| x.name.contains("backlight") || !d.is_empty()));
    }

    #[test]
    fn set_rejects_bad_pct() {
        let d = live();
        if let Some(dev) = d.first() {
            assert!(set_percent(&dev.name, 101).is_err());
        }
    }
}
