//! Which init runs this machine, and the commands that follow from it. xcyOS and Void run runit with
//! elogind (power through `loginctl`) and Turnstile (user services under `~/.config/service`); systemd
//! distributions keep `systemctl`. Everything that used to call `systemctl` or `journalctl` directly asks here.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Init {
    Systemd,
    Runit,
    Other,
}

/// the init under `root` (`/` in the shell, a scratch tree in tests): systemd's own test (sd_booted), then runit's
/// run directory (Void's stage 1 makes it) or its service tree
pub fn detect_in(root: &Path) -> Init {
    if root.join("run/systemd/system").is_dir() {
        Init::Systemd
    } else if root.join("run/runit").is_dir() || root.join("etc/runit/runsvdir").is_dir() {
        Init::Runit
    } else {
        Init::Other
    }
}

/// the init of this machine, asked once
pub fn init() -> Init {
    static INIT: std::sync::OnceLock<Init> = std::sync::OnceLock::new();
    *INIT.get_or_init(|| detect_in(Path::new("/")))
}

/// suspend, reboot or poweroff: `systemctl` under systemd, elogind's `loginctl` everywhere else (both ask logind,
/// so polkit decides the same way)
pub fn power_argv(init: Init, action: &str) -> Vec<String> {
    let tool = if init == Init::Systemd { "systemctl" } else { "loginctl" };
    vec![tool.to_string(), action.to_string()]
}

/// the same, for this machine
pub fn power(action: &str) -> Vec<String> {
    power_argv(init(), action)
}

/// a runit service's name for a systemd unit's, where Void names it differently
fn runit_name(unit: &str) -> &str {
    match unit {
        "bluetooth" => "bluetoothd",
        "NetworkManager" => "NetworkManager",
        other => other,
    }
}

/// how to turn a system service on, for a hint: `systemctl enable --now` or Void's symlink into /var/service
pub fn enable_hint_for(init: Init, unit: &str) -> String {
    match init {
        Init::Systemd => format!("systemctl enable --now {unit}"),
        Init::Runit => format!("sudo ln -s /etc/sv/{} /var/service/", runit_name(unit)),
        Init::Other => format!("enable the {unit} service"),
    }
}

pub fn enable_hint(unit: &str) -> String {
    enable_hint_for(init(), unit)
}

/// Turnstile's runit user services: `~/.config/service`
pub fn user_service_dir() -> PathBuf {
    xcyshell_px::paths::config_dir().join("service")
}

/// a runit service is failed when it is down although nothing asked it to be (no `down` file): runsv's
/// `supervise/stat` says `run`, `down` or `finish`, and `down` there means it exited and could not stay up
pub fn runit_failed_stat(stat: &str, wanted_down: bool) -> bool {
    stat.trim() == "down" && !wanted_down
}

/// the failed services in a runit service directory (`~/.config/service`, readable without root)
pub fn runit_failed(dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut out: Vec<String> = rd
        .flatten()
        .filter(|e| {
            let p = e.path();
            std::fs::read_to_string(p.join("supervise/stat")).is_ok_and(|s| runit_failed_stat(&s, p.join("down").exists()))
        })
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    out.sort();
    out
}

/// where to read about a failed session service
pub fn session_fix_hint(init: Init) -> String {
    match init {
        Init::Systemd => "systemctl --user reset-failed; journalctl --user -u <name>".into(),
        _ => "sv status ~/.config/service/<name>; sv restart ~/.config/service/<name>".into(),
    }
}

/// what to look at when there is no sound
pub fn sound_fix_hint(init: Init) -> String {
    match init {
        Init::Systemd => "systemctl --user status pipewire wireplumber".into(),
        _ => "pgrep -a pipewire; pgrep -a wireplumber (xcyOS: xcy usvc ensure)".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(dirs: &[&str]) -> tempdir_lite::Dir {
        let d = tempdir_lite::Dir::new();
        for x in dirs {
            std::fs::create_dir_all(d.path().join(x)).unwrap();
        }
        d
    }

    mod tempdir_lite {
        use std::sync::atomic::{AtomicU32, Ordering};
        pub struct Dir(std::path::PathBuf);
        impl Dir {
            pub fn new() -> Dir {
                static N: AtomicU32 = AtomicU32::new(0);
                let p = std::env::temp_dir().join(format!("xcyshell-initsys-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
                let _ = std::fs::remove_dir_all(&p);
                std::fs::create_dir_all(&p).unwrap();
                Dir(p)
            }
            pub fn path(&self) -> &std::path::Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn the_init_is_read_from_the_tree() {
        assert_eq!(detect_in(tree(&["run/systemd/system"]).path()), Init::Systemd);
        assert_eq!(detect_in(tree(&["run/runit"]).path()), Init::Runit);
        assert_eq!(detect_in(tree(&["etc/runit/runsvdir/default"]).path()), Init::Runit);
        assert_eq!(detect_in(tree(&[]).path()), Init::Other);
    }

    // Void and xcyOS have no systemctl: power goes through elogind's loginctl
    #[test]
    fn power_never_calls_systemctl_without_systemd() {
        for a in ["suspend", "reboot", "poweroff"] {
            assert_eq!(power_argv(Init::Runit, a), vec!["loginctl".to_string(), a.to_string()]);
            assert_eq!(power_argv(Init::Other, a)[0], "loginctl");
            assert_eq!(power_argv(Init::Systemd, a), vec!["systemctl".to_string(), a.to_string()]);
        }
    }

    #[test]
    fn hints_speak_the_inits_language() {
        assert_eq!(enable_hint_for(Init::Runit, "bluetooth"), "sudo ln -s /etc/sv/bluetoothd /var/service/");
        assert_eq!(enable_hint_for(Init::Systemd, "bluetooth"), "systemctl enable --now bluetooth");
        assert!(!session_fix_hint(Init::Runit).contains("systemctl"));
        assert!(!sound_fix_hint(Init::Runit).contains("systemctl"));
    }

    #[test]
    fn a_runit_service_failed_only_when_nobody_wanted_it_down() {
        assert!(runit_failed_stat("down\n", false));
        assert!(!runit_failed_stat("down\n", true));
        assert!(!runit_failed_stat("run\n", false));
        let d = tree(&["pipewire/supervise", "wireplumber/supervise", "mpd/supervise"]);
        std::fs::write(d.path().join("pipewire/supervise/stat"), "run\n").unwrap();
        std::fs::write(d.path().join("wireplumber/supervise/stat"), "down\n").unwrap();
        std::fs::write(d.path().join("mpd/supervise/stat"), "down\n").unwrap();
        std::fs::write(d.path().join("mpd/down"), "").unwrap();
        assert_eq!(runit_failed(d.path()), vec!["wireplumber".to_string()]);
    }
}
