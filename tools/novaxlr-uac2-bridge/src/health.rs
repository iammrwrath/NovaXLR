use serde::Serialize;
use std::process::Command;

#[derive(Debug, Serialize)]
pub struct HealthReport {
    pub usb_devices: Vec<UsbBindingInfo>,
    pub usb_selective_suspend: String,
    pub conflicting_processes: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct UsbBindingInfo {
    pub friendly_name: String,
    pub instance_id: String,
    pub service: String,
    pub status: String,
    pub driver_mode: String,
}

/// Runs a read-only Windows driver & USB health check without requiring admin rights.
pub fn run_health_check() -> HealthReport {
    let usb_devices = query_goxlr_usb_devices();
    let usb_selective_suspend = query_usb_selective_suspend();
    let conflicting_processes = query_conflicting_processes();

    let mut recommendations = Vec::new();

    if usb_devices.is_empty() {
        recommendations.push(
            "No GoXLR USB hardware (VID_1220 PID_8FE0/8FE4) detected right now.".to_string(),
        );
    } else {
        let has_thesycon = usb_devices.iter().any(|d| d.driver_mode == "Thesycon (Official)");
        let has_uac2 = usb_devices.iter().any(|d| d.driver_mode == "Windows UAC2 (usbaudio2)");

        if has_thesycon {
            recommendations.push(
                "GoXLR is currently using the legacy TC-Helicon/Thesycon driver. Production NovaXLR will work normally; to test the standalone UAC2 bridge, bind the audio interface to Windows usbaudio2.sys on a test setup."
                    .to_string(),
            );
        }
        if has_uac2 {
            recommendations.push(
                "GoXLR is bound to Windows built-in usbaudio2.sys! You can run `novaxlr-uac2-bridge route` to split its 10-channel playback stream."
                    .to_string(),
            );
        }
    }

    if usb_selective_suspend.contains("Enabled") {
        recommendations.push(
            "USB Selective Suspend is ENABLED on the active Windows power plan. Disabling it prevents GoXLR dropouts and sleep/wake freezes."
                .to_string(),
        );
    }

    if !conflicting_processes.is_empty() {
        recommendations.push(format!(
            "Conflicting official GoXLR process(es) detected: {}. Close them before running NovaXLR or the UAC2 bridge.",
            conflicting_processes.join(", ")
        ));
    }

    HealthReport {
        usb_devices,
        usb_selective_suspend,
        conflicting_processes,
        recommendations,
    }
}

fn query_goxlr_usb_devices() -> Vec<UsbBindingInfo> {
    #[cfg(not(target_os = "windows"))]
    {
        return Vec::new();
    }

    #[cfg(target_os = "windows")]
    {
        let ps_script = r#"
$devs = Get-PnpDevice -ErrorAction SilentlyContinue | Where-Object {
    $_.InstanceId -match 'VID_1220' -and ($_.InstanceId -match 'PID_8FE0' -or $_.InstanceId -match 'PID_8FE4')
} | Select-Object FriendlyName, InstanceId, Service, Status
if ($devs) { $devs | ConvertTo-Json -Compress } else { '[]' }
"#;

        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps_script])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        let Ok(out) = output else {
            return Vec::new();
        };
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if stdout.is_empty() || stdout == "[]" {
            return Vec::new();
        }

        let parsed: serde_json::Value = match serde_json::from_str(&stdout) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };

        let items = match parsed {
            serde_json::Value::Array(arr) => arr,
            obj @ serde_json::Value::Object(_) => vec![obj],
            _ => Vec::new(),
        };

        items
            .into_iter()
            .map(|item| {
                let friendly_name = item["FriendlyName"].as_str().unwrap_or("Unknown").to_string();
                let instance_id = item["InstanceId"].as_str().unwrap_or("").to_string();
                let service = item["Service"].as_str().unwrap_or("None").to_string();
                let status = item["Status"].as_str().unwrap_or("Unknown").to_string();

                let svc_lower = service.to_ascii_lowercase();
                let driver_mode = if svc_lower.contains("tusb") || svc_lower.contains("tchel") || svc_lower.contains("goxlr") {
                    "Thesycon (Official)".to_string()
                } else if svc_lower.contains("usbaudio2") {
                    "Windows UAC2 (usbaudio2)".to_string()
                } else if svc_lower.contains("winusb") {
                    "WinUSB (Control)".to_string()
                } else if svc_lower.contains("usbccgp") {
                    "USB Composite Parent".to_string()
                } else {
                    format!("Other ({service})")
                };

                UsbBindingInfo {
                    friendly_name,
                    instance_id,
                    service,
                    status,
                    driver_mode,
                }
            })
            .collect()
    }
}

fn query_usb_selective_suspend() -> String {
    #[cfg(not(target_os = "windows"))]
    {
        return "N/A (non-Windows)".to_string();
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        // Subgroup 2a737441-1930-4402-8d77-b2bebba308a3 = USB settings
        // Setting  48e6b7a6-50f5-4782-a5d4-53bb8f07e226 = USB selective suspend setting
        let output = Command::new("powercfg")
            .args([
                "/query",
                "SCHEME_CURRENT",
                "2a737441-1930-4402-8d77-b2bebba308a3",
                "48e6b7a6-50f5-4782-a5d4-53bb8f07e226",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        let Ok(out) = output else {
            return "Unknown (powercfg failed)".to_string();
        };
        if !out.status.success() {
            return "Unknown (powercfg returned error)".to_string();
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let ac_line = text
            .lines()
            .find(|l| l.contains("Current AC Power Setting Index:"));
        let dc_line = text
            .lines()
            .find(|l| l.contains("Current DC Power Setting Index:"));
        if ac_line.is_none() && dc_line.is_none() {
            return "Unknown (unable to parse powercfg output)".to_string();
        }
        let ac_enabled = ac_line
            .map(|l| l.trim().ends_with("0x00000001"))
            .unwrap_or(false);
        let dc_enabled = dc_line
            .map(|l| l.trim().ends_with("0x00000001"))
            .unwrap_or(false);

        match (ac_enabled, dc_enabled) {
            (true, true) => "Enabled (AC & DC)".to_string(),
            (true, false) => "Enabled (AC only)".to_string(),
            (false, true) => "Enabled (DC only)".to_string(),
            (false, false) => "Disabled (Good)".to_string(),
        }
    }
}

fn query_conflicting_processes() -> Vec<String> {
    #[cfg(not(target_os = "windows"))]
    {
        return Vec::new();
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let output = Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        let Ok(out) = output else {
            return Vec::new();
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let targets = [
            "goxlr app.exe",
            "goxlr beta app.exe",
            "goxlrapp.exe",
            "tchelicon",
        ];
        let mut found = Vec::new();

        for line in text.lines() {
            let first_col = line.split(',').next().unwrap_or("").trim_matches('"');
            let lower = first_col.to_ascii_lowercase();
            if targets.iter().any(|t| lower.contains(t)) && !found.contains(&first_col.to_string()) {
                found.push(first_col.to_string());
            }
        }
        found
    }
}
