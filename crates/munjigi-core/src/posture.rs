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

    // Query readable keys so a missing default can be distinguished from access errors.
    let query = |key: &str, name: &str| -> Option<String> {
        let output = Command::new("reg.exe")
            .args(["query", key])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            if fields.next().is_some_and(|field| field.eq_ignore_ascii_case(name)) {
                fields.next()?;
                return Some(fields.next()?.to_ascii_lowercase());
            }
        }
        Some(String::new())
    };
    let firewall = query(
        r"HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile",
        "EnableFirewall",
    );
    let defender = query(
        r"HKLM\SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
        "DisableRealtimeMonitoring",
    );
    let smart_policy = query(
        r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System",
        "EnableSmartScreen",
    );
    let smart = smart_policy.filter(|v| !v.is_empty()).or_else(|| {
        query(
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer",
            "SmartScreenEnabled",
        )
    });
    for (name, value) in [
        ("firewall", firewall),
        ("defender", defender),
        ("smartscreen", smart),
    ] {
        map.insert(name.into(), posture_state(name, value.as_deref()).into());
    }

    // Current-user Startup items count via reg.exe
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
                "ok"
            } else if s.contains("assessments disabled") {
                "attention"
            } else {
                "unknown"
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

#[cfg(any(windows, test))]
fn posture_state(name: &str, value: Option<&str>) -> &'static str {
    match (name, value) {
        ("defender", Some("" | "0x0")) => "ok",
        ("defender", Some("0x1")) => "attention",
        ("firewall" | "smartscreen", Some("0x1")) => "ok",
        ("firewall" | "smartscreen", Some("0x0")) => "attention",
        ("smartscreen", Some("warn" | "requireadmin" | "on")) => "ok",
        ("smartscreen", Some("off")) => "attention",
        _ => "unknown",
    }
}

#[test]
fn maps_windows_settings_to_card_states() {
    assert_eq!(posture_state("defender", Some("0x1")), "attention");
    assert_eq!(posture_state("defender", Some("")), "ok");
    assert_eq!(posture_state("firewall", Some("0x1")), "ok");
    assert_eq!(posture_state("firewall", Some("0x0")), "attention");
    assert_eq!(posture_state("smartscreen", Some("requireadmin")), "ok");
    assert_eq!(posture_state("smartscreen", Some("off")), "attention");
    assert_eq!(posture_state("smartscreen", Some("")), "unknown");
    assert_eq!(posture_state("defender", None), "unknown");
}
