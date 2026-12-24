use pnet::datalink;
use pnet::ipnetwork::IpNetwork;
use std::{
    sync::{
        Arc, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    vec::Vec,
};

use self_update::cargo_crate_version;

use crate::modules::{HardwareConfig, MatchInfo, VirtuosoModuleContext};

/*
IP info / settings
Mirroring
IR info (current address)
Licenses
*/

#[derive(Debug, Clone)]
pub enum MenuItem {
    Label(String),
    Button(String),
}

#[derive(Debug, Clone)]
pub enum MenuElement {
    IpAddressWln,
    IpAddressEth,
    Advertising,
    UpdateMainBtn,
    UpdateRptBtn,
    Version,
    ExitBtn,
}

impl MenuElement {
    pub fn to_item(&self) -> MenuItem {
        match self {
            Self::IpAddressEth => {
                let interfaces: Vec<datalink::NetworkInterface> = datalink::interfaces();
                let interface: Option<&datalink::NetworkInterface> =
                    interfaces.iter().find(|item| item.name == "end0");

                if let Some(interface) = interface {
                    let ipv4: Option<&IpNetwork> = interface
                        .ips
                        .iter()
                        .find(|item: &&IpNetwork| item.is_ipv4());
                    let ipv4: String = if let Some(ipv4) = ipv4 {
                        ipv4.ip().to_string()
                    } else {
                        "-".to_string()
                    };

                    // let ipv6: Option<&IpNetwork> = interface.ips.iter().find(|item| item.is_ipv6());
                    // let ipv6: String = if let Some(ipv6) = ipv6 {
                    //     ipv6.ip().to_string()
                    // } else {
                    //     "-".to_string()
                    // };

                    MenuItem::Label(format!("Ethernet\n{}", ipv4))
                } else {
                    MenuItem::Label(format!("No\ninterface\nfound"))
                }
            }
            Self::IpAddressWln => {
                let interfaces: Vec<datalink::NetworkInterface> = datalink::interfaces();
                let interface: Option<&datalink::NetworkInterface> =
                    interfaces.iter().find(|item| item.name == "wlan0");

                if let Some(interface) = interface {
                    let ipv4: Option<&IpNetwork> = interface
                        .ips
                        .iter()
                        .find(|item: &&IpNetwork| item.is_ipv4());
                    let ipv4: String = if let Some(ipv4) = ipv4 {
                        ipv4.ip().to_string()
                    } else {
                        "-".to_string()
                    };

                    MenuItem::Label(format!("Wi-Fi\n{}", ipv4))
                } else {
                    MenuItem::Label(format!("No\ninterface\nfound"))
                }
            }
            Self::Advertising => MenuItem::Button(format!("Advertising")),
            Self::UpdateMainBtn => MenuItem::Button(format!("Update\nmain\ndevice")),
            Self::UpdateRptBtn => MenuItem::Button(format!("Update\nrepeater\n")),
            Self::Version => MenuItem::Label(format!("Version: {}", cargo_crate_version!())),
            Self::ExitBtn => MenuItem::Button(format!("Exit")),
        }
    }

    pub fn press(&mut self, context: &mut VirtuosoModuleContext, menu_shown: Arc<AtomicBool>) {
        match self {
            Self::UpdateMainBtn => {
                context.updating.store(true, Ordering::Relaxed);
            }
            Self::UpdateRptBtn => {
                let mut match_info: MutexGuard<'_, MatchInfo> = context.match_info.lock().unwrap();
                match_info.repeater_update = true;
                std::mem::drop(match_info);
                context.match_info_data_updated();
            }
            Self::ExitBtn => {
                menu_shown.store(false, std::sync::atomic::Ordering::Relaxed);
            }
            Self::Advertising => {
                let mut match_info = context.match_info.lock().unwrap();

                match_info.left_fencer.name = "Andrea BALDINI".to_string();
                match_info.left_fencer.nation = "ITA".to_string();
                match_info.left_fencer.id = 4364;

                match_info.right_fencer.name = "Irem KARAMETE".to_string();
                match_info.right_fencer.nation = "TUR".to_string();
                match_info.right_fencer.id = 20938;

                std::mem::drop(match_info);
                context.match_info_data_updated();
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuTab {
    name: String,
    elements: Vec<MenuElement>,
    index: usize,
}

impl MenuTab {
    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn get_elements(&self) -> &Vec<MenuElement> {
        &self.elements
    }

    #[allow(dead_code)]
    pub fn get_active(&self) -> &MenuElement {
        &self.elements[self.index]
    }

    pub fn get_active_mut(&mut self) -> &mut MenuElement {
        &mut self.elements[self.index]
    }

    pub fn get_index(&self) -> usize {
        self.index
    }

    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.elements.len();
    }

    pub fn prev(&mut self) {
        self.index = (self.index + self.elements.len() - 1) % self.elements.len();
    }
}

#[derive(Debug, Clone)]
pub struct SettingsMenu {
    tabs: Vec<MenuTab>,
    index: usize,
}

impl SettingsMenu {
    pub fn new(_hw_config: HardwareConfig) -> Self {
        Self {
            tabs: vec![
                MenuTab {
                    name: "Internet".to_string(),
                    elements: vec![MenuElement::IpAddressEth, MenuElement::IpAddressWln],
                    index: 0,
                },
                MenuTab {
                    name: "Update".to_string(),
                    elements: vec![MenuElement::UpdateMainBtn, MenuElement::UpdateRptBtn],
                    index: 0,
                },
                MenuTab {
                    name: "Advertising".to_string(),
                    elements: vec![MenuElement::Advertising],
                    index: 0,
                },
                MenuTab {
                    name: "Exit settings".to_string(),
                    elements: vec![MenuElement::ExitBtn],
                    index: 0,
                },
            ],
            index: 0,
        }
    }

    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.tabs.len();
    }

    pub fn prev(&mut self) {
        self.index = (self.index + self.tabs.len() - 1) % self.tabs.len();
    }

    pub fn get_item(&self) -> &MenuTab {
        &self.tabs[self.index]
    }

    pub fn get_item_mut(&mut self) -> &mut MenuTab {
        &mut self.tabs[self.index]
    }
}
