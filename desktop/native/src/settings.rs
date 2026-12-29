use crate::profile::{DnsMode, Node, ProxyMode};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkMode {
    System,
    Tun,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LanguagePreference {
    #[serde(rename = "system")]
    #[default]
    System,
    #[serde(rename = "zh_CN")]
    SimplifiedChinese,
    #[serde(rename = "zh_TW")]
    TraditionalChinese,
    #[serde(rename = "en")]
    English,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodePreference {
    name: String,
    protocol: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preferences {
    pub network_mode: NetworkMode,
    pub proxy_mode: ProxyMode,
    pub dns_mode: DnsMode,
    pub kill_switch: bool,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub language: LanguagePreference,
    #[serde(default)]
    pub silent_start: bool,
    #[serde(default = "default_auto_update")]
    pub auto_update: bool,
    node: Option<NodePreference>,
}
fn default_auto_update() -> bool {
    true
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            network_mode: NetworkMode::System,
            proxy_mode: ProxyMode::Rule,
            dns_mode: DnsMode::System,
            kill_switch: true,
            theme: ThemeMode::System,
            language: LanguagePreference::System,
            silent_start: false,
            auto_update: true,
            node: None,
        }
    }
}
impl Preferences {
    pub fn selected_id(&self, nodes: &[Node]) -> Option<usize> {
        if nodes.is_empty() {
            return None;
        }
        let Some(pref) = &self.node else {
            return Some(0);
        };
        let mut matches = nodes
            .iter()
            .filter(|n| n.name == pref.name && n.protocol == pref.protocol);
        match (matches.next(), matches.next()) {
            (Some(one), None) => Some(one.id),
            // Snapshot IDs can change after fetch; never select a different
            // node based on a previous numeric ID or an ambiguous label.
            _ => Some(0),
        }
    }
    pub fn select(&mut self, nodes: &[Node], id: usize) -> Result<bool, String> {
        if id == 0 && !nodes.is_empty() {
            self.node = None;
            return Ok(true);
        }
        let node = nodes.iter().find(|n| n.id == id).ok_or("所选节点不存在")?;
        let unique = nodes
            .iter()
            .filter(|n| n.name == node.name && n.protocol == node.protocol)
            .count()
            == 1;
        self.node = if unique {
            Some(NodePreference {
                name: node.name.clone(),
                protocol: node.protocol.clone(),
            })
        } else {
            None
        };
        Ok(unique)
    }
    pub fn load(dir: &Path) -> Result<Self, String> {
        let path = dir.join("network_preferences.json");
        let mut file = match fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(_) => return Err("无法读取网络设置".into()),
        };
        let mut data = Vec::new();
        Read::by_ref(&mut file)
            .take(16_385)
            .read_to_end(&mut data)
            .map_err(|_| "无法读取网络设置")?;
        if data.len() > 16_384 {
            return Err("网络设置文件过大".into());
        }
        serde_json::from_slice(&data).map_err(|_| "网络设置文件无效".into())
    }
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let path = dir.join("network_preferences.json");
        let stage = dir.join(format!(
            "network_preferences-{:016x}.tmp",
            rand::random::<u64>()
        ));
        let data = serde_json::to_vec(self).map_err(|_| "网络设置编码失败")?;
        if data.len() > 16_384 {
            return Err("网络设置文件过大".into());
        }
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&stage)
            .map_err(|_| "无法创建网络设置临时文件")?;
        let result = (|| -> io::Result<()> {
            out.write_all(&data)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&stage, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&stage);
            return Err("无法保存网络设置".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile;
    #[test]
    fn prefs_persist_modes_and_reconcile_nodes_by_identity() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Preferences::load(dir.path()).unwrap();
        assert!(p.kill_switch);
        assert_eq!(p.network_mode, NetworkMode::System);
        let a=profile::parse(br#"{"outbounds":[{"type":"socks","tag":"A","server":"127.0.0.1","server_port":1111},{"type":"socks","tag":"B","server":"127.0.0.1","server_port":2222}]}"#).unwrap();
        p.select(&a, 2).unwrap();
        p.proxy_mode = ProxyMode::Global;
        p.dns_mode = DnsMode::Cloudflare;
        p.network_mode = NetworkMode::Tun;
        p.kill_switch = false;
        p.theme = ThemeMode::Dark;
        p.language = LanguagePreference::English;
        p.silent_start = true;
        p.auto_update = false;
        p.save(dir.path()).unwrap();
        let loaded = Preferences::load(dir.path()).unwrap();
        assert_eq!(loaded, p);
        let b=profile::parse(br#"{"outbounds":[{"type":"socks","tag":"B","server":"127.0.0.1","server_port":2222},{"type":"socks","tag":"A","server":"127.0.0.1","server_port":1111}]}"#).unwrap();
        assert_eq!(loaded.selected_id(&b), Some(1));
        let ambiguous=profile::parse(br#"{"outbounds":[{"type":"socks","tag":"B","server":"127.0.0.1","server_port":1111},{"type":"socks","tag":"B","server":"127.0.0.1","server_port":2222}]}"#).unwrap();
        assert_eq!(loaded.selected_id(&ambiguous), Some(0));
        let mut duplicate = loaded.clone();
        assert!(!duplicate.select(&ambiguous, 2).unwrap());
        assert_eq!(duplicate.selected_id(&b), Some(0));
        assert_eq!(loaded.selected_id(&[]), None);
        p.select(&a, 0).unwrap();
        p.save(dir.path()).unwrap();
        assert_eq!(
            Preferences::load(dir.path()).unwrap().selected_id(&b),
            Some(0)
        );
        fs::write(dir.path().join("network_preferences.json"), "{").unwrap();
        assert!(Preferences::load(dir.path()).is_err());
    }
}
