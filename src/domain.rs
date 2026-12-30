#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Chat {
    pub key: String,
    pub name: String,
    pub lines: Vec<Line>,
    pub unread: usize,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Line {
    #[serde(skip)]
    pub transient: bool,
    pub id: String,
    pub body: String,
    pub mine: bool,
    pub ms: i64,
    pub time: String,
    #[serde(skip)]
    pub status: &'static str,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Image>,
}
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Image {
    #[serde(default)]
    pub local: String,
    #[serde(default)]
    pub remote: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub direct_path: String,
    #[serde(default)]
    pub media_key: Vec<u8>,
    #[serde(default)]
    pub file_sha256: Vec<u8>,
    #[serde(default)]
    pub file_enc_sha256: Vec<u8>,
    #[serde(default)]
    pub file_length: u64,
    #[serde(default)]
    pub static_url: String,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}
pub enum Update {
    Incoming(Box<whatsapp_rust::wacore::types::call::IncomingCall>, bool),
    Frame(iced::widget::image::Handle),
    CallState(&'static str),
    CallEnd(&'static str),
    Playback(String, whatsapp_rust::waproto::whatsapp::Message),
    Played(&'static str),
    Alias(String, String),
    Status(String, String, String, i64),
    CallLink(String),
    VoiceReady(String, Vec<u8>, u32),
    Photo(String, Option<iced::widget::image::Handle>),
    Name(String, String),
    Directory(usize, Vec<(String, String)>),
    Revoked(bool),
    Owner(String),
    History(Vec<Chat>),
    Info(&'static str),
    Qr(String, u64),
    State(&'static str),
    Line(String, String, Line),
    Media(String, String, Option<String>),
    Receipt(String, &'static str),
    End(&'static str),
}
pub const ONLINE: &str = "Terhubung";
pub const EXPIRED: &str = "Sesi berakhir. Hapus sesi lokal untuk menautkan ulang.";
