use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

const SSDP_ADDR: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900));
const SSDP_SEARCH_TARGETS: &[&str] = &[
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
    "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
    "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
];

const SUPPORTED_SERVICES: &[&str] = &[
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
];

const LEASE_SECS: u32 = 3600;
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_XML_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortProto {
    Tcp,
    Udp,
}

impl PortProto {
    pub fn as_str(self) -> &'static str {
        match self {
            PortProto::Tcp => "TCP",
            PortProto::Udp => "UDP",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PortSpec {
    pub port: u16,
    pub proto: PortProto,
    pub description: &'static str,
}

#[derive(Debug, Clone)]
pub struct PortForwardResult {
    pub mapped_tcp: bool,
    pub mapped_udp: bool,
    pub external_ip: Option<String>,
    pub behind_cgnat: bool,
    pub detail: String,
    pub detail_en: String,
}

#[derive(Debug, Clone)]
struct UpnpService {
    service_type: String,
    control_url: HttpUrl,
    local_ip: Ipv4Addr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpUrl {
    host: String,
    port: u16,
    path: String,
}

impl HttpUrl {
    fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.len() <= 7
            || !trimmed[..7].eq_ignore_ascii_case("http://")
            || trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return None;
        }
        let rest = &trimmed[7..];
        let (host_port, path) = match rest.find('/') {
            Some(idx) => (&rest[..idx], &rest[idx..]),
            None => (rest, "/"),
        };
        if host_port.is_empty() || host_port.contains('@') {
            return None;
        }
        let (host, port) = if let Some((h, p)) = host_port.rsplit_once(':') {
            let parsed_port: u16 = p.parse().ok()?;
            (h.to_string(), parsed_port)
        } else {
            (host_port.to_string(), 80)
        };
        if host.is_empty() {
            return None;
        }
        Some(Self {
            host,
            port,
            path: path.to_string(),
        })
    }

    fn join(&self, rel: &str) -> Option<Self> {
        let r = rel.trim();
        if r.is_empty() || r.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return None;
        }
        if r.len() > 7 && r[..7].eq_ignore_ascii_case("http://") {
            return Self::parse(r);
        }
        let path = if r.starts_with('/') {
            r.to_string()
        } else {
            let base_dir = match self.path.rfind('/') {
                Some(i) => &self.path[..=i],
                None => "/",
            };
            format!("{base_dir}{r}")
        };
        Some(Self {
            host: self.host.clone(),
            port: self.port,
            path,
        })
    }

    fn is_lan_ipv4(&self) -> bool {
        self.host
            .parse::<Ipv4Addr>()
            .ok()
            .is_some_and(|ip| ip.is_private() || ip.is_link_local())
    }

    fn host_header(&self) -> String {
        if self.port == 80 {
            self.host.clone()
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

pub fn is_private_or_cgnat_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        // RFC 6598 Carrier-Grade NAT: 100.64.0.0/10
        || (o[0] == 100 && (64..=127).contains(&o[1]))
}

fn parse_ssdp_location(packet: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(packet).ok()?;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case("location")
        {
            let loc = v.trim();
            if loc.len() > 7 && loc[..7].eq_ignore_ascii_case("http://") {
                return Some(loc.to_string());
            }
        }
    }
    None
}

async fn local_ipv4_for_peer(peer: SocketAddr) -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))
        .await
        .ok()?;
    sock.connect(peer).await.ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if !v4.is_unspecified() && !v4.is_loopback() => Some(v4),
        _ => None,
    }
}

fn decode_chunked_body(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut pos = 0usize;
    while pos < raw.len() {
        let Some(rel_crlf) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = &raw[pos..pos + rel_crlf];
        let size_str = std::str::from_utf8(size_line)
            .ok()
            .and_then(|s| s.split(';').next())
            .map(str::trim)
            .unwrap_or("");
        let Ok(chunk_len) = usize::from_str_radix(size_str, 16) else {
            break;
        };
        pos += rel_crlf + 2;
        if chunk_len == 0 {
            break;
        }
        let end = pos.saturating_add(chunk_len).min(raw.len());
        out.extend_from_slice(&raw[pos..end]);
        pos = end.saturating_add(2);
    }
    out
}

