//! Hardware do PC (GPU/VRAM, CPU, RAM, tela, driver, monitores), lido pelo PowerShell/CIM.

use crate::util::hidden_command;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub hz: u32,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpu: String,
    pub cpu: String,
    pub threads: u32,
    pub vram_gb: f64,
    pub ram_gb: f64,
    pub commit_gb: f64,
    pub screen_w: u32,
    pub screen_h: u32,
    pub hz: u32,
    pub driver_version: String,
    pub driver_date: String,
    pub driver_month_year: String,
    pub driver_age_days: i64,
    pub driver_old: bool,
    pub driver_page: String,
    pub has_nvidia: bool,
    pub has_amd: bool,
    pub has_intel: bool,
    pub has_intel_mfg: bool,
    pub has_rtx: bool,
    pub displays: Vec<Display>,
}

#[derive(Deserialize)]
struct RawHardware {
    #[serde(default)]
    gpu: String,
    #[serde(default)]
    cpu: String,
    #[serde(default)]
    threads: u32,
    #[serde(default)]
    vram_gb: f64,
    #[serde(default)]
    ram_gb: f64,
    #[serde(default)]
    commit_gb: f64,
    #[serde(default)]
    screen_w: u32,
    #[serde(default)]
    screen_h: u32,
    #[serde(default)]
    hz: u32,
    #[serde(default)]
    driver_version: String,
    #[serde(default)]
    driver_date: String,
    #[serde(default)]
    displays: serde_json::Value,
}

const PS_SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$gpus = @(Get-CimInstance Win32_VideoController | Where-Object { $_.Name -and $_.Name -notmatch 'Basic|Virtual|Remote' })
$builtIn = '^(AMD )?Radeon\(TM\) Graphics$|^AMD Radeon Graphics$|Radeon(\(TM\))? [0-9]+M|Vega [0-9]+ Graphics|Intel\(R\) (UHD|HD|Iris|Arc\(TM\) Graphics$)|^Intel\(R\) Graphics'
$ded = @($gpus | Where-Object { $_.Name -notmatch $builtIn })
$primary = if ($ded.Count -gt 0) { $ded[0] } elseif ($gpus.Count -gt 0) { $gpus[0] } else { $null }
$gpuName = if ($primary) { ([string]$primary.Name).Trim() } else { '' }
$vram = 0.0
$driverVersion = if ($primary) { [string]$primary.DriverVersion } else { '' }
$driverDate = ''
$cls = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*'
$adapter = Get-ItemProperty $cls -ErrorAction SilentlyContinue | Where-Object { $_.DriverDesc -eq $gpuName } | Select-Object -First 1
if ($adapter) {
  $q = $adapter.'HardwareInformation.qwMemorySize'
  if ($q) { $vram = [double]$q / 1GB }
  if (-not $vram -and $adapter.'HardwareInformation.MemorySize') { $vram = [double]$adapter.'HardwareInformation.MemorySize' / 1GB }
  if ($adapter.DriverVersion) { $driverVersion = [string]$adapter.DriverVersion }
  if ($adapter.DriverDate) { $driverDate = [string]$adapter.DriverDate }
}
if (-not $vram -and $primary -and $primary.AdapterRAM) { $vram = [double]$primary.AdapterRAM / 1GB }
if (-not $driverDate -and $primary -and $primary.DriverDate) {
  try { $driverDate = ([datetime]$primary.DriverDate).ToString('M-d-yyyy') } catch { }
}
$screens = @()
try {
  Add-Type -AssemblyName System.Windows.Forms
  $screens = @([System.Windows.Forms.Screen]::AllScreens)
} catch { }
$displays = @()
foreach ($s in $screens) {
  $displays += [ordered]@{ device = [string]$s.DeviceName; primary = [bool]$s.Primary; width = [int]$s.Bounds.Width; height = [int]$s.Bounds.Height; hz = 0; name = '' }
}
$primaryScreen = $screens | Where-Object { $_.Primary } | Select-Object -First 1
$sw = 0; $sh = 0
if ($primaryScreen) { $sw = [int]$primaryScreen.Bounds.Width; $sh = [int]$primaryScreen.Bounds.Height }
$hz = 0
if ($primary) { $hz = [int]$primary.CurrentRefreshRate }
if ($hz -le 0) { $hz = 60 }
for ($i = 0; $i -lt $displays.Count; $i++) { if ($displays[$i].primary) { $displays[$i].hz = $hz } }
$os = Get-CimInstance Win32_OperatingSystem
$ram = 0.0; $commit = 0.0
if ($os) {
  $ram = [double]$os.TotalVisibleMemorySize / 1MB
  $commit = [double]$os.TotalVirtualMemorySize / 1MB
}
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$cpuName = if ($cpu) { ([string]$cpu.Name).Trim() } else { '' }
$threads = if ($cpu -and $cpu.NumberOfLogicalProcessors) { [int]$cpu.NumberOfLogicalProcessors } else { [int][Environment]::ProcessorCount }
$out = [ordered]@{
  gpu = $gpuName; cpu = $cpuName; threads = $threads
  vram_gb = [math]::Round($vram, 2); ram_gb = [math]::Round($ram, 2); commit_gb = [math]::Round($commit, 2)
  screen_w = $sw; screen_h = $sh; hz = $hz
  driver_version = $driverVersion; driver_date = $driverDate; displays = @($displays)
}
$out | ConvertTo-Json -Compress -Depth 5
"#;

