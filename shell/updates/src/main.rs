//! xcyshell-updates: what is waiting, for the page, the bar and the terminal (plan UPD, step 1: read only).
//!   xcyshell-updates check [--no-refresh]   ask xbps (Void, xcyOS) or PackageKit (refreshing its lists first), write the state file, print the sentence
//!   xcyshell-updates check --json           the same, the state as JSON
//!   xcyshell-updates status [--json]        the last state, without asking anyone
//!   xcyshell-updates apply-apps             update the Flatpak apps (system and user), no restart needed
//!   xcyshell-updates prepare                download the system updates (nothing is installed)
//!   xcyshell-updates schedule --yes         install them at the next restart (the restart is yours)
//!   xcyshell-updates unschedule             the next restart installs nothing
//!   xcyshell-updates last                   what the last restart-time update did
use xcyshell_updates::model::{action, sentence, summarize};
use std::path::PathBuf;

use xcyshell_updates::model::UpdState as State;

fn state_path() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
    base.join("xcyshell/updates.json")
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn save(s: &State) {
    let p = state_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = p.with_extension("json.new");
    if std::fs::write(&tmp, serde_json::to_string_pretty(s).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(tmp, p);
    }
}

fn print(s: &State, json: bool) {
    if json {
        println!("{}", serde_json::to_string(s).unwrap_or_default());
        return;
    }
    match &s.error {
        Some(e) => println!("could not check: {e}"),
        None => {
            println!("{}", s.sentence);
            for (g, names, more) in &s.summary.names {
                println!("  {:?}: {}{}", g, names.join(", "), if *more > 0 { format!(" +{more}") } else { String::new() });
            }
            if s.summary.security > 0 {
                println!("  security fixes: {}", s.summary.security);
            }
            if s.summary.restart {
                println!("  needs a restart");
            }
        }
    }
}

