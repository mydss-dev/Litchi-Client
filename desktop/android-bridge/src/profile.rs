//! Adapt the audited shared profile, not a second subscription parser.
use std::path::Path;
use serde_json::{Value, json};
use litchi_native::profile::{self, Node, DnsMode, ProxyMode};
pub fn build(
    dir: &Path, nodes: &[Node], selected: usize, mixed: u16, controller: u16,
    secret: &str, mode: ProxyMode, dns: DnsMode, local_dns: Option<&str>,
) -> Result<Value, String> {
    build_inner(dir, nodes, selected, mixed, controller, secret, mode, dns, local_dns, true)
}
pub fn build_probe(dir: &Path, nodes: &[Node], mixed: u16, controller: u16, secret: &str) -> Result<Value, String> {
    let mut config=build_inner(dir,nodes,nodes.first().ok_or("没有可测速节点")?.id,mixed,controller,secret,
        ProxyMode::Global,DnsMode::System,None,false)?;
    // Probe exposes no unnecessary mixed listener and creates no VPN routes.
    config["inbounds"]=json!([]);
    Ok(config)
}
fn build_inner(dir: &Path, nodes: &[Node], selected: usize, mixed: u16, controller: u16,
    secret: &str, mode: ProxyMode, dns: DnsMode, local_dns: Option<&str>, tun: bool) -> Result<Value,String> {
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
    if tun { config["inbounds"].as_array_mut().ok_or("入口配置损坏")?.push(json!({
        "type": "tun", "tag": "tun-in", "address": ["172.19.0.1/30", "fdfe:dcba:9876::1/126"],
        "mtu": 1500, "auto_route": true, "strict_route": true, "stack": "system"
    })); }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dual_stack_vpn_and_read_only_offline_probe_use_same_credentials() {
        let dir=std::env::temp_dir().join(format!("litchi-profile-test-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&dir);
        let nodes=profile::parse(br#"{"outbounds":[{"type":"vless","tag":"fixture","server":"example.org","server_port":443,"uuid":"secret-fixture","tls":{"enabled":true,"insecure":true}}]}"#).unwrap();
        let vpn=build(&dir,&nodes,1,7891,7892,"controller-secret",ProxyMode::Rule,DnsMode::System,None).unwrap();
        let tun=vpn["inbounds"].as_array().unwrap().iter().find(|v|v["type"]=="tun").unwrap();
        assert_eq!(tun["address"],json!(["172.19.0.1/30","fdfe:dcba:9876::1/126"]));
        assert_eq!(tun["auto_route"],true);
        assert_eq!(tun["strict_route"],true);
        assert_eq!(vpn["outbounds"][0]["uuid"],"secret-fixture");
        assert!(vpn["outbounds"][0]["tls"].get("insecure").is_none());
        assert!(!serde_json::to_string(&nodes).unwrap().contains("secret-fixture"));
        let probe=build_probe(&dir,&nodes,7891,7892,"controller-secret").unwrap();
        assert_eq!(probe["inbounds"],json!([]));
        assert_eq!(probe["outbounds"][0],vpn["outbounds"][0]);
        assert!(Path::new(vpn["route"]["rule_set"][0]["path"].as_str().unwrap()).is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