fn parse_driver_date(raw: &str) -> Option<(u32, u32, u32)> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    // ISO "2025-11-20" ou "M-D-YYYY" (registro do Windows).
    let parts: Vec<&str> = raw.split(|c: char| c == '-' || c == '/' || c == ' ').filter(|p| !p.is_empty()).collect();
    if parts.len() < 3 {
        return None;
    }
    if parts[0].len() == 4 {
        let y = parts[0].parse().ok()?;
        let m = parts[1].parse().ok()?;
        let d = parts[2].parse().ok()?;
        if (1..=12).contains(&m) && (1..=31).contains(&d) && y >= 2000 {
            return Some((y, m, d));
        }
    }
    // M-D-YYYY (o primeiro campo pode ser o mês; em formato PT às vezes D/M/YYYY? o registro usa M-D-YYYY).
    let a = parts[0].parse::<u32>().ok()?;
    let b = parts[1].parse::<u32>().ok()?;
    let y = parts[2].parse::<u32>().ok()?;
    if y < 2000 {
        return None;
    }
    let (m, d) = if a <= 12 { (a, b) } else { (b, a) };
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((y, m, d))
}

fn parse_displays_value(v: &serde_json::Value) -> Vec<Display> {
    let mut out = Vec::new();
    let items: Vec<&serde_json::Value> = match v {
        serde_json::Value::Array(a) => a.iter().collect(),
        serde_json::Value::Object(_) => vec![v],
        _ => Vec::new(),
    };
    for item in items {
        let mut d: Display = serde_json::from_value(item.clone()).unwrap_or_default();
        if d.device.is_empty() && d.width == 0 {
            continue;
        }
        if d.hz == 0 {
            d.hz = 60;
        }
        out.push(d);
    }
    out
}

fn make_hardware(raw: &RawHardware, today: i64) -> Hardware {
    let gpu = raw.gpu.trim().to_string();
    let g = gpu.to_ascii_uppercase();
    let has_nvidia = g.contains("NVIDIA") || g.contains("GEFORCE") || g.contains("RTX") || g.contains("GTX");
    let has_amd = g.contains("AMD") || g.contains("RADEON");
    let has_intel = g.contains("INTEL") || g.contains("ARC");
    let has_intel_mfg = g.contains("ARC") || (has_intel && !has_nvidia && !has_amd);
    let has_rtx = has_nvidia && g.contains("RTX");
    let (driver_month_year, driver_age_days, driver_old) = match parse_driver_date(&raw.driver_date) {
        Some((y, m, d)) => {
            let age = today - crate::util::days_from_civil(i64::from(y), m, d);
            (format!("{m:02}/{y}"), age, age > 180)
        }
        None => (String::new(), 0, false),
    };
    let driver_page = if has_nvidia {
        "https://www.nvidia.com/Download/index.aspx"
    } else if has_amd {
        "https://www.amd.com/en/support/download/drivers.html"
    } else if has_intel {
        "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html"
    } else {
        ""
    };
    let mut displays = parse_displays_value(&raw.displays);
    if displays.is_empty() && raw.screen_w > 0 && raw.screen_h > 0 {
        displays.push(Display {
            device: r"\\.\DISPLAY1".into(),
            primary: true,
            width: raw.screen_w,
            height: raw.screen_h,
            hz: raw.hz.max(60),
            name: String::new(),
        });
    }
    let screen_w = if raw.screen_w > 0 { raw.screen_w } else { displays.iter().find(|d| d.primary).map(|d| d.width).unwrap_or(1920) };
    let screen_h = if raw.screen_h > 0 { raw.screen_h } else { displays.iter().find(|d| d.primary).map(|d| d.height).unwrap_or(1080) };
    Hardware {
        gpu,
        cpu: raw.cpu.trim().to_string(),
        threads: if raw.threads > 0 { raw.threads } else { 1 },
        vram_gb: raw.vram_gb,
        ram_gb: raw.ram_gb,
        commit_gb: raw.commit_gb,
        screen_w,
        screen_h,
        hz: if raw.hz > 1 { raw.hz } else { 60 },
        driver_version: raw.driver_version.clone(),
        driver_date: raw.driver_date.clone(),
        driver_month_year,
        driver_age_days,
        driver_old,
        driver_page: driver_page.into(),
        has_nvidia,
        has_amd,
        has_intel,
        has_intel_mfg,
        has_rtx,
        displays,
    }
}

pub fn detect() -> Hardware {
    let out = hidden_command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", PS_SCRIPT])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            let trimmed = text.trim();
            match serde_json::from_str::<RawHardware>(trimmed) {
                Ok(raw) => make_hardware(&raw, crate::util::today_days()),
                Err(_) => Hardware::default(),
            }
        }
        _ => Hardware::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_dates_and_flags_are_parsed() {
        assert_eq!(parse_driver_date("11-20-2025"), Some((2025, 11, 20)));
        assert_eq!(parse_driver_date("2025-11-20"), Some((2025, 11, 20)));
        assert_eq!(parse_driver_date("20-11-2025"), Some((2025, 11, 20)));
        assert_eq!(parse_driver_date(""), None);
        let hw = make_hardware(
            &RawHardware {
                gpu: "AMD Radeon RX 6650 XT".into(),
                cpu: "AMD Ryzen 5 5600 6-Core Processor".into(),
                threads: 12,
                vram_gb: 8.0,
                ram_gb: 16.0,
                commit_gb: 24.0,
                screen_w: 1920,
                screen_h: 1080,
                hz: 60,
                driver_version: "31.0".into(),
                driver_date: "11-20-2025".into(),
                displays: serde_json::json!([]),
            },
            20000,
        );
        assert!(hw.has_amd && !hw.has_nvidia && !hw.has_intel_mfg);
        assert_eq!(hw.driver_month_year, "11/2025");
        assert_eq!(hw.displays.len(), 1);
        assert_eq!(hw.driver_page, "https://www.amd.com/en/support/download/drivers.html");
    }
}
