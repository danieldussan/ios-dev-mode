use crate::model::AppleSvc;

/// Windows only: iTunes / Apple Devices ship usbmuxd as this service. Without it port 27015 is
/// closed, which looks identical to "not installed" unless the service is asked directly.
#[cfg(windows)]
pub fn query() -> AppleSvc {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Exit code 1060 = service does not exist (locale-independent, unlike the message).
    let out = std::process::Command::new("sc")
        .args(["query", "Apple Mobile Device Service"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => parse(o.status.code(), &String::from_utf8_lossy(&o.stdout)),
        Err(_) => AppleSvc::Unknown,
    }
}

#[cfg(not(windows))]
pub fn query() -> AppleSvc {
    AppleSvc::Unknown
}

#[cfg_attr(not(windows), allow(dead_code))]
fn parse(code: Option<i32>, stdout: &str) -> AppleSvc {
    if code == Some(1060) {
        AppleSvc::NotInstalled
    } else if stdout.contains("RUNNING") {
        // Running yet port closed: still starting or blocked; retry loop handles it.
        AppleSvc::Unknown
    } else if stdout.contains("STOPPED") || stdout.contains("PENDING") {
        AppleSvc::Stopped
    } else {
        AppleSvc::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sc_output() {
        assert_eq!(parse(Some(1060), ""), AppleSvc::NotInstalled);
        assert_eq!(parse(Some(0), "STATE : 1  STOPPED"), AppleSvc::Stopped);
        assert_eq!(
            parse(Some(0), "STATE : 2  START_PENDING"),
            AppleSvc::Stopped
        );
        assert_eq!(parse(Some(0), "STATE : 4  RUNNING"), AppleSvc::Unknown);
        assert_eq!(parse(None, ""), AppleSvc::Unknown);
    }
}
