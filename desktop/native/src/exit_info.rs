//! Observe the actual HTTP exit through Litchi's active local proxy.
//! No system/direct fallback, credentials, or panel data are sent.
use reqwest::{blocking::Client, Proxy, redirect::Policy};
use serde::{Deserialize, Serialize};
use std::{io::Read, net::IpAddr, time::Duration};

const V4: &str = "https://api.ipify.org?format=json";
const V6: &str = "https://api6.ipify.org?format=json";
const LOCATION: &str = "https://ipinfo.io/";

#[derive(Debug, Serialize)]
pub struct ExitInfo {
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub country: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub ipv4_error: Option<String>,
    pub ipv6_error: Option<String>,
    pub location_error: Option<String>,
}

#[derive(Deserialize)]
struct IpResponse { ip: String }
#[derive(Deserialize)]
struct GeoResponse {
    ip: String,
    country: Option<String>,
    region: Option<String>,
    city: Option<String>,
}

fn proxy_client(port: u16) -> Result<Client, String> {
    if port == 0 { return Err("本地代理端口无效".into()); }
    Client::builder()
        .no_proxy()
        .proxy(Proxy::all(format!("http://127.0.0.1:{port}")).map_err(|e| e.to_string())?)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(7))
        .build()
        .map_err(|e| e.to_string())
}

fn read_json<T: serde::de::DeserializeOwned>(client: &Client, url: &str) -> Result<T, String> {
    let response = client.get(url).header("Accept", "application/json")
        .send().map_err(|e| e.without_url().to_string())?;
    if !response.status().is_success() { return Err(format!("HTTP {}", response.status())); }
    let mut bytes = Vec::new();
    response.take(16385).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > 16384 { return Err("响应过大".into()); }
    serde_json::from_slice(&bytes).map_err(|_| "IP 检测响应格式无效".into())
}

fn parse_ip(raw: &str, ipv6: bool) -> Result<IpAddr, String> {
    let ip = raw.parse::<IpAddr>().map_err(|_| "IP 地址无效".to_string())?;
    if ip.is_ipv6() != ipv6 || ip.is_loopback() || ip.is_unspecified() {
        return Err("IP 地址类型不匹配".into());
    }
    Ok(ip)
}

fn probe(client: &Client, url: &str, ipv6: bool) -> Result<IpAddr, String> {
    parse_ip(&read_json::<IpResponse>(client, url)?.ip, ipv6)
}

fn verified_geo(geo: GeoResponse, expected: IpAddr) -> Result<GeoResponse, String> {
    if geo.ip.parse::<IpAddr>().ok() != Some(expected) {
        return Err("归属地响应与已检测的 IP 不一致".into());
    }
    Ok(geo)
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.map(|x| x.trim().chars().take(96).collect::<String>()).filter(|x| !x.is_empty())
}

pub fn query(port: u16) -> Result<ExitInfo, String> {
    let client = proxy_client(port)?;
    let (v4, v6) = std::thread::scope(|scope| {
        let v4 = scope.spawn(|| probe(&client, V4, false));
        let v6 = scope.spawn(|| probe(&client, V6, true));
        (v4.join().unwrap_or_else(|_| Err("IPv4 检测失败".into())),
         v6.join().unwrap_or_else(|_| Err("IPv6 检测失败".into())))
    });
    let ip = v4.as_ref().ok().or_else(|| v6.as_ref().ok()).copied();
    let geo = ip.ok_or_else(|| "没有可定位的出口 IP".to_string()).and_then(|ip| {
        let result: GeoResponse = read_json(&client, &format!("{LOCATION}{ip}/json"))?;
        verified_geo(result, ip)
    });
    let location_error = geo.as_ref().err().cloned();
    let (country, region, city) = match geo {
        Ok(g) => (non_empty(g.country), non_empty(g.region), non_empty(g.city)),
        Err(_) => (None, None, None),
    };
    Ok(ExitInfo {
        ipv4: v4.as_ref().ok().map(ToString::to_string),
        ipv6: v6.as_ref().ok().map(ToString::to_string),
        country, region, city,
        ipv4_error: v4.err(),
        ipv6_error: v6.err(),
        location_error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_address_family_and_matching_location() {
        assert!(parse_ip("203.0.113.24", false).is_ok());
        assert!(parse_ip("2001:db8::24", true).is_ok());
        assert!(parse_ip("2001:db8::24", false).is_err());
        assert!(parse_ip("127.0.0.1", false).is_err());
        assert!(parse_ip("https://example.invalid", false).is_err());
        let geo = GeoResponse { ip: "203.0.113.25".into(), city: Some("Wrong".into()), region: None, country: None };
        assert!(verified_geo(geo, "203.0.113.24".parse().unwrap()).is_err());
    }
    #[test]
    fn rejects_failed_local_proxy_without_direct_fallback() {
        use std::io::{BufRead, BufReader, Write};
        use std::time::Instant;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let worker = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(8);
            loop {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                        let mut line = String::new();
                        BufReader::new(&stream).read_line(&mut line).unwrap();
                        stream.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
                        return line;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                    Err(e) => panic!("no explicit local proxy connection: {e}"),
                }
            }
        });
        let client = proxy_client(port).unwrap();
        assert!(probe(&client, V4, false).is_err());
        assert!(worker.join().unwrap().starts_with("CONNECT api.ipify.org:443 "));
    }
}
