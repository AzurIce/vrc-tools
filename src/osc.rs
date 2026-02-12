use rosc::{OscMessage, OscPacket, OscType};
use std::net::UdpSocket;

pub struct OscSender {
    socket: UdpSocket,
    target: String,
}

impl OscSender {
    pub fn new(ip: &str, port: u16) -> eyre::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        Ok(Self {
            socket,
            target: format!("{ip}:{port}"),
        })
    }

    /// Send text to VRChat ChatBox.
    /// OSC path: /chatbox/input [String, Bool(true), Bool(false)]
    pub fn send_chatbox(&self, text: &str) -> eyre::Result<()> {
        let msg = OscPacket::Message(OscMessage {
            addr: "/chatbox/input".into(),
            args: vec![
                OscType::String(text.into()),
                OscType::Bool(true),  // immediate
                OscType::Bool(false), // notify sound
            ],
        });
        let buf = rosc::encoder::encode(&msg)?;
        self.socket.send_to(&buf, &self.target)?;
        tracing::debug!("OSC 发送: {text}");
        Ok(())
    }
}