async fn http_request(
    method: &str,
    url: &HttpUrl,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Option<(u16, String)> {
    let addr = format!("{}:{}", url.host, url.port);
    let mut stream = tokio::time::timeout(HTTP_TIMEOUT, TcpStream::connect(&addr))
        .await
        .ok()?
        .ok()?;

    let body_bytes = body.unwrap_or(&[]);
    let mut req = format!(
        "{method} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nUser-Agent: MqTorrent\r\n",
        url.path,
        url.host_header()
    );
    for (k, v) in extra_headers {
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    if !body_bytes.is_empty() {
        req.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
    }
    req.push_str("\r\n");

    tokio::time::timeout(HTTP_TIMEOUT, async {
        stream.write_all(req.as_bytes()).await?;
        if !body_bytes.is_empty() {
            stream.write_all(body_bytes).await?;
        }
        stream.flush().await
    })
    .await
    .ok()?
    .ok()?;

    let mut resp_buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let read_res = tokio::time::timeout(HTTP_TIMEOUT, async {
        loop {
            let n = stream.read(&mut tmp).await?;
            if n == 0 {
                break;
            }
            let take = n.min(MAX_XML_BYTES.saturating_sub(resp_buf.len()));
            resp_buf.extend_from_slice(&tmp[..take]);
            if resp_buf.len() >= MAX_XML_BYTES {
                break;
            }
        }
        Ok::<(), std::io::Error>(())
    })
    .await;
    if read_res.is_err() && resp_buf.is_empty() {
        return None;
    }

    let header_end = resp_buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let header_text = std::str::from_utf8(&resp_buf[..header_end]).ok()?;
    let status_line = header_text.lines().next()?;
    let status_code: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    let is_chunked = header_text.lines().any(|l| {
        l.split_once(':').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
        })
    });
    let raw_body = &resp_buf[header_end + 4..];
    let decoded = if is_chunked {
        decode_chunked_body(raw_body)
    } else {
        raw_body.to_vec()
    };
    let body_text = String::from_utf8_lossy(&decoded).into_owned();
    Some((status_code, body_text))
}

fn extract_xml_tag_value(xml: &str, tag_name: &str) -> Option<String> {
    let lower = xml.to_ascii_lowercase();
    let needle = tag_name.to_ascii_lowercase();
    let mut scan = 0usize;
    while let Some(lt) = lower[scan..].find('<') {
        let start = scan + lt;
        let Some(gt_rel) = lower[start + 1..].find('>') else {
            break;
        };
        let gt = start + 1 + gt_rel;
        let tag_inner = lower[start + 1..gt].trim();
        let raw_name = tag_inner.split_whitespace().next().unwrap_or("");
        let stripped = raw_name.rsplit(':').next().unwrap_or(raw_name);
        if stripped == needle && !tag_inner.ends_with('/') {
            let content_start = gt + 1;
            // Find matching closing tag </...tag_name>
            let mut close_scan = content_start;
            while let Some(clt) = lower[close_scan..].find("</") {
                let cstart = close_scan + clt;
                let Some(cgt_rel) = lower[cstart + 2..].find('>') else {
                    break;
                };
                let cgt = cstart + 2 + cgt_rel;
                let close_raw = lower[cstart + 2..cgt].trim();
                let close_stripped = close_raw.rsplit(':').next().unwrap_or(close_raw);
                if close_stripped == needle {
                    return Some(xml[content_start..cstart].trim().to_string());
                }
                close_scan = cgt + 1;
            }
        }
        scan = gt + 1;
    }
    None
}

