use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

const MAX_PROFILE: usize = 4 * 1024 * 1024;
const PROTOCOLS: &[&str] = &[
    "vmess",
    "vless",
    "trojan",
    "shadowsocks",
    "hysteria",
    "hysteria2",
    "tuic",
    "anytls",
    "socks",
    "http",
    "wireguard",
    "ssh",
];

#[derive(Serialize, Clone)]
pub struct Node {
    pub id: usize,
    pub name: String,
    pub protocol: String,
    pub tags: Option<Vec<String>>,
    #[serde(skip)]
    pub outbound: Value,
}

/// Import only native proxy outbounds, not server-generated inbounds or routes.
pub fn parse(body: &[u8]) -> Result<Vec<Node>, String> {
    if body.len() > MAX_PROFILE {
        return Err("订阅数据过大".into());
    }
    let v: Value = serde_json::from_slice(body).map_err(|_| "订阅不是有效的 sing-box JSON")?;
    let list = v
        .get("outbounds")
        .and_then(Value::as_array)
        .ok_or("订阅缺少节点列表")?;
    let mut nodes = Vec::new();
    for value in list {
        if nodes.len() >= 5000 {
            break;
        }
        let Some(type_) = value.get("type").and_then(Value::as_str) else {
            continue;
        };
        if !PROTOCOLS.contains(&type_) {
            continue;
        }
        let Some(tag) = value
            .get("tag")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        else {
            continue;
        };
        if !value
            .get("server")
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty())
        {
            continue;
        }
        let port = value
            .get("server_port")
            .and_then(Value::as_u64)
            .is_some_and(|p| p > 0 && p <= 65535);
        let range = value
            .get("server_ports")
            .and_then(Value::as_array)
            .is_some_and(|p| !p.is_empty());
        if !port && !range {
            continue;
        }
        nodes.push(Node {
            id: nodes.len() + 1,
            name: tag.trim().into(),
            protocol: type_.into(),
            tags: None,
            outbound: value.clone(),
        });
    }
    if nodes.is_empty() {
        return Err("订阅中没有受支持的可用节点".into());
    }
    Ok(nodes)
}

/// User server metadata is display-only; subscription IDs are not backend IDs.
#[derive(serde::Deserialize)]
pub struct NodeMetadata {
    pub name: String,
    #[serde(rename = "type")]
    pub protocol: String,
    pub tags: Vec<String>,
}

/// Rust-Xboard returns no host/port here, so duplicate name+protocol is ambiguous.
pub fn apply_metadata(nodes: &mut [Node], metadata: &[NodeMetadata]) {
    // The panel reports both Hysteria versions as "hysteria". It does not
    // currently identify the version in server/fetch, so normalize only this
    // known alias, including ambiguity checks across versions.
    fn metadata_protocol(protocol: &str) -> &str {
        if protocol == "hysteria2" { "hysteria" } else { protocol }
    }
    let mut counts = HashMap::new();
    for node in nodes.iter() {
        *counts.entry((node.name.trim().to_owned(), metadata_protocol(&node.protocol).to_owned())).or_insert(0usize) += 1;
    }
    let mut records = HashMap::new();
    for m in metadata {
        records.entry((m.name.trim(), metadata_protocol(&m.protocol))).or_insert_with(Vec::new).push(m);
    }
    for node in nodes {
        node.tags = None;
        if counts.get(&(node.name.trim().to_owned(), metadata_protocol(&node.protocol).to_owned())) != Some(&1) {
            continue;
        }
        if let Some(matches) = records.get(&(node.name.trim(), metadata_protocol(&node.protocol))) {
            if matches.len() == 1 {
                let mut seen = HashSet::new();
                node.tags = Some(matches[0].tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty() && seen.insert(*t)).take(8).map(str::to_owned).collect());
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsMode {
    System,
    Google,
    Cloudflare,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    Rule,
    Global,
    Direct,
}

impl ProxyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rule => "rule",
            Self::Global => "global",
            Self::Direct => "direct",
        }
    }
    pub fn from_core(v: &str) -> Result<Self, String> {
        match v.to_ascii_lowercase().as_str() {
            "rule" => Ok(Self::Rule),
            "global" => Ok(Self::Global),
            "direct" => Ok(Self::Direct),
            _ => Err("核心代理模式无效".into()),
        }
    }
}

