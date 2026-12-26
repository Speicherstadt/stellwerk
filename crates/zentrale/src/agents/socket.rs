//! Axum legt beide Grenzen beim Upgrade fest. Mit dem WebSocketContext von tungstenite
//! können wir sie nach der Zulassung ändern, ohne gepufferte Bytes oder Fragmente zu verlieren.

use std::future::poll_fn;
use std::io::{self, Read, Write};
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use hyper::upgrade::{OnUpgrade, Upgraded};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tungstenite::handshake::server::create_response_with_body;
use tungstenite::protocol::{Role, WebSocketConfig, WebSocketContext};
use tungstenite::{Error, Message, Result};

/// Die 478 Bytes der begrenzten Felder passen selbst als JSON-Escapes (je sechs Bytes)
/// zusammen mit Schlüsseln, Unterschrift, Kopplungscode und Feldnamen in 4 KiB.
const HELLO_LIMIT: usize = 4096;
/// Auch für Auflistungen mit 20.000 Unterordnern.
const SESSION_LIMIT: usize = 16 * 1024 * 1024;

pub(super) fn upgrade(mut request: Request, app: crate::app::App) -> Response {
    let Ok(response) = create_response_with_body(&request, Body::empty) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(upgrade) = request.extensions_mut().remove::<OnUpgrade>() else {
        return StatusCode::UPGRADE_REQUIRED.into_response();
    };
    tokio::spawn(async move {
        if let Ok(stream) = upgrade.await {
            super::session(app, WebSocket::new(stream)).await;
        }
    });
    response
}

pub(super) struct WebSocket {
    stream: TokioIo<Upgraded>,
    protocol: WebSocketContext,
}

impl WebSocket {
    fn new(stream: Upgraded) -> Self {
        // tungstenite prüft die Frame-Länge vor der Reservierung. Die Nachrichtengrenze
        // gilt zusätzlich für die Summe aller Fragmente (RFC 6455 §5.4).
        let config = WebSocketConfig::default()
            .read_buffer_size(HELLO_LIMIT)
            .write_buffer_size(HELLO_LIMIT)
            .max_write_buffer_size(4 * HELLO_LIMIT)
            .max_frame_size(Some(HELLO_LIMIT))
            .max_message_size(Some(HELLO_LIMIT));
        Self {
            stream: TokioIo::new(stream),
            protocol: WebSocketContext::new(Role::Server, Some(config)),
        }
    }

    pub(super) fn admitted(&mut self) {
        self.protocol.set_config(|config| {
            config.max_frame_size = Some(SESSION_LIMIT);
            config.max_message_size = Some(SESSION_LIMIT);
            config.max_write_buffer_size = usize::MAX;
        });
    }

    pub(super) async fn recv(&mut self) -> Result<Message> {
        poll_fn(|cx| ready(self.protocol.read(&mut Io(&mut self.stream, cx)))).await
    }

    pub(super) async fn send(&mut self, message: Message) -> Result<()> {
        // WebSocketContext::write puffert auch bei WouldBlock. Danach nur noch
        // flush wiederholen, sonst würde die Nachricht doppelt verschickt.
        let mut pending = Some(message);
        poll_fn(|cx| {
            let mut io = Io(&mut self.stream, cx);
            if let Some(message) = pending.take() {
                std::task::ready!(ready(self.protocol.write(&mut io, message)))?;
            }
            ready(self.protocol.flush(&mut io))
        })
        .await
    }
}

fn ready<T>(result: Result<T>) -> Poll<Result<T>> {
    match result {
        Err(Error::Io(err)) if err.kind() == io::ErrorKind::WouldBlock => Poll::Pending,
        other => Poll::Ready(other),
    }
}

/// Für genau einen Poll von tungstenite. Tokio weckt dieselbe Task für Lesen und Schreiben.
struct Io<'a, 'b>(&'a mut TokioIo<Upgraded>, &'a mut Context<'b>);

fn nonblocking<T>(poll: Poll<io::Result<T>>) -> io::Result<T> {
    match poll {
        Poll::Ready(result) => result,
        Poll::Pending => Err(io::ErrorKind::WouldBlock.into()),
    }
}

impl Read for Io<'_, '_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let mut buf = ReadBuf::new(bytes);
        nonblocking(Pin::new(&mut *self.0).poll_read(self.1, &mut buf))?;
        Ok(buf.filled().len())
    }
}

impl Write for Io<'_, '_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        nonblocking(Pin::new(&mut *self.0).poll_write(self.1, bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        nonblocking(Pin::new(&mut *self.0).poll_flush(self.1))
    }
}
