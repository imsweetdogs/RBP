use std::net::{IpAddr, Ipv4Addr};

pub(super) fn host() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

pub(super) fn port() -> u16 {
    8080
}