fn load() -> State {
    std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// xbps (Void, xcyOS): system updates are read with xbps and installed live; elsewhere PackageKit with offline updates
fn live() -> bool {
    xcyshell_updates::xbps::available()
}

/// the system group: xbps when it is there (its lists are fetched every time, so `refresh` changes nothing), else PackageKit
fn system_updates(refresh: bool) -> Result<Vec<xcyshell_updates::model::Item>, String> {
    if live() {
        return xcyshell_updates::xbps::updates();
    }
    let refreshed = if refresh { xcyshell_updates::pk::refresh() } else { Ok(()) };
    refreshed.and_then(|_| xcyshell_updates::pk::updates()).map_err(|e| e.to_string())
}

fn offline_state() -> (bool, bool) {
    if live() {
        (false, false)
    } else {
        xcyshell_updates::pk::offline_state()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    match args.first().map(String::as_str) {
        Some("check") => {
            let mut st: State = std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            match system_updates(!args.iter().any(|a| a == "--no-refresh")) {
                Ok(mut items) => {
                    // apps and firmware: their own tools; a missing tool simply adds nothing
                    items.extend(xcyshell_updates::local::flatpak());
                    items.extend(xcyshell_updates::local::firmware());
                    let summary = summarize(&items);
                    let (prepared, scheduled) = offline_state();
                    let last = if live() { None } else { xcyshell_updates::pk::last_result().map(|(ok, p, t)| (ok, p.len(), t)) };
                    st = State { checked: now(), sentence: sentence(&summary), action: Some(action(&summary)), items, summary, error: None, prepared, scheduled, snapshot: st.snapshot, last, live: live() };
                }
                // the last good list stays; the page says the check failed and why
                Err(e) => st.error = Some(e),
            }
            st.live = live();
            save(&st);
            print(&st, json);
            std::process::exit(if st.error.is_some() { 1 } else { 0 });
        }
        Some("prepare" | "schedule" | "unschedule") if live() => {
            // Void and xcyOS: no offline updates; the system is updated live, by the person, in a terminal
            eprintln!("this system installs updates live: run {}", xcyshell_updates::xbps::UPDATE_COMMAND);
            std::process::exit(2);
        }
        Some("prepare") => {
            // download the system updates into PackageKit's cache; installs nothing. The list is asked again when the last check is
            // missing or older than six hours (found in the VM: after a restore there was no list, and «0 downloaded» looked like success)
            let mut st: State = load();
            if st.items.is_empty() || now().saturating_sub(st.checked) > 6 * 3600 {
                match xcyshell_updates::pk::refresh().and_then(|_| xcyshell_updates::pk::updates()) {
                    Ok(items) => {
                        let summary = summarize(&items);
                        st.sentence = sentence(&summary);
                        st.action = Some(action(&summary));
                        st.summary = summary;
                        st.items = items;
                        st.checked = now();
                    }
                    Err(e) => {
                        eprintln!("could not check: {e}");
                        st.error = Some(e.to_string());
                        save(&st);
                        std::process::exit(1);
                    }
                }
            }
            let ids: Vec<String> = st.items.iter().filter(|i| !i.id.is_empty()).map(|i| i.id.clone()).collect();
            if ids.is_empty() {
                println!("no system updates to download");
                save(&st);
                std::process::exit(0);
            }
            match xcyshell_updates::pk::prepare(&ids) {
                Ok(()) => {
                    (st.prepared, st.scheduled) = xcyshell_updates::pk::offline_state();
                    st.error = None;
                    println!("downloaded {} system updates; they install at a restart you choose (xcyshell-updates schedule --yes)", ids.len());
                }
                Err(e) => {
                    st.error = Some(e.to_string());
                    eprintln!("could not download: {e}");
                }
            }
            save(&st);
            std::process::exit(if st.error.is_some() { 1 } else { 0 });
        }
        Some("schedule") => {
            // the next restart installs the prepared updates; only with --yes (the person's decision, never automatic)
            if !args.iter().any(|a| a == "--yes") {
                eprintln!("this makes the next restart install the downloaded updates; run with --yes to do it");
                std::process::exit(2);
            }
            // nothing downloaded: nothing to schedule, and no snapshot is taken for it (found in the VM: an orphan snapshot was left)
            if !xcyshell_updates::pk::offline_state().0 {
                eprintln!("nothing is downloaded yet: run xcyshell-updates prepare first");
                std::process::exit(1);
            }
            // the way back first: a snapshot of the system as it is now (snapper; home is not touched)
            let snap = xcyshell_updates::local::snapshot("xcyshell: before the system update");
            let r = xcyshell_updates::pk::schedule();
            let mut st: State = load();
            if snap.is_some() {
                st.snapshot = snap;
            }
            (st.prepared, st.scheduled) = xcyshell_updates::pk::offline_state();
            save(&st);
            match r {
                Ok(()) => println!("the next restart installs the updates{}", snap.map(|n| format!(" (snapshot {n} taken first)")).unwrap_or_else(|| " (no snapshot: snapper is not set up)".into())),
                Err(e) => {
                    eprintln!("could not schedule: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("unschedule") => {
            let r = xcyshell_updates::pk::unschedule();
            let mut st: State = load();
            (st.prepared, st.scheduled) = xcyshell_updates::pk::offline_state();
            save(&st);
            if let Err(e) = r {
                eprintln!("could not cancel: {e}");
                std::process::exit(1);
            }
            println!("the next restart installs nothing");
        }
        Some("last") => match (!live()).then(xcyshell_updates::pk::last_result).flatten() {
            Some((ok, pkgs, text)) => println!("{} · {} packages{}", if ok { "the last restart-time update worked" } else { "the last restart-time update failed" }, pkgs.len(), if text.is_empty() { String::new() } else { format!(" · {text}") }),
            None => println!("no restart-time update on record"),
        },
        Some("apply-apps") => {
            let ok = xcyshell_updates::local::update_flatpaks();
            std::process::exit(if ok { 0 } else { 1 });
        }
        Some("status") => {
            let st: State = std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            print(&st, json);
        }
        _ => {
            eprintln!("usage: xcyshell-updates check [--no-refresh] [--json] | status [--json] | apply-apps | prepare | schedule --yes | unschedule | last");
            std::process::exit(2);
        }
    }
}
