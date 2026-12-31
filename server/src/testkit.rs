//! Private directories for tests that touch configuration, runtime or data files.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static LOCK: Mutex<()> = Mutex::new(());

/// Points `VPN4HOUND_HOME`, `VPN4HOUND_RUN` and `VPN4HOUND_DATA` at a fresh directory. The variables are
/// process-wide, so sandboxed tests run one at a time.
pub struct Sandbox {
    pub root: PathBuf,
    _guard: MutexGuard<'static, ()>,
}

impl Sandbox {
    pub fn new() -> Sandbox {
        let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let root = std::env::temp_dir().join(format!("vpn4h-test-{}-{}", std::process::id(), crate::files::token(6)));
        for (name, folder) in [("VPN4HOUND_HOME", "home"), ("VPN4HOUND_RUN", "run"), ("VPN4HOUND_DATA", "data")] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
            std::env::set_var(name, root.join(folder));
        }
        std::env::remove_var("SUDO_UID");
        std::env::remove_var("VPN4HOUND_UID");
        Sandbox { root, _guard: guard }
    }

    pub fn home(&self) -> PathBuf {
        self.root.join("home")
    }
}

impl Default for Sandbox {
    fn default() -> Self {
        Sandbox::new()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}
