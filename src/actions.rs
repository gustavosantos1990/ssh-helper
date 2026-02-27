use anyhow::Result;
use std::process::{Command, Stdio};

use crate::config::Vm;

pub fn connect_ssh(vm: &Vm, global_ssh_key: &str) -> ! {
    let key = vm.effective_ssh_key(global_ssh_key);
    let dest = format!("{}@{}", vm.ssh_user(), vm.host);
    exec_replace("ssh", &["-i", key, "-t", &dest])
}

pub fn connect_virsh(vm: &Vm) -> ! {
    exec_replace("sudo", &["virsh", "console", &vm.name])
}

// virt-viewer opens a GUI window, so we spawn it and return to the TUI
pub fn connect_virt_viewer(vm: &Vm) -> Result<()> {
    Command::new("virt-viewer")
        .args(["--connect", "qemu:///system", "--wait", &vm.name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

fn exec_replace(program: &str, args: &[&str]) -> ! {
    use std::os::unix::process::CommandExt;

    let err = Command::new(program).args(args).exec();
    eprintln!("exec {program}: {err}");
    std::process::exit(1);
}