fn parse_upnp_services_from_xml(xml: &str, location_url: &HttpUrl) -> Vec<(String, HttpUrl)> {
    let base_url = extract_xml_tag_value(xml, "URLBase")
        .and_then(|u| HttpUrl::parse(&u))
        .unwrap_or_else(|| location_url.clone());

    let lower = xml.to_ascii_lowercase();
    let mut found = Vec::new();
    let mut scan = 0usize;

    while let Some(lt) = lower[scan..].find('<') {
        let s_start = scan + lt;
        let Some(gt_rel) = lower[s_start + 1..].find('>') else {
            break;
        };
        let gt = s_start + 1 + gt_rel;
        let tag_inner = lower[s_start + 1..gt].trim();
        let raw_name = tag_inner.split_whitespace().next().unwrap_or("");
        let stripped = raw_name.rsplit(':').next().unwrap_or(raw_name);
        if stripped != "service" || tag_inner.ends_with('/') {
            scan = gt + 1;
            continue;
        }
        let Some(end_rel) = lower[gt + 1..].find("</").and_then(|mut rel| {
            // Find matching </service> or </ns:service> closing tag.
            loop {
                let pos = gt + 1 + rel;
                let close_gt_rel = lower[pos + 2..].find('>')?;
                let close_tag = lower[pos + 2..pos + 2 + close_gt_rel].trim();
                let close_name = close_tag.rsplit(':').next().unwrap_or(close_tag);
                if close_name == "service" {
                    return Some((pos - s_start) + 2 + close_gt_rel + 1);
                }
                let next_start = pos + 2 + close_gt_rel + 1;
                let next_rel = lower[next_start..].find("</")?;
                rel = (next_start - (gt + 1)) + next_rel;
            }
        }) else {
            break;
        };
        let block = &xml[s_start..s_start + end_rel];
        if let (Some(stype), Some(ctrl)) = (
            extract_xml_tag_value(block, "serviceType"),
            extract_xml_tag_value(block, "controlURL"),
        ) && SUPPORTED_SERVICES
            .iter()
            .any(|s| s.eq_ignore_ascii_case(stype.trim()))
            && let Some(resolved) = base_url.join(&ctrl)
            && !found.iter().any(|(t, u): &(String, HttpUrl)| t == &stype && u == &resolved)
        {
            found.push((stype.trim().to_string(), resolved));
        }
        scan = s_start + end_rel;
    }

    // Prefer WANIPConnection:2 > WANIPConnection:1 > WANPPPConnection:1
    found.sort_by_key(|(stype, _)| {
        SUPPORTED_SERVICES
            .iter()
            .position(|s| s.eq_ignore_ascii_case(stype))
            .unwrap_or(usize::MAX)
    });
    found
}

async fn discover_upnp_services() -> Vec<UpnpService> {
    let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)).await else {
        return Vec::new();
    };

    for st in SSDP_SEARCH_TARGETS {
        let req = format!(
            "M-SEARCH * HTTP/1.1\r\n\
             HOST: 239.255.255.250:1900\r\n\
             MAN: \"ssdp:discover\"\r\n\
             MX: 2\r\n\
             ST: {st}\r\n\
             \r\n"
        );
        let _ = sock.send_to(req.as_bytes(), SSDP_ADDR).await;
    }

    let mut locations: Vec<(String, SocketAddr)> = Vec::new();
    let mut seen_locs: HashSet<String> = HashSet::new();
    let deadline = tokio::time::Instant::now() + Duration::from_millis(2200);
    let mut buf = [0u8; 4096];

    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, sock.recv_from(&mut buf)).await {
            Ok(Ok((n, src))) => {
                if let Some(loc) = parse_ssdp_location(&buf[..n])
                    && seen_locs.insert(loc.clone())
                {
                    locations.push((loc, src));
                }
            }
            _ => break,
        }
    }

    let mut services = Vec::new();
    for (loc, src) in locations {
        let Some(loc_url) = HttpUrl::parse(&loc) else {
            continue;
        };
        // Reject SSRF/spoofed SSDP responses pointing to loopback or external public hosts;
        // only contact the private/LAN IPv4 router that actually replied to M-SEARCH.
        let src_matches = match src.ip() {
            IpAddr::V4(src_v4) => loc_url.is_lan_ipv4() && loc_url.host == src_v4.to_string(),
            IpAddr::V6(_) => false,
        };
        if !src_matches {
            continue;
        }
        let Some((status, xml)) = http_request("GET", &loc_url, &[], None).await else {
            continue;
        };
        if !(200..300).contains(&status) {
            continue;
        }
        let Some(local_ip) = local_ipv4_for_peer(src).await else {
            continue;
        };
        for (stype, control_url) in parse_upnp_services_from_xml(&xml, &loc_url) {
            if !control_url.is_lan_ipv4() {
                continue;
            }
            services.push(UpnpService {
                service_type: stype,
                control_url,
                local_ip,
            });
        }
    }
    services
}

