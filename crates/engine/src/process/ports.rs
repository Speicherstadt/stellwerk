//! Die Ports, auf denen ein Syncthing von Stellwerk lauscht.

use std::net::{Ipv4Addr, TcpListener};

use crate::error::{Result, io_at};

/// Syncthing's defaults for the GUI and for sync connections; never used here.
pub const STANDARD_PORTS: [u16; 2] = [8384, 22000];

/// A free port on 127.0.0.1 chosen by the OS, never one of [`STANDARD_PORTS`].
pub fn free_port() -> Result<u16> {
    loop {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(io_at("127.0.0.1:0"))?;
        let port = listener.local_addr().map_err(io_at("127.0.0.1:0"))?.port();
        if !STANDARD_PORTS.contains(&port) {
            return Ok(port);
        }
    }
}

/// Ein freier Port für die API, auf dem Syncthing nicht schon Verbindungen annimmt: Es öffnet
/// beide, und am zweiten scheitert der Start.
pub(super) fn api_port(taken: &[u16], mut free: impl FnMut() -> Result<u16>) -> Result<u16> {
    loop {
        let port = free()?;
        if !taken.contains(&port) {
            return Ok(port);
        }
    }
}

/// Die Ports, auf denen Syncthing laut seiner `config.xml` lauscht, und der aus den Optionen, auf
/// den [`Instance::listen_on`] gleich danach wechseln kann.
pub(super) fn listen_ports(config: &str, wanted: &str) -> Vec<u16> {
    config
        .split("<listenAddress>")
        .skip(1)
        .filter_map(|rest| Some(rest.split_once('<')?.0))
        .chain([wanted])
        .filter_map(|address| address.rsplit_once(':')?.1.parse().ok())
        .collect()
}

/// Ob ein Start daran scheiterte, dass die API ihren Port nicht öffnen konnte: Zwischen
/// [`free_port`] und Syncthings eigenem Öffnen kann ihn ein anderes Programm genommen haben. Den
/// Text schreibt Go (net/net.go, `OpError`), das Ende das Betriebssystem.
pub(super) fn api_port_was_taken(log: &str, port: u16) -> bool {
    log.contains(&format!("listen tcp 127.0.0.1:{port}: bind: "))
}
