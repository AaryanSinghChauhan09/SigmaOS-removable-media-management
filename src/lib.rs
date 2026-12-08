#![forbid(unsafe_code)]
//! SigmaOS-removable-media-management — removable media inventory.
//!
//! Parses `lsblk` (RM/TRAN/TYPE columns) and `udisksctl status`
//! to find USB/SD/removable devices and their mount state.

/// A block device entry.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockDev {
    pub name: String,
    pub dev_type: String, // disk/part
    pub removable: bool,
    pub transport: String, // usb/sata/nvme/mmc
    pub model: String,
    pub size: String,
    pub mountpoints: Vec<String>,
}

/// Parse `lsblk -P` (KEY="value" pairs per line).
pub fn parse_lsblk(text: &str) -> Vec<BlockDev> {
    text.lines()
        .filter_map(|l| {
            if l.trim().is_empty() {
                return None;
            }
            let get = |key: &str| -> Option<String> {
                let pat = format!("{key}=\"");
                let i = l.find(&pat)? + pat.len();
                let rest = &l[i..];
                let j = rest.find('"')?;
                Some(rest[..j].to_string())
            };
            // mountpoints may hold multiple space-separated paths in one string
            let mps = get("MOUNTPOINTS")
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_string)
                .collect();
            Some(BlockDev {
                name: get("NAME")?,
                dev_type: get("TYPE").unwrap_or_default(),
                removable: get("RM").as_deref() == Some("1"),
                transport: get("TRAN").unwrap_or_default(),
                model: get("MODEL").unwrap_or_default(),
                size: get("SIZE").unwrap_or_default(),
                mountpoints: mps,
            })
        })
        .collect()
}

/// Parse `udisksctl status` object list.
pub fn parse_udisks_status(text: &str) -> Vec<(String, String)> {
    // lines like "  nvme0n1    WD PC SN740..."
    text.lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty() && !l.starts_with("MODEL") && !l.starts_with('-') && !l.contains("----")
        })
        .filter_map(|l| {
            let toks: Vec<&str> = l.split_whitespace().collect();
            if toks.len() < 2 {
                return None;
            }
            let name = toks.last()?.to_string();
            let model = toks[..toks.len() - 1].join(" ");
            Some((name, model))
        })
        .collect()
}

/// Devices worth reporting: removable OR usb/mmc transport OR has mount.
pub fn interesting(devs: &[BlockDev]) -> Vec<&BlockDev> {
    devs.iter()
        .filter(|d| {
            d.removable || d.transport == "usb" || d.transport == "mmc" || !d.mountpoints.is_empty()
        })
        .collect()
}

/// Mount-state summary.
pub fn mount_summary(devs: &[BlockDev]) -> (usize, usize) {
    let mounted = devs.iter().filter(|d| !d.mountpoints.is_empty()).count();
    (mounted, devs.len() - mounted)
}

/// Live lsblk inventory.
pub fn live_lsblk() -> Vec<BlockDev> {
    let out = std::process::Command::new("lsblk")
        .args(["-P", "-o", "NAME,TYPE,RM,TRAN,MODEL,SIZE,MOUNTPOINTS"])
        .output();
    match out {
        Ok(o) if o.status.success() => parse_lsblk(&String::from_utf8_lossy(&o.stdout)),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_row() {
        let t = "NAME=\"sda\" TYPE=\"disk\" RM=\"1\" TRAN=\"usb\" MODEL=\"SanDisk\" SIZE=\"14.6G\" MOUNTPOINTS=\"/media/user/USB\"\nNAME=\"sr0\" TYPE=\"rom\" RM=\"1\" TRAN=\"sata\" MODEL=\"ASUS\" SIZE=\"\" MOUNTPOINTS=\"\"\n";
        let v = parse_lsblk(t);
        assert_eq!(v.len(), 2);
        assert!(v[0].removable);
        assert_eq!(v[0].transport, "usb");
        assert_eq!(v[0].model, "SanDisk");
        assert_eq!(v[0].mountpoints, vec!["/media/user/USB"]);
        assert_eq!(v[1].dev_type, "rom");
    }

    #[test]
    fn udisks_parse() {
        let t = "MODEL                     REVISION  SERIAL               DEVICE\n--------------------------------------------------------------------------\nWD PC SN740 73101100 232734808475 nvme0n1\n";
        let v = parse_udisks_status(t);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "nvme0n1");
    }

    #[test]
    fn interesting_filter() {
        let devs = vec![
            BlockDev {
                name: "nvme0n1".into(),
                dev_type: "disk".into(),
                removable: false,
                transport: "nvme".into(),
                model: "SSD".into(),
                size: "476G".into(),
                mountpoints: vec![],
            },
            BlockDev {
                name: "sda".into(),
                dev_type: "disk".into(),
                removable: true,
                transport: "usb".into(),
                model: "Flash".into(),
                size: "16G".into(),
                mountpoints: vec![],
            },
        ];
        let i = interesting(&devs);
        assert_eq!(i.len(), 1);
        assert_eq!(i[0].name, "sda");
    }
}
