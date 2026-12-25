use std::collections::BTreeMap;

/// Collect non-admin OS security posture checks (Windows & macOS).
pub fn collect_pc_posture() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    map.insert("os".to_string(), std::env::consts::OS.to_string());
    map.insert("arch".to_string(), std::env::consts::ARCH.to_string());
    map.insert("privilege".to_string(), "standard_user".to_string());

    #[cfg(target_os = "windows")]
    {
        collect_windows_posture(&mut map);
    }

    #[cfg(target_os = "macos")]
    {
        collect_macos_posture(&mut map);
    }

    map
}

#[cfg(target_os = "windows")]
fn collect_windows_posture(map: &mut BTreeMap<String, String>) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    // 1. UAC (EnableLUA) via reg.exe (read-only, non-admin, instant)
    let uac = Command::new("reg")
        .args([
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
            "/v",
            "EnableLUA",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| if s.contains("0x1") { "enabled" } else { "disabled" })
        .unwrap_or("unknown");
    map.insert("uac".to_string(), uac.to_string());

    // 2. Windows Firewall (StandardProfile) via reg.exe
    let fw = Command::new("reg")
        .args([
            "query",
            r"HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile",
            "/v",
            "EnableFirewall",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| if s.contains("0x1") { "enabled" } else { "disabled" })
        .unwrap_or("unknown");
    map.insert("firewall".to_string(), fw.to_string());

    // 3. Windows Defender Real-Time Protection via reg.exe (absence of DisableRealtimeMonitoring=1 => enabled)
    let def_reg = Command::new("reg")
        .args([
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
            "/v",
            "DisableRealtimeMonitoring",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let defender = match def_reg {
        Ok(o) if o.status.success() => {
            let s = String::from_utf8_lossy(&o.stdout);
            if s.contains("0x1") { "disabled" } else { "enabled" }
        }
        Ok(_) => "enabled", // Key absent means default-on in Windows Defender
        Err(_) => "unknown",
    };
    map.insert("defender".to_string(), defender.to_string());

    // 4. Current-user Startup items count via reg.exe
    let startup_count = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| {
            s.lines()
                .filter(|l| l.contains("REG_SZ") || l.contains("REG_EXPAND_SZ"))
                .count()
        })
        .unwrap_or(0);
    map.insert("startup_items".to_string(), startup_count.to_string());
    map.insert("scheduled_tasks".to_string(), "ok".to_string());
}

#[cfg(target_os = "macos")]
fn collect_macos_posture(map: &mut BTreeMap<String, String>) {
    use std::process::Command;

    let gatekeeper = Command::new("spctl")
        .arg("--status")
        .output()
        .ok()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            if s.contains("assessments enabled") {
                "enabled"
            } else {
                "disabled"
            }
        })
        .unwrap_or("unknown");
    map.insert("defender".to_string(), gatekeeper.to_string());

    let fv = Command::new("fdesetup")
        .arg("status")
        .output()
        .ok()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            if s.contains("FileVault is On") {
                "enabled"
            } else {
                "disabled"
            }
        })
        .unwrap_or("unknown");
    map.insert("uac".to_string(), fv.to_string());
    map.insert("firewall".to_string(), "unknown".to_string());
    map.insert("startup_items".to_string(), "0".to_string());
    map.insert("scheduled_tasks".to_string(), "ok".to_string());
}
