use crate::config::{Config, Vm};

#[derive(Debug, Clone)]
pub enum Screen {
    VmList,
    ConnectionMenu(usize), // index of selected VM
}

pub struct App {
    pub vms: Vec<Vm>,
    pub selected: usize,
    pub screen: Screen,
    pub menu_selected: usize,
    pub ssh_key: String,
}

pub const CONNECTION_OPTIONS: &[&str] = &["SSH", "virsh console", "virt-viewer"];

impl App {
    pub fn new(config: Config) -> Self {
        Self {
            ssh_key: config.ssh_key.unwrap_or_default(),
            vms: config.vms,
            selected: 0,
            screen: Screen::VmList,
            menu_selected: 0,
        }
    }

    pub fn next(&mut self) {
        if self.vms.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.vms.len();
    }

    pub fn previous(&mut self) {
        if self.vms.is_empty() {
            return;
        }
        if self.selected == 0 {
            self.selected = self.vms.len() - 1;
        } else {
            self.selected -= 1;
        }
    }

    pub fn menu_next(&mut self) {
        self.menu_selected = (self.menu_selected + 1) % CONNECTION_OPTIONS.len();
    }

    pub fn menu_previous(&mut self) {
        if self.menu_selected == 0 {
            self.menu_selected = CONNECTION_OPTIONS.len() - 1;
        } else {
            self.menu_selected -= 1;
        }
    }

    pub fn open_connection_menu(&mut self) {
        if !self.vms.is_empty() {
            self.menu_selected = 0;
            self.screen = Screen::ConnectionMenu(self.selected);
        }
    }

    pub fn close_connection_menu(&mut self) {
        self.screen = Screen::VmList;
    }

    pub fn selected_vm(&self) -> Option<&Vm> {
        match &self.screen {
            Screen::ConnectionMenu(idx) => self.vms.get(*idx),
            Screen::VmList => self.vms.get(self.selected),
        }
    }
}