async fn soap_add_port_mapping(svc: &UpnpService, spec: PortSpec, lease_secs: u32) -> Result<(), u16> {
    let body = format!(
        r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
  <s:Body>
    <u:AddPortMapping xmlns:u="{}">
      <NewRemoteHost></NewRemoteHost>
      <NewExternalPort>{}</NewExternalPort>
      <NewProtocol>{}</NewProtocol>
      <NewInternalPort>{}</NewInternalPort>
      <NewInternalClient>{}</NewInternalClient>
      <NewEnabled>1</NewEnabled>
      <NewPortMappingDescription>{}</NewPortMappingDescription>
      <NewLeaseDuration>{}</NewLeaseDuration>
    </u:AddPortMapping>
  </s:Body>
</s:Envelope>"#,
        svc.service_type,
        spec.port,
        spec.proto.as_str(),
        spec.port,
        svc.local_ip,
        spec.description,
        lease_secs
    );
    let soap_action = format!("\"{}#AddPortMapping\"", svc.service_type);
    let headers = [
        ("Content-Type", "text/xml; charset=\"utf-8\""),
        ("SOAPAction", soap_action.as_str()),
    ];
    match http_request("POST", &svc.control_url, &headers, Some(body.as_bytes())).await {
        Some((status, _)) if (200..300).contains(&status) => Ok(()),
        Some((status, resp_body)) => {
            let err_code = extract_xml_tag_value(&resp_body, "errorCode")
                .and_then(|c| c.parse::<u16>().ok())
                .unwrap_or(status);
            Err(err_code)
        }
        None => Err(0),
    }
}

async fn soap_add_port_mapping_with_fallback(svc: &UpnpService, spec: PortSpec) -> bool {
    match soap_add_port_mapping(svc, spec, LEASE_SECS).await {
        Ok(()) => true,
        // UPnP error 725 = OnlyPermanentLeasesSupported; some routers require lease=0.
        Err(725) => soap_add_port_mapping(svc, spec, 0).await.is_ok(),
        Err(_) => false,
    }
}

async fn soap_get_external_ip(svc: &UpnpService) -> Option<String> {
    let body = format!(
        r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
  <s:Body>
    <u:GetExternalIPAddress xmlns:u="{}"></u:GetExternalIPAddress>
  </s:Body>
</s:Envelope>"#,
        svc.service_type
    );
    let soap_action = format!("\"{}#GetExternalIPAddress\"", svc.service_type);
    let headers = [
        ("Content-Type", "text/xml; charset=\"utf-8\""),
        ("SOAPAction", soap_action.as_str()),
    ];
    let (status, resp_body) =
        http_request("POST", &svc.control_url, &headers, Some(body.as_bytes())).await?;
    if !(200..300).contains(&status) {
        return None;
    }
    let ip = extract_xml_tag_value(&resp_body, "NewExternalIPAddress")?;
    let parsed: Ipv4Addr = ip.trim().parse().ok()?;
    if parsed.is_unspecified() {
        None
    } else {
        Some(parsed.to_string())
    }
}