/// Main core configuration, ported from SingBoxConfig. Windows TUN remains a separate service.
pub fn build(
    nodes: &[Node],
    selected_id: usize,
    mixed: u16,
    clash: u16,
    secret: &str,
    proxy: ProxyMode,
    dns: DnsMode,
    local_dns: Option<&str>,
    allow_insecure: bool,
) -> Result<Value, String> {
    if mixed == 0 || clash == 0 || mixed == clash || secret.is_empty() {
        return Err("本地端口或控制凭据无效".into());
    }
    if nodes.is_empty() || (selected_id != 0 && !nodes.iter().any(|n| n.id == selected_id)) {
        return Err("选中的节点不存在".into());
    }
    let mut tags = Vec::new();
    let mut outbounds = Vec::new();
    let mut seen = HashSet::new();
    for node in nodes {
        if !seen.insert(node.id) {
            return Err("节点 ID 重复".into());
        }
        let tag = format!("node-{}", node.id);
        let mut value = node.outbound.clone();
        let map = value.as_object_mut().ok_or("节点格式错误")?;
        map.insert("tag".into(), json!(tag));
        map.remove("domain_resolver");
        map.remove("_litchi_format");
        if !allow_insecure {
            if let Some(tls) = map.get_mut("tls").and_then(Value::as_object_mut) {
                tls.remove("insecure");
            }
        }
        tags.push(tag);
        outbounds.push(value);
    }
    let mut selection = vec!["auto".to_owned()];
    selection.extend(tags.clone());
    outbounds.extend([
        json!({"type":"urltest","tag":"auto","outbounds":tags,"url":"https://www.gstatic.com/generate_204","interval":"10m","tolerance":50}),
        json!({"type":"selector","tag":"proxy","outbounds":selection,"default":if selected_id==0 {"auto".to_owned()} else {format!("node-{selected_id}")}}),
        json!({"type":"direct","tag":"direct"}),
        json!({"type":"block","tag":"block"}),
    ]);
    let local = match local_dns {
        // Remote DNS transports have a direct dialer by default. The pinned
        // sing-box rejects detour to its empty direct outbound at Start
        // (common/dialer/detour.go). Physical DNS must omit that detour.
        Some(server) => json!({"type":"udp","tag":"dns-local","server":server}),
        None => json!({"type":"local","tag":"dns-local"}),
    };
    let mut servers = match dns {
        DnsMode::System => vec![],
        DnsMode::Google => vec![
            json!({"type":"https","tag":"dns-remote","server":"dns.google","server_port":443,"path":"/dns-query","tls":{"enabled":true,"server_name":"dns.google"},"detour":"proxy"}),
        ],
        DnsMode::Cloudflare => vec![
            json!({"type":"https","tag":"dns-remote","server":"1.1.1.1","server_port":443,"path":"/dns-query","tls":{"enabled":true,"server_name":"cloudflare-dns.com"},"detour":"proxy"}),
        ],
    };
    servers.push(local);
    let mode = proxy.as_str();
    Ok(json!({
        "log":{"level":"warn","timestamp":true},
        "dns":{"servers":servers,"final":servers[0]["tag"],"strategy":"ipv4_only","reverse_mapping":true,"rules":[{"rule_set":["geosite-cn"],"server":"dns-local"}]},
        "inbounds":[{"type":"mixed","tag":"mixed-in","listen":"127.0.0.1","listen_port":mixed}],
        "outbounds":outbounds,
        "route":{
            "auto_detect_interface":true,
            "default_domain_resolver":{"server":"dns-local","strategy":"ipv4_only"},
            "rule_set":[
                {"type":"local","tag":"geosite-cn","format":"binary","path":"rule_sets/geosite-cn.srs"},
                {"type":"local","tag":"geoip-cn","format":"binary","path":"rule_sets/geoip-cn.srs"}
            ],
            "rules":[{"action":"sniff"},{"protocol":"dns","action":"hijack-dns"},{"ip_cidr":["198.18.0.0/15"],"outbound":"block"},{"clash_mode":"direct","outbound":"direct"},{"clash_mode":"global","outbound":"proxy"},{"rule_set":["geosite-cn","geoip-cn"],"outbound":"direct"},{"ip_is_private":true,"outbound":"direct"}],
            "final":"proxy"
        },
        "experimental":{"clash_api":{"external_controller":format!("127.0.0.1:{clash}"),"secret":secret,"default_mode":mode},"cache_file":{"enabled":true,"path":"sing-box.db","store_fakeip":false}}
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_only_decorates_unambiguous_subscription_nodes() {
        let mut nodes = parse(br#"{"outbounds":[{"type":"vless","tag":"HK","server":"host-a","server_port":443},{"type":"vless","tag":"Duplicate","server":"host-b","server_port":443},{"type":"vless","tag":"Duplicate","server":"host-c","server_port":443},{"type":"trojan","tag":"JP","server":"host-d","server_port":443},{"type":"vless","tag":"No tags","server":"host-e","server_port":443}]}"#).unwrap();
        let metadata: Vec<NodeMetadata> = serde_json::from_value(json!([
            {"id":99,"type":"vless","name":"HK","tags":["Media"," Media ","Native"],"rate":4},
            {"id":98,"type":"vless","name":"Duplicate","tags":["Wrong"]},
            {"id":97,"type":"vless","name":"JP","tags":["Wrong protocol"]},
            {"id":96,"type":"vless","name":"No tags","tags":[]},
            {"id":95,"type":"vless","name":"Metadata only","tags":["Not connectable"]}
        ])).unwrap();
        let originals: Vec<_> = nodes.iter().map(|n| n.outbound.clone()).collect();
        apply_metadata(&mut nodes, &metadata);
        assert_eq!(nodes.len(), 5);
        assert_eq!(nodes[0].id, 1);
        assert_eq!(nodes[0].tags, Some(vec!["Media".into(),"Native".into()]));
        assert!(nodes[1].tags.is_none());
        assert!(nodes[2].tags.is_none());
        assert!(nodes[3].tags.is_none());
        assert_eq!(nodes[4].tags, Some(vec![]));
        assert_eq!(nodes.iter().map(|n| n.outbound.clone()).collect::<Vec<_>>(), originals);
    }

    #[test]
    fn metadata_maps_hysteria_version_without_guessing_duplicate_names() {
        let mut nodes = parse(br#"{"outbounds":[{"type":"hysteria2","tag":"HK","server":"host-a","server_port":443},{"type":"hysteria","tag":"Same","server":"host-b","server_port":443},{"type":"hysteria2","tag":"Same","server":"host-c","server_port":443}]}"#).unwrap();
        let metadata: Vec<NodeMetadata> = serde_json::from_value(json!([
            {"type":"hysteria","name":"HK","tags":["QUIC"]},
            {"type":"hysteria","name":"Same","tags":["Ambiguous"]}
        ])).unwrap();
        let original = nodes[0].outbound.clone();
        apply_metadata(&mut nodes, &metadata);
        assert_eq!(nodes[0].tags, Some(vec!["QUIC".into()]));
        assert!(nodes[1].tags.is_none() && nodes[2].tags.is_none());
        assert_eq!(nodes[0].outbound, original);
    }
    #[test]
    fn native_profile_preserves_real_fields_and_strips_panel_policy() {
        let nodes = parse(br#"{"outbounds":[{"type":"direct","tag":"direct"},{"type":"vless","tag":"Japan","server":"example.org","server_port":443,"uuid":"synthetic","flow":"xtls-rprx-vision","domain_resolver":"panel-dns","tls":{"enabled":true,"insecure":true,"reality":{"enabled":true,"public_key":"fixture"}}},{"type":"unknown","tag":"bad","server":"x","server_port":123}]}"#).unwrap();
        assert_eq!(nodes.len(), 1);
        let c = build(
            &nodes,
            1,
            7890,
            9090,
            "fixture",
            ProxyMode::Rule,
            DnsMode::System,
            None,
            false,
        )
        .unwrap();
        let auto = build(
            &nodes,
            0,
            7890,
            9090,
            "fixture",
            ProxyMode::Rule,
            DnsMode::System,
            None,
            false,
        )
        .unwrap();
        assert_eq!(
            auto["outbounds"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["tag"] == "proxy")
                .unwrap()["default"],
            "auto"
        );
        for (dns, server, sni) in [
            (DnsMode::Google, "dns.google", "dns.google"),
            (DnsMode::Cloudflare, "1.1.1.1", "cloudflare-dns.com"),
        ] {
            let d = build(
                &nodes,
                1,
                7890,
                9090,
                "fixture",
                ProxyMode::Global,
                dns,
                Some("192.0.2.53"),
                false,
            )
            .unwrap();
            assert_eq!(d["dns"]["final"], "dns-remote");
            assert_eq!(d["dns"]["servers"][0]["server"], server);
            assert_eq!(d["dns"]["servers"][0]["tls"]["server_name"], sni);
            assert_eq!(d["dns"]["servers"][0]["detour"], "proxy");
            assert_eq!(d["dns"]["servers"][1]["server"], "192.0.2.53");
            assert!(d["dns"]["servers"][1].get("detour").is_none());
            assert_eq!(d["experimental"]["clash_api"]["default_mode"], "global");
        }
        assert_eq!(c["outbounds"][0]["flow"], "xtls-rprx-vision");
        assert_eq!(c["outbounds"][0]["tls"]["reality"]["public_key"], "fixture");
        assert!(c["outbounds"][0].get("domain_resolver").is_none());
        assert!(c["outbounds"][0]["tls"].get("insecure").is_none());
        assert_eq!(c["inbounds"][0]["listen"], "127.0.0.1");
        assert_eq!(c["inbounds"].as_array().unwrap().len(), 1);
        assert_eq!(c["route"]["rules"][2]["ip_cidr"][0], "198.18.0.0/15");
        assert!(!serde_json::to_string(&nodes).unwrap().contains("synthetic"));
        assert!(
            build(
                &nodes,
                2,
                7890,
                9090,
                "fixture",
                ProxyMode::Rule,
                DnsMode::System,
                None,
                false
            )
            .is_err()
        );
    }
    #[test]
    fn rejects_malformed_and_empty_profiles() {
        assert!(parse(b"not JSON").is_err());
        assert!(parse(br#"{"outbounds":[]}"#).is_err());
        assert!(
            parse(
                br#"{"outbounds":[{"type":"vless","tag":"x","server":"x","server_port":65536}]}"#
            )
            .is_err()
        );
    }
}
