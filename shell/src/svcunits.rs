// `yarro session`: start the shell as a systemd user service instead of niri's loop (opt-in). What it adds: the reason of every exit in the
// journal, a restart limit and a watchdog (config/systemd/). The default stays niri's loop, which also records every exit status
// (`shell-exits.log`); this is for people who want the service manager's tools.
// i18n: tf!

use crate::cmd::Sty;
use std::path::PathBuf;

const SERVICE: &str = include_str!("../../config/systemd/yarrod.service");
const TARGET: &str = include_str!("../../config/systemd/yarro-session.target");

fn unit_dir() -> PathBuf {
    crate::config::config_dir().parent().map(|p| p.to_path_buf()).unwrap_or_else(crate::config::home).join("systemd/user")
}

fn ctl(args: &[&str]) -> bool {
    std::process::Command::new("systemctl").arg("--user").args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

fn set_flag(on: bool) -> bool {
    let mut s = crate::config::Settings::load();
    s.session_units = on;
    let ok = crate::config::write_atomic(&crate::config::settings_path(), &s.to_json()).is_ok();
    let _ = crate::ipc::send("reload");
    ok
}

pub fn cli(y: &Sty, args: &[&str]) -> i32 {
    match args.first().copied().unwrap_or("status") {
        "enable" => {
            // systemd user units need systemd: on runit (xcyOS, Void) the session starts the shell and its loop restarts it
            if crate::initsys::init() != crate::initsys::Init::Systemd {
                eprintln!(" {} {}", y.bad("✕"), crate::tf!("Здесь нет systemd: шелл запускает сеанс, а его цикл перезапускает шелл при сбое (причины в shell-exits.log).", "There is no systemd here: the session starts the shell, and its loop restarts it after a crash (reasons in shell-exits.log).", "Não há systemd aqui: a sessão inicia o shell, e o laço dela o reinicia após uma falha (motivos em shell-exits.log)."));
                return 1;
            }
            let d = unit_dir();
            if std::fs::create_dir_all(&d).is_err() || std::fs::write(d.join("yarrod.service"), SERVICE).is_err() || std::fs::write(d.join("yarro-session.target"), TARGET).is_err() {
                eprintln!("{}", crate::tf!("Не могу записать описания служб в {}", "Cannot write the unit files in {}", "Não consigo gravar os arquivos de unidade em {}", d.display()));
                return 1;
            }
            let _ = ctl(&["daemon-reload"]);
            if !set_flag(true) {
                return 1;
            }
            println!(" {} {}", y.ok("✓"), crate::tf!("Включено: со следующего входа шелл запускает systemd (перезапуск при сбое, watchdog, причины в journalctl --user -u yarrod).", "On: from the next login systemd starts the shell (restart on failure, watchdog, reasons in journalctl --user -u yarrod).", "Ligado: a partir do próximo login o systemd inicia o shell (reinício em falha, watchdog, motivos em journalctl --user -u yarrod)."));
            println!("   {}", y.dim(&crate::tf!("Вернуть цикл niri: yarro session disable", "Back to niri's loop: yarro session disable", "Voltar ao laço do niri: yarro session disable")));
            0
        }
        "disable" => {
            let ok = set_flag(false);
            let _ = ctl(&["disable", "yarro-session.target"]);
            let d = unit_dir();
            let _ = std::fs::remove_file(d.join("yarrod.service"));
            let _ = std::fs::remove_file(d.join("yarro-session.target"));
            let _ = ctl(&["daemon-reload"]);
            println!(" {} {}", y.ok("✓"), crate::tf!("Выключено: со следующего входа шелл снова запускает цикл niri.", "Off: from the next login niri's loop starts the shell again.", "Desligado: a partir do próximo login o laço do niri inicia o shell de novo."));
            if ok {
                0
            } else {
                1
            }
        }
        "status" | "" => {
            let set = crate::config::Settings::load();
            let installed = unit_dir().join("yarrod.service").exists();
            let how = if set.session_units { crate::tf!("systemd (служба yarrod)", "systemd (the yarrod service)", "systemd (o serviço yarrod)") } else { crate::tf!("цикл niri", "niri's loop", "laço do niri") };
            println!("{} {}", y.dim(&crate::tf!("запуск шелла", "shell start", "início do shell")), how);
            println!("{} {}", y.dim(&crate::tf!("описания служб", "unit files", "arquivos de unidade")), if installed { "yes" } else { "no" });
            let exits = std::fs::read_to_string(crate::crashlog::exits_path()).unwrap_or_default();
            let bad = crate::crashlog::recent_exits(&exits, u64::MAX / 2, u64::MAX / 2);
            println!("{} {}", y.dim(&crate::tf!("плохих выходов шелла за всё время", "bad shell exits so far", "saídas ruins do shell até agora")), bad);
            0
        }
        _ => {
            eprintln!("yarro session [status | enable | disable]");
            2
        }
    }
}
