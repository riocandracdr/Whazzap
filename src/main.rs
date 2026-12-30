#![windows_subsystem = "windows"]
mod calls;
mod config;
mod connection;
mod domain;
mod storage;
mod ui;
use connection::{Cmd, Link};
use domain::*;
use iced::Task;
use std::path::PathBuf;
use std::time::{Duration, Instant};
fn main() -> iced::Result {
    let logo = image::load_from_memory(include_bytes!(concat!(env!("OUT_DIR"), "/whazzap.png")))
        .unwrap()
        .into_rgba8();
    let Ok(_owner) = storage::init() else {
        return Ok(());
    };
    iced::application(
        |a: &App| {
            if std::env::args().any(|v| v == "--check-profiles") {
                format!(
                    "Whazzap Desktop · {} nama · {} foto",
                    a.chats
                        .iter()
                        .filter(|c| a.label(c) != c.key.split('@').next().unwrap_or_default())
                        .count(),
                    a.chats
                        .iter()
                        .filter(|c| a.photos.get(&c.key).is_some_and(Option::is_some))
                        .count()
                )
            } else {
                "Whazzap Desktop".to_string()
            }
        },
        App::update,
        App::view,
    )
    .default_font(iced::Font::with_name("Whazzap Body"))
    .font(&include_bytes!("../assets/Body.ttf")[..])
    .font(&include_bytes!("../assets/Title.ttf")[..])
    .font(&include_bytes!("../assets/Head.ttf")[..])
    .font(&include_bytes!("../assets/Mono.ttf")[..])
    .font(&include_bytes!("../assets/Symbols.ttf")[..])
    .theme(|a| {
        if a.cfg.dark {
            iced::Theme::Dark
        } else {
            iced::Theme::Light
        }
    })
    .subscription(|_| {
        iced::Subscription::batch([
            iced::time::every(Duration::from_millis(160)).map(|_| Msg::Tick),
            iced::keyboard::on_key_press(|key, m| match key {
                iced::keyboard::Key::Character(ref c) if m.control() && c.as_str() == "1" => {
                    Some(Msg::GoChat)
                }
                iced::keyboard::Key::Character(ref c) if m.control() && c.as_str() == "," => {
                    Some(Msg::Section(1))
                }
                iced::keyboard::Key::Character(ref c)
                    if m.control() && m.shift() && c.eq_ignore_ascii_case("t") =>
                {
                    Some(Msg::ToggleTheme)
                }
                iced::keyboard::Key::Character(ref c)
                    if m.control() && m.shift() && c.eq_ignore_ascii_case("f") =>
                {
                    Some(Msg::FocusSearch)
                }
                iced::keyboard::Key::Character(ref c) if m.control() && c.as_str() == "f" => {
                    Some(Msg::Find(Some(String::new())))
                }
                iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape) => {
                    Some(Msg::Find(None))
                }
                _ => None,
            }),
        ])
    })
    .window_size((1080., 710.))
    .window(iced::window::Settings {
        icon: Some(iced::window::icon::from_rgba(logo.into_raw(), 256, 256).unwrap()),
        size: iced::Size::new(1080., 710.),
        min_size: Some(iced::Size::new(800., 580.)),
        ..Default::default()
    })
    .run_with(|| {
        (
            App {
                cfg: config::Config::load(),
                ..Default::default()
            },
            if std::env::args().any(|v| v == "--connect")
                || std::path::Path::new("session/history.bin").is_file()
            {
                Task::done(Msg::Connect)
            } else {
                Task::none()
            },
        )
    })
}
#[derive(Clone)]
struct Viewed {
    handle: iced::widget::image::Handle,
    width: u32,
    height: u32,
}
#[derive(Clone)]
struct Pending {
    path: PathBuf,
    name: String,
    preview: Viewed,
}
#[derive(Default)]
struct App {
    microphone: Option<bool>,
    incoming: Option<(Box<whatsapp_rust::wacore::types::call::IncomingCall>, bool)>,
    call_stop: Option<tokio::sync::oneshot::Sender<()>>,
    call_status: &'static str,
    frame: Option<iced::widget::image::Handle>,
    aliases: std::collections::HashMap<String, String>,
    contact_sync: bool,
    statuses: Vec<(String, String, String, i64)>,
    playback: std::collections::HashMap<String, whatsapp_rust::waproto::whatsapp::Message>,
    call_link: String,
    recording: Option<std::sync::mpsc::Sender<bool>>,
    voice: Option<(String, Vec<u8>, u32)>,
    encoding: bool,
    photos: std::collections::HashMap<String, Option<iced::widget::image::Handle>>,
    names: std::collections::HashMap<String, String>,
    loading: usize,
    tab: usize,
    entries: Vec<(String, String)>,
    emoji: bool,
    link: Option<Link>,
    cfg: config::Config,
    settings: bool,
    section: usize,
    drawer: bool,
    state: &'static str,
    error: &'static str,
    history: &'static str,
    owner: String,
    online: bool,
    qr: Option<(qrcode::QrCode, Instant)>,
    chats: Vec<Chat>,
    active: String,
    search: String,
    draft: String,
    drafts: std::collections::HashMap<String, String>,
    unread_only: bool,
    find: Option<String>,
    sync_started: Option<Instant>,
    logout: bool,
    revoked: bool,
    confirm: bool,
    pending: Option<(String, Pending)>,
    media: std::collections::HashMap<String, Option<Viewed>>,
    downloading: std::collections::HashSet<String>,
}
#[derive(Clone, Debug)]
enum Msg {
    Answer(bool),
    Direct(bool),
    Hangup,
    Play(String),
    Call(bool),
    CopyCall,
    Record,
    StopRecord(bool),
    SendVoice,
    OpenGroup(String, String),
    Directory(usize),
    Emoji,
    Insert(char),
    Tick,
    Older,
    Filter(bool),
    Find(Option<String>),
    Connect,
    Settings,
    Section(usize),
    Drawer,
    FocusSearch,
    ToggleTheme,
    GoChat,
    Dark(bool),
    TestToast,
    Notify(bool),
    Logout,
    Search(String),
    Open(String),
    Draft(String),
    Send,
    Attach,
    RemoveAttachment,
    Download(String),
}
fn media_view(path: &str) -> Option<Viewed> {
    let bytes = storage::load_media(path)?;
    let img = image::load_from_memory(&bytes).ok()?.thumbnail(640, 640);
    let (width, height) = (img.width(), img.height());
    let handle = iced::widget::image::Handle::from_rgba(width, height, img.into_rgba8().into_raw());
    Some(Viewed {
        handle,
        width,
        height,
    })
}
impl App {
    fn pending_active(&self) -> Option<&Pending> {
        self.pending
            .as_ref()
            .filter(|(key, _)| *key == self.active)
            .map(|(_, pending)| pending)
    }
    fn preload_media(&mut self) {
        if let Some(c) = self.chats.iter().find(|c| c.key == self.active) {
            for l in &c.lines {
                if let Some(img) = &l.image
                    && !img.local.is_empty()
                    && !self.media.contains_key(&l.id)
                {
                    self.media.insert(l.id.clone(), media_view(&img.local));
                }
            }
        }
    }
    fn merge_history(&mut self, batch: Vec<Chat>) {
        for mut incoming in batch {
            if let Some(c) = self.chats.iter_mut().find(|c| c.key == incoming.key) {
                c.lines.append(&mut incoming.lines);
            } else {
                self.chats.push(incoming)
            }
        }
        for c in &mut self.chats {
            let mut ids = std::collections::HashSet::new();
            c.lines.retain(|l| ids.insert(l.id.clone()));
            c.lines.sort_by_key(|l| l.ms);
        }
        self.chats
            .sort_by_key(|c| std::cmp::Reverse(c.lines.last().map(|l| l.ms)));
    }
    fn update(&mut self, m: Msg) -> Task<Msg> {
        let mut scroll = false;
        match m {
            Msg::Tick => {
                let mut changed = false;
                while let Some(e) = self.link.as_ref().and_then(|l| l.rx.try_recv().ok()) {
                    if (self.logout || self.state == EXPIRED)
                        && !matches!(&e, Update::End(_) | Update::Revoked(_))
                    {
                        continue;
                    }
                    match e {
                        Update::Incoming(offer, video) => {
                            if self.call_stop.is_none() {
                                self.tab = 5;
                                self.settings = false;
                                self.incoming = Some((offer, video));
                            }
                        }
                        Update::Frame(frame) => self.frame = Some(frame),
                        Update::CallState(s) => self.call_status = s,
                        Update::CallEnd(s) => {
                            self.call_status = s;
                            self.frame = None;
                            self.call_stop = None;
                        }
                        Update::Revoked(ok) => self.revoked = ok,
                        Update::Playback(id, msg) => {
                            self.playback.insert(id, msg);
                        }
                        Update::Played(s) => self.error = s,
                        Update::Status(id, name, body, ms) => {
                            self.statuses.push((id, name, body, ms))
                        }
                        Update::CallLink(url) => {
                            self.call_link = url;
                            self.error = "";
                        }
                        Update::VoiceReady(key, bytes, seconds) => {
                            self.recording = None;
                            self.encoding = false;
                            if bytes.is_empty() {
                                self.error =
                                    "Rekaman dibatalkan atau mikrofon/FFmpeg tidak tersedia";
                            } else if self.active == key {
                                self.voice = Some((key, bytes, seconds));
                            }
                        }
                        Update::Photo(key, photo) => {
                            self.loading = self.loading.saturating_sub(1);
                            self.photos.insert(key, photo);
                        }
                        Update::Alias(lid, pn) => {
                            self.aliases.insert(lid.clone(), pn.clone());
                            self.aliases.insert(pn, lid);
                        }
                        Update::Name(key, name) if !name.trim().is_empty() => {
                            self.names.insert(key, name);
                        }
                        Update::Name(..) => {}
                        Update::Directory(tab, rows) => {
                            if self.tab == tab {
                                self.entries = rows;
                            }
                        }
                        Update::Owner(account) => {
                            if self.owner != account {
                                if !self.owner.is_empty() {
                                    self.chats.clear();
                                }
                                changed |= !self.chats.is_empty();
                                self.merge_history(storage::load(&account).unwrap_or_default());
                                if !self.chats.is_empty() {
                                    self.history = "Riwayat lokal dimuat";
                                }
                                self.active.clear();
                                if std::env::args().any(|v| v == "--show-chat")
                                    && let Some(c) = self.chats.first()
                                {
                                    self.active = c.key.clone();
                                    scroll = true;
                                }
                                self.draft.clear();
                                self.owner = account;
                                self.drafts.clear();
                                self.find = None;
                                self.media.clear();
                                self.downloading.clear();
                                self.pending = None;
                                if self.chats.is_empty() && self.history != "Riwayat diterima" {
                                    self.history = "Menyinkronkan chat…";
                                    self.sync_started = Some(Instant::now());
                                }
                            }
                        }
                        Update::Info(s) => self.history = s,
                        Update::History(batch) => {
                            changed = true;
                            self.merge_history(batch);
                            self.history = "Riwayat diterima";
                            self.sync_started = Some(Instant::now());
                        }
                        Update::Qr(code, t) => {
                            self.online = false;
                            self.state = "Pindai QR dengan WhatsApp";
                            self.error = "";
                            self.settings = false;
                            self.qr = qrcode::QrCode::new(code)
                                .ok()
                                .map(|q| (q, Instant::now() + Duration::from_secs(t)));
                            if self.qr.is_none() {
                                self.state = "Gagal membuat QR"
                            }
                        }
                        Update::State(s) if s.starts_with("Pengiriman") => self.error = s,
                        Update::State(s) => {
                            if s == EXPIRED {
                                self.chats.clear();
                                self.history = "";
                                self.search.clear();
                                self.error = "";
                                self.settings = false;
                                self.owner.clear();
                                self.names.clear();
                                self.aliases.clear();
                                self.statuses.clear();
                                self.playback.clear();
                                self.call_link.clear();
                                self.contact_sync = false;
                                self.photos.clear();
                                self.entries.clear();
                                self.tab = 0;
                                self.drafts.clear();
                                self.find = None;
                                self.draft.clear();
                                self.active.clear();
                                self.media.clear();
                                self.downloading.clear();
                                self.pending = None;
                            }
                            self.online = s == ONLINE;
                            self.state = s;
                            self.qr = None;
                        }
                        Update::End(s) => {
                            self.link = None;
                            self.online = false;
                            self.qr = None;
                            if self.logout {
                                let ok = storage::erase();
                                *self = Self {
                                    cfg: config::Config::load(),
                                    state: if ok && self.revoked {
                                        "Sesi dicabut dan data lokal dihapus"
                                    } else if ok {
                                        "Data lokal dihapus. Periksa perangkat tertaut di ponsel."
                                    } else {
                                        "Gagal menghapus sesi lokal"
                                    },
                                    ..Default::default()
                                }
                            } else if self.state != EXPIRED && !self.state.starts_with("Pairing") {
                                self.state = s
                            }
                        }
                        Update::Line(key, name, line) => {
                            let mut c = self
                                .chats
                                .iter()
                                .position(|c| c.key == key)
                                .map(|i| self.chats.remove(i))
                                .unwrap_or_else(|| Chat {
                                    key: key.clone(),
                                    name: key.clone(),
                                    ..Default::default()
                                });
                            if !c.lines.iter().any(|l| l.id == line.id) {
                                if !line.mine {
                                    if !name.is_empty() {
                                        c.name = name
                                    }
                                    if self.active != key || self.settings {
                                        c.unread += 1
                                    }
                                    if self.cfg.notify {
                                        std::thread::spawn(|| {
                                            let _ = notify(false);
                                        });
                                    }
                                }
                                scroll |= self.active == key;
                                c.lines.push(line);
                                changed = true;
                            }
                            self.chats.insert(0, c);
                        }
                        Update::Media(key, id, saved) => {
                            self.downloading.remove(&id);
                            if let Some(c) = self.chats.iter_mut().find(|c| c.key == key)
                                && let Some(l) = c.lines.iter_mut().find(|l| l.id == id)
                            {
                                if let Some(path) = saved {
                                    if let Some(img) = l.image.as_mut() {
                                        img.local = path;
                                    }
                                    self.media.remove(&id);
                                    changed = true;
                                } else {
                                    self.error = "Gambar gagal diunduh";
                                }
                            }
                        }
                        Update::Receipt(id, s) => {
                            for l in self.chats.iter_mut().flat_map(|c| &mut c.lines) {
                                if l.mine && l.id == id && l.status != "Dibaca" {
                                    l.status = s
                                }
                            }
                        }
                    }
                }
                if self.online
                    && let Some(link) = &self.link
                {
                    if !self.contact_sync {
                        self.contact_sync = true;
                        let _ = link.tx.send(Cmd::Contacts);
                    }
                    for key in std::iter::once(&self.owner)
                        .chain(std::iter::once(&self.active))
                        .chain(self.chats.iter().map(|c| &c.key))
                    {
                        if self.loading >= 2 {
                            break;
                        }
                        if !key.is_empty()
                            && !key.ends_with("@g.us")
                            && !self.photos.contains_key(key)
                        {
                            self.photos.insert(key.clone(), None);
                            self.loading += 1;
                            let _ = link.tx.send(Cmd::Profile(key.clone()));
                        }
                    }
                }
                if changed
                    && !self.owner.is_empty()
                    && !self.logout
                    && let Some(l) = &self.link
                {
                    let mut cache = Vec::new();
                    for c in self.chats.iter().take(300) {
                        let mut lines: Vec<_> = c
                            .lines
                            .iter()
                            .rev()
                            .filter(|m| !m.transient)
                            .take(200)
                            .cloned()
                            .collect();
                        lines.reverse();
                        if !lines.is_empty() {
                            cache.push(Chat {
                                key: c.key.clone(),
                                name: c.name.clone(),
                                lines,
                                unread: 0,
                            });
                        }
                    }
                    let _ = l.tx.send(Cmd::Save(self.owner.clone(), cache));
                }
                if self
                    .sync_started
                    .is_some_and(|t| t.elapsed().as_secs() > 15)
                {
                    self.sync_started = None;
                    if matches!(
                        self.history,
                        "Menyinkronkan chat…" | "Riwayat diterima" | "Menunggu riwayat dari ponsel"
                    ) {
                        self.history = "";
                    }
                }
                if self.qr.as_ref().is_some_and(|q| Instant::now() >= q.1) {
                    self.qr = None;
                    self.state = "QR kedaluwarsa · Menunggu QR baru…"
                }
            }
            Msg::Filter(v) => self.unread_only = v,
            Msg::Find(v) => {
                self.drawer = false;
                if v.is_some() && self.active.is_empty() {
                    return self.update(Msg::FocusSearch);
                }
                if v.is_none() && self.find.is_none() {
                    self.drawer = false;
                    return Task::none();
                }
                let opening = self.find.is_none();
                self.find = v;
                if self.find.is_none() {
                    scroll = true
                } else if opening {
                    return iced::widget::text_input::focus(iced::widget::text_input::Id::new(
                        "find",
                    ));
                }
            }
            Msg::Older if self.online => {
                if let Some(c) = self.chats.iter().find(|c| c.key == self.active)
                    && let Some(first) = c.lines.first()
                    && let Some(l) = &self.link
                {
                    self.history = "Menunggu riwayat dari ponsel";
                    self.sync_started = Some(Instant::now());
                    let _ = l.tx.send(Cmd::History((
                        c.key.clone(),
                        first.id.clone(),
                        first.mine,
                        first.ms,
                    )));
                }
            }
            Msg::Connect if self.link.is_none() && self.state != EXPIRED => {
                self.error = "";
                self.state = "Menyambungkan…";
                if std::fs::create_dir_all("session").is_ok() {
                    self.link = Some(Link::start())
                } else {
                    self.state = "Penyimpanan tidak tersedia"
                }
            }
            Msg::Emoji => self.emoji = !self.emoji,
            Msg::Insert(c) => {
                self.draft.push(c);
                self.emoji = false;
            }
            Msg::Play(id) if self.online => {
                if let Some(msg) = self.playback.get(&id)
                    && let Some(link) = &self.link
                {
                    self.error = "Memuat media…";
                    let _ = link.tx.send(Cmd::Play(Box::new(msg.clone())));
                }
            }
            Msg::Answer(accept) => {
                if let Some((offer, video)) = self.incoming.take()
                    && let Some(link) = &self.link
                {
                    if accept {
                        let (stop, rx) = tokio::sync::oneshot::channel();
                        let _ = link.tx.send(Cmd::Answer(offer, video, rx));
                        self.call_stop = Some(stop);
                        self.call_status = "Menghubungkan panggilan…";
                    } else {
                        let _ = link.tx.send(Cmd::Reject(offer));
                    }
                }
            }
            Msg::Direct(video)
                if self.online
                    && self.call_stop.is_none()
                    && !self.active.is_empty()
                    && !self.active.ends_with("@g.us") =>
            {
                if let Some(link) = &self.link {
                    let (stop, rx) = tokio::sync::oneshot::channel();
                    if link
                        .tx
                        .send(Cmd::Direct(self.active.clone(), video, rx))
                        .is_ok()
                    {
                        self.call_stop = Some(stop);
                        self.call_status = "Memulai panggilan…";
                        self.tab = 5;
                    }
                }
            }
            Msg::Hangup => {
                if let Some(stop) = self.call_stop.take() {
                    let _ = stop.send(());
                }
            }
            Msg::Call(video) if self.online => {
                self.tab = 5;
                self.call_link.clear();
                self.error = "Membuat tautan panggilan…";
                if let Some(link) = &self.link {
                    let _ = link.tx.send(Cmd::CallLink(video));
                }
            }
            Msg::CopyCall => return iced::clipboard::write(self.call_link.clone()),
            Msg::Record if self.online && self.recording.is_none() && !self.encoding => {
                self.error = "";
                self.voice = None;
                if let Some(link) = &self.link {
                    self.recording = Some(link.record(self.active.clone()));
                }
            }
            Msg::StopRecord(keep) => {
                if let Some(stop) = self.recording.take() {
                    let _ = stop.send(keep);
                    self.encoding = true;
                }
                self.voice = None;
            }
            Msg::SendVoice if self.online => {
                if let Some((key, bytes, seconds)) = self.voice.take()
                    && key == self.active
                    && let Some(link) = &self.link
                {
                    let _ = link.tx.send(Cmd::Voice(key, bytes, seconds));
                }
            }
            Msg::OpenGroup(key, name) => {
                self.tab = 0;
                self.names.insert(key.clone(), name.clone());
                if !self.chats.iter().any(|c| c.key == key) {
                    self.chats.insert(
                        0,
                        Chat {
                            key: key.clone(),
                            name,
                            ..Default::default()
                        },
                    );
                }
                return self.update(Msg::Open(key));
            }
            Msg::Directory(tab) => {
                if tab == 5 {
                    self.microphone = Some(calls::microphone_available());
                }
                self.settings = false;
                self.tab = tab;
                self.entries.clear();
                if self.online
                    && let Some(link) = &self.link
                {
                    if tab < 4 {
                        self.entries.push(("Memuat…".into(), String::new()));
                        let _ = link.tx.send(Cmd::Directory(tab));
                    }
                }
            }
            Msg::GoChat => {
                self.tab = 0;
                if self.settings {
                    return self.update(Msg::Settings);
                }
                self.unread_only = false;
            }
            Msg::Section(i) => {
                self.tab = 0;
                self.settings = true;
                self.section = i;
                self.confirm = false;
                self.error = "";
            }
            Msg::Drawer => self.drawer = !self.drawer,
            Msg::FocusSearch => {
                self.settings = false;
                return iced::widget::text_input::focus(iced::widget::text_input::Id::new(
                    "search",
                ));
            }
            Msg::ToggleTheme => return self.update(Msg::Dark(!self.cfg.dark)),
            Msg::Settings => {
                self.section = 1;
                self.error = "";
                self.settings = !self.settings;
                self.confirm = false;
                if !self.settings {
                    if let Some(c) = self.chats.iter_mut().find(|c| c.key == self.active) {
                        c.unread = 0
                    }
                }
            }
            Msg::Dark(v) => {
                self.cfg.dark = v;
                if !self.cfg.save() {
                    self.error = "Pengaturan gagal disimpan"
                }
            }
            Msg::TestToast => {
                self.error = if notify(true).is_ok() {
                    "Notifikasi uji diteruskan ke Windows"
                } else {
                    "Notifikasi gagal atau diblokir Windows"
                }
            }
            Msg::Notify(v) => {
                self.cfg.notify = v;
                if !self.cfg.save() {
                    self.error = "Pengaturan gagal disimpan"
                }
            }
            Msg::Logout if !self.confirm => self.confirm = true,
            Msg::Logout => {
                if let Some(l) = &self.link {
                    self.logout = true;
                    self.confirm = false;
                    self.settings = false;
                    self.chats.clear();
                    self.qr = None;
                    self.history = "";
                    self.error = "";
                    self.online = false;
                    self.state = "Menghapus sesi…";
                    let _ = l.tx.send(Cmd::Stop(true));
                } else if storage::erase() {
                    *self = Self {
                        cfg: config::Config::load(),
                        state: "Sesi lokal dihapus",
                        ..Default::default()
                    }
                } else {
                    self.error = "Gagal menghapus sesi"
                }
            }
            Msg::Search(v) => self.search = v,
            Msg::Open(k) => {
                if self.active != k {
                    self.voice = None;
                    if let Some(stop) = self.recording.take() {
                        let _ = stop.send(false);
                    }
                }
                if self.active != k {
                    self.drawer = false;
                    self.find = None;
                    if !self.draft.is_empty() {
                        self.drafts
                            .insert(self.active.clone(), std::mem::take(&mut self.draft));
                    }
                    self.draft = self.drafts.remove(&k).unwrap_or_default();
                }
                self.active = k;
                scroll = true;
                for c in &mut self.chats {
                    if self.active == c.key {
                        c.unread = 0
                    }
                }
            }
            Msg::Draft(v) => self.draft = v,
            Msg::Attach => {
                self.error = "";
                if self.active.is_empty() {
                    return Task::none();
                }
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Gambar", &["jpg", "jpeg", "png", "webp"])
                    .pick_file()
                {
                    let bytes = std::fs::read(&path).unwrap_or_default();
                    let valid = !bytes.is_empty()
                        && bytes.len() <= 16 * 1024 * 1024
                        && matches!(
                            image::guess_format(&bytes),
                            Ok(image::ImageFormat::Jpeg
                                | image::ImageFormat::Png
                                | image::ImageFormat::WebP)
                        );
                    let preview = if valid {
                        image::load_from_memory(&bytes).ok().map(|im| {
                            let img = im.thumbnail(200, 200);
                            let (width, height) = (img.width(), img.height());
                            Viewed {
                                handle: iced::widget::image::Handle::from_rgba(
                                    width,
                                    height,
                                    img.into_rgba8().into_raw(),
                                ),
                                width,
                                height,
                            }
                        })
                    } else {
                        None
                    };
                    match preview {
                        Some(preview) => {
                            let name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            self.pending = Some((
                                self.active.clone(),
                                Pending {
                                    path,
                                    name,
                                    preview,
                                },
                            ));
                        }
                        None => self.error = "Gambar harus JPEG, PNG, atau WebP hingga 16 MB",
                    }
                }
            }
            Msg::RemoveAttachment => self.pending = None,
            Msg::Download(id) if self.online => {
                self.error = "";
                let target = self
                    .chats
                    .iter()
                    .find(|c| c.key == self.active)
                    .and_then(|c| c.lines.iter().find(|l| l.id == id))
                    .and_then(|l| l.image.clone());
                if let (Some(img), Some(l)) = (target, &self.link)
                    && l.tx
                        .send(Cmd::Download(self.active.clone(), id.clone(), img))
                        .is_ok()
                {
                    self.downloading.insert(id);
                }
            }
            Msg::Send
                if self.online
                    && (!self.draft.trim().is_empty() || self.pending_active().is_some()) =>
            {
                self.error = "";
                let pending = self.pending_active().map(|p| p.path.clone());
                if let Some(l) = &self.link {
                    let queued = if let Some(path) = pending {
                        l.tx.send(Cmd::SendImage(
                            self.active.clone(),
                            path,
                            self.draft.trim().to_string(),
                        ))
                        .is_ok()
                    } else {
                        l.tx.send(Cmd::Send(self.active.clone(), self.draft.clone()))
                            .is_ok()
                    };
                    if queued {
                        self.draft.clear();
                        if self.pending_active().is_some() {
                            self.pending = None
                        }
                    }
                }
            }
            _ => {}
        }
        self.preload_media();
        if scroll {
            iced::widget::scrollable::snap_to(
                iced::widget::scrollable::Id::new("chat"),
                iced::widget::scrollable::RelativeOffset::END,
            )
        } else {
            Task::none()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_send_preserves_draft() {
        let mut app = App {
            draft: "uji".into(),
            ..Default::default()
        };
        let _ = app.update(Msg::Send);
        assert_eq!(app.draft, "uji");
        assert!(app.link.is_none());
    }
    #[test]
    fn open_resets_unread() {
        let mut app = App {
            chats: vec![Chat {
                key: "x".into(),
                unread: 3,
                ..Default::default()
            }],
            ..Default::default()
        };
        let _ = app.update(Msg::Open("x".into()));
        assert_eq!(app.chats[0].unread, 0);
    }
}

fn notify(test: bool) -> windows::core::Result<()> {
    use windows::{
        Data::Xml::Dom::XmlDocument,
        UI::Notifications::{ToastNotification, ToastNotificationManager},
        core::h,
    };
    let key = windows_registry::CURRENT_USER
        .create(r"Software\Classes\AppUserModelId\Whazzap.Desktop")?;
    key.set_string("DisplayName", "Whazzap")?;
    key.set_string("CustomActivator", "{438E91BD-F3C2-4C7C-B3E3-3925B0202799}")?;
    key.set_string("IconBackgroundColor", "0")?;
    let xml = XmlDocument::new()?;
    if test {
        xml.LoadXml(h!(r#"<toast><visual><binding template="ToastGeneric"><text>Whazzap</text><text>Uji notifikasi Windows</text></binding></visual></toast>"#))?;
    } else {
        xml.LoadXml(h!(r#"<toast><visual><binding template="ToastGeneric"><text>Whazzap</text><text>Pesan baru</text></binding></visual></toast>"#))?;
    }
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    if test {
        toast.SetTag(h!("test"))?;
    } else {
        toast.SetGroup(h!("inbox"))?;
    }
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(h!("Whazzap.Desktop"))?;
    let setting = match notifier.Setting() {
        Ok(v) => Some(v),
        Err(e) if e.code().0 as u32 == 0x80070490 => None,
        Err(e) => return Err(e),
    };
    if setting.is_some_and(|s| s != windows::UI::Notifications::NotificationSetting::Enabled) {
        return Err(windows::core::Error::from(windows::core::HRESULT(
            0x80004005u32 as i32,
        )));
    }
    notifier.Show(&toast)
}

#[test]
#[ignore = "Menampilkan toast di desktop Windows"]
fn windows_toast() {
    use windows::{UI::Notifications::ToastNotificationManager, core::h};
    let history = ToastNotificationManager::History().unwrap();
    let _ = history.RemoveGroupedTagWithId(h!("test"), h!(""), h!("Whazzap.Desktop"));
    notify(true).unwrap();
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(250));
        let history = ToastNotificationManager::History()
            .unwrap()
            .GetHistoryWithId(h!("Whazzap.Desktop"))
            .unwrap();
        if history.into_iter().any(|t| {
            t.Content()
                .unwrap()
                .GetXml()
                .unwrap()
                .to_string()
                .contains("Uji notifikasi Windows")
        }) {
            return;
        }
    }
    panic!("Toast tidak ditemukan di pusat notifikasi");
}
#[test]
#[ignore = "Memerlukan pesan baru dari akun lain"]
fn inbox_toast() {
    use windows::{UI::Notifications::ToastNotificationManager, core::h};
    let history = ToastNotificationManager::History()
        .unwrap()
        .GetHistoryWithId(h!("Whazzap.Desktop"))
        .unwrap();
    assert!(history.into_iter().any(|t| {
        t.Group().is_ok_and(|v| v == "inbox")
            && t.Content()
                .unwrap()
                .GetXml()
                .unwrap()
                .to_string()
                .contains("Pesan baru")
    }));
}

#[test]
#[ignore = "Uji lokal dengan event sintetis dan banner Pesan baru"]
fn simulated_incoming_banner() {
    use windows::{UI::Notifications::ToastNotificationManager, core::h};
    let count = || {
        ToastNotificationManager::History()
            .unwrap()
            .GetHistoryWithId(h!("Whazzap.Desktop"))
            .unwrap()
            .into_iter()
            .filter(|t| {
                t.Group().is_ok_and(|g| g == "inbox")
                    && t.Content()
                        .unwrap()
                        .GetXml()
                        .unwrap()
                        .to_string()
                        .contains("Pesan baru")
            })
            .count()
    };
    let before = count();
    let mut app = App::default();
    app.cfg.notify = true;
    app.link = Some(Link::offline_event(Update::Line(
        "fixture".into(),
        String::new(),
        Line {
            transient: true,
            id: "fixture".into(),
            body: "local test".into(),
            mine: false,
            ms: 0,
            time: String::new(),
            status: "",
            image: None,
        },
    )));
    let _ = app.update(Msg::Tick);
    assert_eq!(app.chats[0].unread, 1);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(250));
        if count() > before {
            return;
        }
    }
    panic!("No new inbox toast");
}

#[test]
#[ignore = "Requires linked test account, app closed, notifications on and a fresh inbound message"]
fn live_inbox() {
    use windows::{UI::Notifications::ToastNotificationManager, core::h};
    let _lock = storage::init().unwrap();
    let mut app = App {
        cfg: config::Config::load(),
        ..Default::default()
    };
    assert!(app.cfg.notify);
    let count = || {
        ToastNotificationManager::History()
            .unwrap()
            .GetHistoryWithId(h!("Whazzap.Desktop"))
            .unwrap()
            .into_iter()
            .filter(|t| t.Group().is_ok_and(|g| g == "inbox"))
            .count()
    };
    let _ = app.update(Msg::Connect);
    let mut baseline = None;
    for _ in 0..900 {
        std::thread::sleep(Duration::from_millis(200));
        let _ = app.update(Msg::Tick);
        if !app.online {
            continue;
        }
        let unread = app.chats.iter().map(|c| c.unread).sum::<usize>();
        if let Some((initial, toasts)) = baseline {
            if unread > initial {
                println!("incoming event and unread observed");
                for _ in 0..40 {
                    std::thread::sleep(Duration::from_millis(200));
                    if count() > toasts {
                        println!("new inbox toast in Windows");
                        return;
                    }
                }
                panic!("No additional inbox toast")
            }
        } else {
            baseline = Some((unread, count()));
            println!("READY");
        }
    }
    panic!("no incoming event in test window");
}

#[test]
fn expired_session_blocks_late_events() {
    let mut app = App {
        online: true,
        active: "fixture".into(),
        draft: "fixture".into(),
        owner: "fixture".into(),
        chats: vec![Chat::default()],
        link: Some(Link::offline_event(Update::State(EXPIRED))),
        ..Default::default()
    };
    let _ = app.update(Msg::Tick);
    app.link = Some(Link::offline_event(Update::State(ONLINE)));
    let _ = app.update(Msg::Tick);
    assert!(app.chats.is_empty() && app.owner.is_empty() && app.draft.is_empty() && !app.online);
    assert_eq!(app.state, EXPIRED);
}

#[test]
fn draft_isolated_by_chat() {
    let mut a = App::default();
    for msg in [
        Msg::Open("a".into()),
        Msg::Draft("sample".into()),
        Msg::Open("b".into()),
    ] {
        let _ = a.update(msg);
    }
    assert!(a.draft.is_empty());
    let _ = a.update(Msg::Open("a".into()));
    assert_eq!(a.draft, "sample");
}
#[test]
fn login_history_is_ordered_and_deduplicated() {
    let mut app = App::default();
    for ms in [3, 1, 3, 2] {
        app.merge_history(vec![Chat {
            key: "x".into(),
            lines: vec![Line {
                id: ms.to_string(),
                ms,
                time: String::new(),
                mine: false,
                status: "",
                body: String::new(),
                transient: false,
                image: None,
            }],
            ..Default::default()
        }]);
    }
    assert_eq!(app.chats.len(), 1);
    assert_eq!(app.chats[0].unread, 0);
    assert_eq!(
        app.chats[0].lines.iter().map(|x| x.ms).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}
