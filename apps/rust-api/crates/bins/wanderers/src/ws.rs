//! The wanderer's WebSocket: its type, the connect timeout and the next binary message (as `rb_bin_loadbot`).

use bytes::Bytes;
use futures_util::StreamExt;
use tokio::net::TcpStream;
use tokio::time::Duration;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// The next binary message; `None` once the socket closes or fails.
pub async fn next_binary<S>(rx: &mut S) -> Option<Bytes>
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    loop {
        match rx.next().await?.ok()? {
            Message::Binary(b) => return Some(b),
            Message::Close(_) => return None,
            _ => {}
        }
    }
}
