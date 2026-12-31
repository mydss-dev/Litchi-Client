//! Adapt the audited shared profile, not a second subscription parser.
use std::path::Path;
use serde_json::{Value, json};
use litchi_native::profile::{self, Node, DnsMode, ProxyMode};
pub fn build(
    dir: &Path, nodes: &[Node], selected: usize, mixed: u16, controller: u16,
    secret: &str, mode: ProxyMode, dns: DnsMode, local_dns: Option<&str>,
) -> Result<Value, String> {
    let mut config = profile::build(nodes, selected, mixed, controller, secret, mode, dns, local_dns, false)?;
    let path = dir.join("rule_sets");
    std::fs::create_dir_all(&path).map_err(|_| "无法创建规则目录")?;
    for (name, contents) in [
        ("geosite-cn.srs", include_bytes!("../../../assets/rule_sets/geosite-cn.srs").as_slice()),
        ("geoip-cn.srs", include_bytes!("../../../assets/rule_sets/geoip-cn.srs").as_slice()),
    ] {
        std::fs::write(path.join(name), contents).map_err(|_| "规则文件写入失败")?;
    }
    for rule in config["route"]["rule_set"].as_array_mut().ok_or("规则配置损坏")? {
        let name = rule["path"].as_str().and_then(|v| Path::new(v).file_name()).ok_or("规则路径无效")?;
        rule["path"] = json!(path.join(name).to_str().ok_or("规则路径无效")?);
    }
    config["experimental"]["cache_file"]["path"] = json!(dir.join("sing-box.db").to_str().ok_or("缓存路径无效")?);
    config["inbounds"].as_array_mut().ok_or("入口配置损坏")?.push(json!({
        "type": "tun", "tag": "tun-in", "address": ["172.19.0.1/30", "fdfe:dcba:9876::1/126"],
        "mtu": 1500, "auto_route": true, "strict_route": true, "stack": "system"
    }));
    Ok(config)
}
