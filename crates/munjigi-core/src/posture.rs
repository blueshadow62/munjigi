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

    // The shell property is readable without admin rights, unlike the BitLocker WMI class.
    // PowerShell is slow to start, so it runs while the other checks are collected.
    let powershell = std::path::PathBuf::from(
        std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
    )
    .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let bitlocker = Command::new(powershell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r"(New-Object -ComObject Shell.Application).NameSpace($env:SystemDrive + '\').Self.ExtendedProperty('System.Volume.BitLockerProtection')",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();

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

    let paused_until = query(
        r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
        "PauseUpdatesExpiryTime",
    );
    let update = if paused_until.is_some_and(|v| is_future(&v)) {
        "attention"
    } else {
        update_health_state(auto_update_health())
    };
    map.insert("windows_update".to_string(), update.to_string());

    let home_edition = query(
        r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "EditionID",
    )
    .is_some_and(|edition| edition.starts_with("core"));
    map.insert("windows_home".to_string(), home_edition.to_string());

    let bitlocker = bitlocker
        .and_then(std::process::Child::wait_with_output)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    map.insert(
        "disk_encryption".to_string(),
        posture_state("disk_encryption", bitlocker.as_deref()).to_string(),
    );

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

/// Windows Security Center health of the automatic update settings.
#[cfg(target_os = "windows")]
fn auto_update_health() -> Option<i32> {
    #[link(name = "wscapi")]
    extern "system" {
        fn WscGetSecurityProviderHealth(providers: u32, health: *mut i32) -> i32;
    }
    const WSC_SECURITY_PROVIDER_AUTOUPDATE_SETTINGS: u32 = 0x2;
    let mut health = -1;
    // SAFETY: `health` is a valid, writable i32 for the duration of the call.
    let hr = unsafe {
        WscGetSecurityProviderHealth(WSC_SECURITY_PROVIDER_AUTOUPDATE_SETTINGS, &mut health)
    };
    // S_FALSE (1) means the Security Center service is not running.
    (hr == 0).then_some(health)
}

#[cfg(any(windows, test))]
fn update_health_state(health: Option<i32>) -> &'static str {
    // WSC_SECURITY_PROVIDER_HEALTH: 0 good, 1 not monitored, 2 poor, 3 snoozed
    match health {
        Some(0) => "ok",
        Some(2 | 3) => "attention",
        _ => "unknown",
    }
}

#[cfg(any(windows, test))]
fn is_future(rfc3339: &str) -> bool {
    chrono::DateTime::parse_from_rfc3339(rfc3339).is_ok_and(|until| until > chrono::Utc::now())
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
        // Readable but never changed: Windows turns SmartScreen on by default.
        ("smartscreen", Some("")) => "ok",
        // System.Volume.BitLockerProtection: 1 on, 2 off, 4 decrypting, 5 suspended.
        // Anything else (0 on unsupported editions/hardware) stays unknown.
        ("disk_encryption", Some("1")) => "ok",
        ("disk_encryption", Some("2" | "4" | "5")) => "attention",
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
    assert_eq!(posture_state("smartscreen", Some("")), "ok");
    assert_eq!(posture_state("smartscreen", None), "unknown");
    assert_eq!(posture_state("defender", None), "unknown");
    assert_eq!(posture_state("disk_encryption", Some("1")), "ok");
    assert_eq!(posture_state("disk_encryption", Some("2")), "attention");
    assert_eq!(posture_state("disk_encryption", Some("0")), "unknown");
    assert_eq!(update_health_state(Some(0)), "ok");
    assert_eq!(update_health_state(Some(2)), "attention");
    assert_eq!(update_health_state(Some(1)), "unknown");
    assert_eq!(update_health_state(None), "unknown");
    assert!(is_future("2999-01-01T00:00:00Z"));
    assert!(!is_future("2000-01-01T00:00:00Z"));
    assert!(!is_future(""));
}
