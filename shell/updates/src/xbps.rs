//! xbps, for Void Linux and xcyOS: the system group read with `xbps-install -Mun` (the repository lists fetched into memory,
//! so no root and nothing written). Void has no offline updates: system packages are installed live, in a terminal, by the
//! person (`sudo xbps-install -Su`), which is why `prepare` and `schedule` say so instead of downloading.

use crate::model::{Group, Item, Kind};
use std::process::{Command, Stdio};

/// the command the page and the terminal give for installing the system updates
pub const UPDATE_COMMAND: &str = "sudo xbps-install -Su";

/// is this an xbps system? (the binary on PATH)
pub fn available() -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("xbps-install").is_file()))
}

/// split Void's «pkgver» (`name-version_revision`) at the last `-` before the version
pub fn split_pkgver(pkgver: &str) -> Option<(String, String)> {
    let (name, version) = pkgver.rsplit_once('-')?;
    (!name.is_empty() && version.contains('_')).then(|| (name.to_string(), version.to_string()))
}

/// `xbps-install -n` lines: «pkgver action arch repository installed-size download-size»; only «update» waits for the person
/// (new dependencies say «install» and come with the update that needs them)
pub fn parse_dry_run(out: &str) -> Vec<Item> {
    out.lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (pkgver, action) = (f.next()?, f.next()?);
            if action != "update" {
                return None;
            }
            let _arch = f.next();
            let repo = f.next().unwrap_or("").to_string();
            let (name, version) = split_pkgver(pkgver)?;
            Some(Item { group: Group::System, name, version, kind: Kind::Normal, from: repo, id: String::new() })
        })
        .collect()
}

/// the repositories xbps could not read, from its stderr: `failed to open repository` with the index in memory (`-M`),
/// `[reposync] failed to fetch` when it is synced to disk
pub fn unreached_repositories(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|l| l.contains("failed to open repository") || (l.contains("[reposync]") && l.contains("failed to fetch")))
        .map(|l| l.trim().trim_start_matches("ERROR:").trim().to_string())
        .collect()
}

/// one dry run's answer (pure). xbps exits 0 with nothing to do even when it could read no repository at all (no network,
/// names that do not resolve): no rows plus an unread repository is "not known", never "current" (xcyOS lab, 2026-12-10)
pub fn verdict(ok: bool, stdout: &str, stderr: &str) -> Result<Vec<Item>, String> {
    if !ok {
        let why = stderr.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("xbps-install failed");
        return Err(why.trim_start_matches("ERROR:").trim().to_string());
    }
    let items = parse_dry_run(stdout);
    let unreached = unreached_repositories(stderr);
    if items.is_empty() && !unreached.is_empty() {
        return Err(format!("the repositories could not be read, so whether updates are waiting is not known: {}", unreached.join("; ")));
    }
    Ok(items)
}

/// what xbps would update now
pub fn updates() -> Result<Vec<Item>, String> {
    let o = Command::new("xbps-install").args(["-Mun"]).stdin(Stdio::null()).output().map_err(|e| format!("xbps-install: {e}"))?;
    verdict(o.status.success(), &String::from_utf8_lossy(&o.stdout), &String::from_utf8_lossy(&o.stderr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkgver_splits_at_the_version() {
        assert_eq!(split_pkgver("xcyshell-3.4.3.1_1"), Some(("xcyshell".into(), "3.4.3.1_1".into())));
        assert_eq!(split_pkgver("linux6.12-6.12.9_1"), Some(("linux6.12".into(), "6.12.9_1".into())));
        assert_eq!(split_pkgver("mesa-dri-24.3.1_1"), Some(("mesa-dri".into(), "24.3.1_1".into())));
        assert_eq!(split_pkgver("noversion"), None);
    }

    #[test]
    fn only_updates_are_items() {
        let out = "firefox-133.0_1 update x86_64 https://repo-default.voidlinux.org/current 250MB 70MB\n\
                   libnew-1.0_1 install x86_64 https://repo-default.voidlinux.org/current 1MB 300KB\n\
                   linux6.12-6.12.9_1 update x86_64 https://repo-default.voidlinux.org/current 150MB 120MB\n";
        let v = parse_dry_run(out);
        assert_eq!(v.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), vec!["firefox", "linux6.12"]);
        assert!(v.iter().all(|i| i.group == Group::System && i.id.is_empty()));
        assert_eq!(v[0].from, "https://repo-default.voidlinux.org/current");
        assert!(parse_dry_run("").is_empty());
    }

    // the kernel and the session's own parts need a restart on Void too
    #[test]
    fn void_packages_that_need_a_restart() {
        for n in ["linux6.12", "linux", "glibc", "runit-void", "elogind", "xcywm", "xcyshell", "mesa-dri", "nvidia"] {
            assert!(crate::model::needs_restart(n), "{n}");
        }
        assert!(!crate::model::needs_restart("firefox"));
        assert!(!crate::model::needs_restart("linuxdoc-tools"));
    }

    // the bug spectra's SPEC-040120 names: offline, xbps finds nothing to do and exits 0
    #[test]
    fn an_unread_repository_is_not_current() {
        let err = "ERROR: failed to open repository `https://repo-default.voidlinux.org/current': Transient resolver failure\n";
        assert!(verdict(true, "", err).is_err());
        let row = "firefox-133.0_1 update x86_64 https://repo-default.voidlinux.org/current 250MB 70MB\n";
        assert_eq!(verdict(true, row, err).map(|v| v.len()), Ok(1));
        assert_eq!(verdict(true, "", ""), Ok(vec![]));
        assert_eq!(verdict(false, "", "ERROR: some failure\n"), Err("some failure".to_string()));
    }
}