async fn soap_delete_port_mapping(svc: &UpnpService, spec: PortSpec) {
    let body = format!(
        r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
  <s:Body>
    <u:DeletePortMapping xmlns:u="{}">
      <NewRemoteHost></NewRemoteHost>
      <NewExternalPort>{}</NewExternalPort>
      <NewProtocol>{}</NewProtocol>
    </u:DeletePortMapping>
  </s:Body>
</s:Envelope>"#,
        svc.service_type,
        spec.port,
        spec.proto.as_str(),
    );
    let soap_action = format!("\"{}#DeletePortMapping\"", svc.service_type);
    let headers = [
        ("Content-Type", "text/xml; charset=\"utf-8\""),
        ("SOAPAction", soap_action.as_str()),
    ];
    let _ = tokio::time::timeout(
        Duration::from_millis(1200),
        http_request("POST", &svc.control_url, &headers, Some(body.as_bytes())),
    )
    .await;
}

#[cfg(windows)]
fn default_ipv4_gateway() -> Option<Ipv4Addr> {
    #[repr(C)]
    struct MibIpForwardRow {
        dw_forward_dest: u32,
        dw_forward_mask: u32,
        dw_forward_policy: u32,
        dw_forward_next_hop: u32,
        dw_forward_if_index: u32,
        dw_forward_type: u32,
        dw_forward_proto: u32,
        dw_forward_age: u32,
        dw_forward_next_hop_as: u32,
        dw_forward_metric1: u32,
        dw_forward_metric2: u32,
        dw_forward_metric3: u32,
        dw_forward_metric4: u32,
        dw_forward_metric5: u32,
    }

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetBestRoute(dw_dest_addr: u32, dw_source_addr: u32, p_best_route: *mut MibIpForwardRow) -> u32;
    }

    // Route toward 1.1.1.1 (network byte order)
    let dest = u32::from_ne_bytes([1, 1, 1, 1]);
    let mut row = std::mem::MaybeUninit::<MibIpForwardRow>::zeroed();
    let status = unsafe { GetBestRoute(dest, 0, row.as_mut_ptr()) };
    if status != 0 {
        return None;
    }
    let row = unsafe { row.assume_init() };
    let gw = Ipv4Addr::from(row.dw_forward_next_hop.to_ne_bytes());
    if gw.is_unspecified() || gw.is_loopback() {
        None
    } else {
        Some(gw)
    }
}

#[cfg(not(windows))]
fn default_ipv4_gateway() -> Option<Ipv4Addr> {
    None
}

async fn nat_pmp_external_ip(sock: &UdpSocket, gw: SocketAddr) -> Option<Ipv4Addr> {
    let req = [0u8, 0u8];
    sock.send_to(&req, gw).await.ok()?;
    let mut buf = [0u8; 32];
    let (n, src) = tokio::time::timeout(Duration::from_millis(800), sock.recv_from(&mut buf))
        .await
        .ok()?
        .ok()?;
    if src == gw && n >= 12 && buf[0] == 0 && buf[1] == 128 && buf[2] == 0 && buf[3] == 0 {
        let ip = Ipv4Addr::new(buf[8], buf[9], buf[10], buf[11]);
        if !ip.is_unspecified() {
            return Some(ip);
        }
    }
    None
}

async fn nat_pmp_map_port(sock: &UdpSocket, gw: SocketAddr, spec: PortSpec, lifetime: u32) -> bool {
    let opcode = match spec.proto {
        PortProto::Udp => 1u8,
        PortProto::Tcp => 2u8,
    };
    let mut req = [0u8; 12];
    req[0] = 0; // version
    req[1] = opcode;
    req[4..6].copy_from_slice(&spec.port.to_be_bytes());
    req[6..8].copy_from_slice(&spec.port.to_be_bytes());
    req[8..12].copy_from_slice(&lifetime.to_be_bytes());
    if sock.send_to(&req, gw).await.is_err() {
        return false;
    }
    let mut buf = [0u8; 32];
    let Ok(Ok((n, src))) =
        tokio::time::timeout(Duration::from_millis(800), sock.recv_from(&mut buf)).await
    else {
        return false;
    };
    src == gw && n >= 16 && buf[0] == 0 && buf[1] == (128 + opcode) && buf[2] == 0 && buf[3] == 0
}

