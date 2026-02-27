use anyhow::{Context, Result};
use serde::Deserialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub ssh_key: Option<String>,
    #[serde(default)]
    pub vms: Vec<Vm>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Vm {
    pub name: String,
    pub host: String,
    pub user: Option<String>,
    pub ssh_key: Option<String>,
}

impl Vm {
    pub fn ssh_user(&self) -> &str {
        self.user.as_deref().unwrap_or("root")
    }

    pub fn effective_ssh_key<'a>(&'a self, global_key: &'a str) -> &'a str {
        self.ssh_key.as_deref().unwrap_or(global_key)
    }
}

pub fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("ssh-helper")
        .join("config.toml")
}

pub fn load_config() -> Result<Config> {
    let path = config_path();

    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, DEFAULT_CONFIG)?;
        eprintln!("Created default config at {}", path.display());
        eprintln!("Please edit it and add your VMs, then run ssh-helper again.");
        std::process::exit(0);
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read config: {}", path.display()))?;
    let config: Config = toml::from_str(&content)
        .with_context(|| format!("Failed to parse config: {}", path.display()))?;

    Ok(config)
}

const DEFAULT_CONFIG: &str = r#"# ssh-helper configuration
# Edit this file to add your QEMU/KVM virtual machines.

# Default SSH key used for all VMs (can be overridden per-VM)
ssh_key = "/path/to/your/ssh/key"

[[vms]]
name = "my-db-vm"
host = "[IP_ADDRESS | hostname]"
user = "the-user"

[[vms]]
name = "my-proxy-vm"
host = "[IP_ADDRESS | hostname]"
user = "the-user"

[[vms]]
name = "my-docker-vm"
host = "[IP_ADDRESS | hostname]"
user = "the-user"

"#;
