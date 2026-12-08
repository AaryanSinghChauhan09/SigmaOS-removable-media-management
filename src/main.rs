#![forbid(unsafe_code)]
use removable_media_management::*;

fn main() {
    let devs = live_lsblk();
    println!("block devices: {}", devs.len());
    let ints = interesting(&devs);
    println!("interesting (removable/usb/mmc/mounted): {}", ints.len());
    let (m, u) = mount_summary(&devs);
    println!("mounted={m} unmounted={u}");
    for d in &ints {
        println!(
            "  {} {} {} {} mounts={:?}",
            d.name,
            d.dev_type,
            d.transport,
            if d.removable { "RM" } else { "  " },
            d.mountpoints
        );
    }
    if let Ok(o) = std::process::Command::new("udisksctl")
        .arg("status")
        .output()
    {
        if o.status.success() {
            let objs = parse_udisks_status(&String::from_utf8_lossy(&o.stdout));
            println!("udisks objects: {}", objs.len());
        }
    }
}
