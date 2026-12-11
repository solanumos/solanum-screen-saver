use std::fs;

const LOCKS: [&str; 2] = ["swaylock", "solanum-lock"];

fn owner(status: &str) -> Option<u32> {
    let ids = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    ids.split_whitespace().nth(1)?.parse().ok()
}

pub fn locked() -> bool {
    let me = unsafe { libc::geteuid() };
    let Ok(entries) = fs::read_dir("/proc") else {
        return false;
    };
    entries.flatten().any(|entry| {
        let folder = entry.path();
        let process = entry.file_name();
        process
            .to_str()
            .is_some_and(|name| name.bytes().all(|byte| byte.is_ascii_digit()))
            && fs::read_to_string(folder.join("comm"))
                .is_ok_and(|comm| LOCKS.contains(&comm.trim_end()))
            && fs::read_to_string(folder.join("status"))
                .ok()
                .as_deref()
                .and_then(owner)
                == Some(me)
    })
}