pub struct ActiveForwarding {
    upnp_service: Option<UpnpService>,
    nat_pmp_gw: Option<SocketAddr>,
    mapped_specs: Vec<PortSpec>,
}

impl ActiveForwarding {
    pub async fn renew(&self) {
        if let Some(ref svc) = self.upnp_service {
            for &spec in &self.mapped_specs {
                let _ = soap_add_port_mapping_with_fallback(svc, spec).await;
            }
        } else if let Some(gw) = self.nat_pmp_gw
            && let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)).await
        {
            for &spec in &self.mapped_specs {
                let _ = nat_pmp_map_port(&sock, gw, spec, LEASE_SECS).await;
            }
        }
    }

    pub async fn cleanup(&self) {
        if let Some(ref svc) = self.upnp_service {
            for &spec in &self.mapped_specs {
                soap_delete_port_mapping(svc, spec).await;
            }
        } else if let Some(gw) = self.nat_pmp_gw
            && let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)).await
        {
            for &spec in &self.mapped_specs {
                let _ = nat_pmp_map_port(&sock, gw, spec, 0).await;
            }
        }
    }
}

/// Attempts UPnP IGD (WANIPConnection:1/2 + WANPPPConnection:1) first, then NAT-PMP,
/// forwarding both TCP and UDP for `bt_port` plus UDP for `dht_port` (if distinct).
pub async fn forward_session_ports(
    bt_port: u16,
    enable_utp: bool,
    dht_port: Option<u16>,
) -> (PortForwardResult, Option<ActiveForwarding>) {
    let tcp_spec = PortSpec {
        port: bt_port,
        proto: PortProto::Tcp,
        description: "MqTorrent TCP",
    };
    let udp_spec = PortSpec {
        port: bt_port,
        proto: PortProto::Udp,
        description: "MqTorrent uTP",
    };
    let dht_spec = dht_port.filter(|&p| p > 0 && p != bt_port).map(|p| PortSpec {
        port: p,
        proto: PortProto::Udp,
        description: "MqTorrent DHT",
    });

    // 1. Try UPnP IGD (IPv4 TCP + UDP, supporting WANIPConnection:1/2 and WANPPPConnection:1)
    let services = discover_upnp_services().await;
    for svc in services {
        let tcp_ok = soap_add_port_mapping_with_fallback(&svc, tcp_spec).await;
        let udp_ok = if enable_utp {
            soap_add_port_mapping_with_fallback(&svc, udp_spec).await
        } else {
            false
        };
        if tcp_ok || udp_ok {
            let dht_ok = match dht_spec {
                Some(spec) => soap_add_port_mapping_with_fallback(&svc, spec).await,
                None => false,
            };
            let ext_ip = soap_get_external_ip(&svc).await;
            let behind_cgnat = ext_ip
                .as_deref()
                .and_then(|s| s.parse::<Ipv4Addr>().ok())
                .is_some_and(is_private_or_cgnat_v4);

            let mut mapped_specs = Vec::new();
            if tcp_ok {
                mapped_specs.push(tcp_spec);
            }
            if udp_ok {
                mapped_specs.push(udp_spec);
            }
            if dht_ok && let Some(s) = dht_spec {
                mapped_specs.push(s);
            }

            let proto_label = match (tcp_ok, udp_ok) {
                (true, true) => "TCP + UDP",
                (true, false) => "TCP",
                (false, true) => "UDP",
                (false, false) => "",
            };
            let detail = match (&ext_ip, behind_cgnat) {
                (Some(ip), true) => format!(
                    "UPnP: порт {bt_port} ({proto_label}) открыт на роутере, но WAN IP {ip} находится за CGNAT провайдера (входящие соединения могут быть ограничены)"
                ),
                (Some(ip), false) => format!(
                    "UPnP: порт {bt_port} ({proto_label}) открыт (внешний IP: {ip})"
                ),
                (None, _) => format!("UPnP: порт {bt_port} ({proto_label}) открыт на роутере"),
            };
            let detail_en = match (&ext_ip, behind_cgnat) {
                (Some(ip), true) => format!(
                    "UPnP: port {bt_port} ({proto_label}) mapped on router, but WAN IP {ip} is behind ISP CGNAT (incoming connections may be limited)"
                ),
                (Some(ip), false) => format!(
                    "UPnP: port {bt_port} ({proto_label}) mapped (external IP: {ip})"
                ),
                (None, _) => format!("UPnP: port {bt_port} ({proto_label}) mapped on router"),
            };

            return (
                PortForwardResult {
                    mapped_tcp: tcp_ok,
                    mapped_udp: udp_ok,
                    external_ip: ext_ip,
                    behind_cgnat,
                    detail,
                    detail_en,
                },
                Some(ActiveForwarding {
                    upnp_service: Some(svc),
                    nat_pmp_gw: None,
                    mapped_specs,
                }),
            );
        }
    }

    // 2. Fallback: NAT-PMP (RFC 6886) on default IPv4 gateway
    if let Some(gw_ip) = default_ipv4_gateway()
        && let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)).await
    {
        let gw = SocketAddr::V4(SocketAddrV4::new(gw_ip, 5351));
        let tcp_ok = nat_pmp_map_port(&sock, gw, tcp_spec, LEASE_SECS).await;
        let udp_ok = if enable_utp {
            nat_pmp_map_port(&sock, gw, udp_spec, LEASE_SECS).await
        } else {
            false
        };
        if tcp_ok || udp_ok {
            let dht_ok = match dht_spec {
                Some(spec) => nat_pmp_map_port(&sock, gw, spec, LEASE_SECS).await,
                None => false,
            };
            let ext_ip = nat_pmp_external_ip(&sock, gw).await.map(|ip| ip.to_string());
            let behind_cgnat = ext_ip
                .as_deref()
                .and_then(|s| s.parse::<Ipv4Addr>().ok())
                .is_some_and(is_private_or_cgnat_v4);

            let mut mapped_specs = Vec::new();
            if tcp_ok {
                mapped_specs.push(tcp_spec);
            }
            if udp_ok {
                mapped_specs.push(udp_spec);
            }
            if dht_ok && let Some(s) = dht_spec {
                mapped_specs.push(s);
            }
            let proto_label = match (tcp_ok, udp_ok) {
                (true, true) => "TCP + UDP",
                (true, false) => "TCP",
                (false, true) => "UDP",
                (false, false) => "",
            };
            let detail = match (&ext_ip, behind_cgnat) {
                (Some(ip), true) => format!(
                    "NAT-PMP: порт {bt_port} ({proto_label}) открыт, но WAN IP {ip} за CGNAT провайдера"
                ),
                (Some(ip), false) => {
                    format!("NAT-PMP: порт {bt_port} ({proto_label}) открыт (внешний IP: {ip})")
                }
                (None, _) => format!("NAT-PMP: порт {bt_port} ({proto_label}) открыт"),
            };
            let detail_en = match (&ext_ip, behind_cgnat) {
                (Some(ip), true) => format!(
                    "NAT-PMP: port {bt_port} ({proto_label}) mapped, but WAN IP {ip} is behind ISP CGNAT"
                ),
                (Some(ip), false) => {
                    format!("NAT-PMP: port {bt_port} ({proto_label}) mapped (external IP: {ip})")
                }
                (None, _) => format!("NAT-PMP: port {bt_port} ({proto_label}) mapped"),
            };

            return (
                PortForwardResult {
                    mapped_tcp: tcp_ok,
                    mapped_udp: udp_ok,
                    external_ip: ext_ip,
                    behind_cgnat,
                    detail,
                    detail_en,
                },
                Some(ActiveForwarding {
                    upnp_service: None,
                    nat_pmp_gw: Some(gw),
                    mapped_specs,
                }),
            );
        }
    }

    (
        PortForwardResult {
            mapped_tcp: false,
            mapped_udp: false,
            external_ip: None,
            behind_cgnat: false,
            detail: format!(
                "UPnP/NAT-PMP: роутер не ответил (порт {bt_port} не проброшен автоматически; включите UPnP на роутере или откройте порт вручную)"
            ),
            detail_en: format!(
                "UPnP/NAT-PMP: router did not respond (port {bt_port} was not forwarded automatically; enable UPnP on your router or forward the port manually)"
            ),
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ssdp_location_case_insensitive() {
        let pkt = b"HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLoCaTiOn: http://192.168.1.1:1900/rootDesc.xml\r\n\r\n";
        assert_eq!(
            parse_ssdp_location(pkt).as_deref(),
            Some("http://192.168.1.1:1900/rootDesc.xml")
        );
    }

    #[test]
    fn test_parse_upnp_services_supports_ppp_and_v2() {
        let xml = r#"
        <root>
          <URLBase>http://192.168.0.1:49152</URLBase>
          <device>
            <serviceList>
              <service>
                <serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType>
                <controlURL>/ctl/PPPConn</controlURL>
              </service>
              <service>
                <serviceType>urn:schemas-upnp-org:service:WANIPConnection:2</serviceType>
                <controlURL>ctl/IPConn2</controlURL>
              </service>
            </serviceList>
          </device>
        </root>"#;
        let loc = HttpUrl::parse("http://192.168.0.1:49152/desc/root.xml").unwrap();
        let svcs = parse_upnp_services_from_xml(xml, &loc);
        assert_eq!(svcs.len(), 2);
        // WANIPConnection:2 must be prioritized ahead of WANPPPConnection:1
        assert_eq!(svcs[0].0, "urn:schemas-upnp-org:service:WANIPConnection:2");
        assert_eq!(svcs[0].1.path, "/ctl/IPConn2");
        assert_eq!(svcs[1].0, "urn:schemas-upnp-org:service:WANPPPConnection:1");
        assert_eq!(svcs[1].1.path, "/ctl/PPPConn");
    }

    #[test]
    fn test_chunked_decode_and_cgnat_check() {
        let chunked = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert_eq!(decode_chunked_body(chunked), b"hello world");

        assert!(is_private_or_cgnat_v4(Ipv4Addr::new(100, 64, 12, 5)));
        assert!(is_private_or_cgnat_v4(Ipv4Addr::new(10, 0, 0, 1)));
        assert!(is_private_or_cgnat_v4(Ipv4Addr::new(192, 168, 1, 1)));
        assert!(!is_private_or_cgnat_v4(Ipv4Addr::new(95, 24, 40, 117)));
    }

    #[test]
    fn test_http_url_ssrf_and_crlf_guards_and_namespaced_xml() {
        // Mixed-case HTTP scheme is accepted
        let u = HttpUrl::parse("Http://192.168.1.1:5000/root.xml").expect("mixed-case http");
        assert!(u.is_lan_ipv4());
        assert_eq!(u.port, 5000);

        // Public, loopback, and non-IP hosts are rejected by is_lan_ipv4
        assert!(!HttpUrl::parse("http://127.0.0.1:47921/api").unwrap().is_lan_ipv4());
        assert!(!HttpUrl::parse("http://8.8.8.8:80/desc.xml").unwrap().is_lan_ipv4());
        assert!(!HttpUrl::parse("http://evil.example/desc.xml").unwrap().is_lan_ipv4());

        // CRLF / whitespace header injection must be rejected
        assert!(HttpUrl::parse("http://192.168.1.1:80/ok\r\nX-Injected: 1").is_none());
        assert!(u.join("/ctl\r\nHost: evil").is_none());

        // Namespaced XML closing tag </ns:service> must be parsed cleanly
        let xml = r#"<ns:root><ns:serviceList><ns:service>
            <ns:serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</ns:serviceType>
            <ns:controlURL>/upnp/control/WANIPConn1</ns:controlURL>
        </ns:service></ns:serviceList></ns:root>"#;
        let svcs = parse_upnp_services_from_xml(xml, &u);
        assert_eq!(svcs.len(), 1);
        assert_eq!(svcs[0].1.path, "/upnp/control/WANIPConn1");
    }
}
