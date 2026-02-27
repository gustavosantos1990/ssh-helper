# ssh-helper

A terminal UI for connecting to QEMU/KVM virtual machines via SSH, `virsh console`, or `virt-viewer`.

```
┌ ssh-helper — VM Connection Manager ─────────────────────────────────┐
│ VMs (3)                                                             │
│ ▶ my-db-vm               the-user@my-db-vm                          │
│   my-proxy-vm            the-user@my-proxy-vm                       │
│   my-docker-vm           the-user@my-docker-vm                      │
└─────────────────────────────────────────────────────────────────────┘
┌ [↑↓/jk] navigate  [Enter] connect  [q/Esc] quit ────────────────────┐
└─────────────────────────────────────────────────────────────────────┘
```

## Install

```bash
cargo install --path .
```

## Config

On first run, a template config is created at `~/.config/ssh-helper/config.toml`:

```toml
ssh_key = "/path/to/your/ssh/key"

[[vms]]
name = "my-vm"        # also used as the virsh/virt-viewer domain name
host = "my-vm.local"
user = "root"
# ssh_key = "/override/per/vm"  # optional
```

## Keys

| Key | Action |
|-----|--------|
| `↑` / `k` | Move up |
| `↓` / `j` | Move down |
| `Enter` | Open connection menu |
| `1` / `2` / `3` | Connect directly (SSH / virsh console / virt-viewer) |
| `Esc` / `q` | Back / quit |

## Connection methods

- **SSH** — execs `ssh -i <key> -t user@host`, handing the terminal over cleanly
- **virsh console** — execs `sudo virsh console <name>`
- **virt-viewer** — spawns `virt-viewer --connect qemu:///system --wait <name>` in the background; the TUI stays open

## Built with

- [ratatui](https://github.com/ratatui-org/ratatui) — TUI framework
- [crossterm](https://github.com/crossterm-rs/crossterm) — terminal backend
