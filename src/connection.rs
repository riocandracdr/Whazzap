use crate::domain::*;
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::Duration,
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use whatsapp_rust::wacore_binary::JidExt;
use whatsapp_rust::{
    Jid,
    download::DownloadLimits,
    media::{self, ImageOptions},
    prelude::*,
    upload::UploadOptions,
    wacore::download::MediaType,
    wacore::types::presence::ReceiptType,
};
const MAX_IMAGE: usize = 16 * 1024 * 1024;
pub enum Cmd {
    Answer(
        Box<whatsapp_rust::wacore::types::call::IncomingCall>,
        bool,
        tokio::sync::oneshot::Receiver<()>,
    ),
    Reject(Box<whatsapp_rust::wacore::types::call::IncomingCall>),
    Direct(String, bool, tokio::sync::oneshot::Receiver<()>),
    Play(Box<wa::Message>),
    Contacts,
    Recording(Receiver<Update>),
    CallLink(bool),
    Voice(String, Vec<u8>, u32),
    Profile(String),
    Directory(usize),
    Save(String, Vec<Chat>),
    Send(String, String),
    SendImage(String, PathBuf, String),
    Download(String, String, Image),
    History((String, String, bool, i64)),

    Stop(bool),
}
fn image_mime(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    match image::guess_format(bytes).ok()? {
        image::ImageFormat::Jpeg => Some(("image/jpeg", "jpg")),
        image::ImageFormat::Png => Some(("image/png", "png")),
        image::ImageFormat::WebP => Some(("image/webp", "webp")),
        _ => None,
    }
}
fn image_check(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.is_empty() || bytes.len() > MAX_IMAGE {
        return None;
    }
    image_mime(bytes)?;
    let im = image::load_from_memory(bytes).ok()?;
    let (w, h) = (im.width(), im.height());
    let thumb = im.thumbnail(96, 96);
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 70)
        .encode_image(&thumb.to_rgb8())
        .ok()?;
    Some((w, h, out))
}
fn incoming_image(m: &wa::message::ImageMessage) -> Image {
    Image {
        local: String::new(),
        remote: true,
        url: m.url.clone().unwrap_or_default(),
        direct_path: m.direct_path.clone().unwrap_or_default(),
        media_key: m.media_key.clone().unwrap_or_default(),
        file_sha256: m.file_sha256.clone().unwrap_or_default(),
        file_enc_sha256: m.file_enc_sha256.clone().unwrap_or_default(),
        file_length: m.file_length.unwrap_or(0),
        static_url: m.static_url.clone().unwrap_or_default(),
        mime: m.mimetype.clone().unwrap_or_else(|| "image/jpeg".into()),
        width: m.width.unwrap_or(0),
        height: m.height.unwrap_or(0),
    }
}
pub struct Link {
    pub rx: Receiver<Update>,
    pub tx: UnboundedSender<Cmd>,
    handle: Option<thread::JoinHandle<()>>,
}
impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Stop(false));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
impl Link {
    pub fn record(&self, key: String) -> std::sync::mpsc::Sender<bool> {
        let (stop, rx) = channel();
        let sender = self.tx.clone();
        let (result, events) = channel();
        let _ = sender.send(Cmd::Recording(events));
        thread::spawn(move || {
            let event = match record_audio(rx) {
                Some((bytes, seconds)) => Update::VoiceReady(key, bytes, seconds),
                None => Update::VoiceReady(key, Vec::new(), 0),
            };
            let _ = result.send(event);
        });
        stop
    }
    pub fn start() -> Self {
        let (out, rx) = channel();
        let (tx, input) = unbounded_channel();
        let handle = thread::spawn(move || {
            let result = tokio::runtime::Runtime::new()
                .ok()
                .and_then(|rt| rt.block_on(connect(out.clone(), input)));
            let _ = out.send(Update::End(if result.is_none() {
                "Gagal membuka sesi"
            } else {
                "Koneksi berakhir"
            }));
        });
        Self {
            rx,
            tx,
            handle: Some(handle),
        }
    }
}

async fn connect(
    out: Sender<Update>,
    mut input: tokio::sync::mpsc::UnboundedReceiver<Cmd>,
) -> Option<()> {
    let a = out.clone();
    let b = a.clone();
    let d = a.clone();
    let builder = Bot::builder();
    #[cfg(test)]
    let builder = builder.with_transport_factory(
        whatsapp_rust_tokio_transport::TokioWebSocketTransportFactory::new()
            .with_dialer(outage::Dial),
    );
    let bot = builder
        .with_backend(SqliteStore::open("session/store.db").await.ok()?)
        .on_qr_code(move |code, ttl| {
            let _ = a.send(Update::Qr(code.to_string(), ttl.as_secs()));
            async {}
        })
        .on_message(move |ctx| {
            let i = &ctx.info;
            let j = &i.source.chat;
            if i.is_status_stanza {
                let base = ctx.message.get_base_message();
                let caption = base
                    .image_message
                    .as_option()
                    .and_then(|m| m.caption.as_deref())
                    .or_else(|| base.video_message.as_option()?.caption.as_deref());
                if base.image_message.as_option().is_some()
                    || base.video_message.as_option().is_some()
                {
                    let _ = b.send(Update::Playback(i.id.to_string(), base.clone()));
                }
                if let Some(body) = ctx
                    .message
                    .text_content()
                    .or(caption)
                    .or_else(|| base.image_message.as_option().map(|_| "Foto"))
                    .or_else(|| base.video_message.as_option().map(|_| "Video"))
                {
                    let _ = b.send(Update::Status(
                        i.id.to_string(),
                        i.push_name.to_string(),
                        body.to_string(),
                        i.timestamp.as_millis(),
                    ));
                }
            } else if j.is_pn() || j.is_lid() || j.is_group() {
                let base = ctx.message.get_base_message();
                let image = base.image_message.as_option().map(incoming_image);
                let body = if let Some(img) = base.image_message.as_option() {
                    img.caption.clone().unwrap_or_default()
                } else {
                    ctx.message.text_content().unwrap_or_default().to_string()
                };
                let body = if base.audio_message.as_option().is_some() {
                    let _ = b.send(Update::Playback(i.id.to_string(), base.clone()));
                    "Pesan suara".into()
                } else {
                    body
                };
                if image.is_some() || !body.is_empty() {
                    let body = if j.is_group() && !i.source.is_from_me {
                        format!("{}\n{}", i.push_name, body)
                    } else {
                        body
                    };
                    let time = chrono::DateTime::from_timestamp_millis(i.timestamp.as_millis())
                        .map(|t| {
                            t.with_timezone(&chrono::Local)
                                .format("%d/%m %H:%M")
                                .to_string()
                        })
                        .unwrap_or_default();
                    let _ = b.send(Update::Line(
                        j.to_string(),
                        if j.is_group() {
                            String::new()
                        } else {
                            i.push_name.to_string()
                        },
                        Line {
                            transient: ctx.ephemeral_expiration.unwrap_or(0) > 0,
                            id: i.id.to_string(),
                            body,
                            mine: i.source.is_from_me,
                            ms: i.timestamp.as_millis(),
                            time,
                            status: "",
                            image,
                        },
                    ));
                }
            }
            async {}
        })
        .on_event(move |e, peer| {
            match &*e {
                Event::IncomingCall(offer) => {
                    if let whatsapp_rust::wacore::types::call::CallAction::Offer {
                        is_video,
                        group_jid: None,
                        ..
                    } = &offer.action
                        && !offer.offline
                    {
                        let _ = d.send(Update::Incoming(offer.clone(), *is_video));
                    }
                }
                Event::PairError(_) => {
                    let _ = d.send(Update::State("Pairing gagal. Coba ulang dari ponsel."));
                }
                Event::ClientOutdated(_) => {
                    let _ = d.send(Update::State("Versi klien ditolak server"));
                }
                Event::PairSuccess(_) => {
                    let _ = d.send(Update::State("Tertaut · Menunggu koneksi…"));
                }
                Event::ContactUpdate(contact) => {
                    let action = &contact.action;
                    if let Some(name) = action.full_name.as_ref().or(action.first_name.as_ref()) {
                        for key in [
                            Some(contact.jid.to_string()),
                            action.lid_jid.clone(),
                            action.pn_jid.clone(),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            let _ = d.send(Update::Name(key, name.to_string()));
                        }
                    }
                }
                Event::Connected(_) => {
                    if let Some(id) = peer.pn() {
                        let _ = d.send(Update::Owner(id.to_string()));
                        let _ = d.send(Update::Name(id.to_string(), peer.push_name()));
                    }
                    let _ = d.send(Update::State(ONLINE));
                }
                Event::Disconnected(_) => {
                    let _ = d.send(Update::State("Koneksi putus · Menyambungkan ulang…"));
                }
                Event::LoggedOut(_) => {
                    let _ = d.send(Update::State(EXPIRED));
                }
                Event::PairingQrCodesExhausted(_) => {
                    let _ = d.send(Update::State("Pairing gagal · QR kedaluwarsa"));
                }
                Event::HistorySync(blob) => {
                    if let Some(sync) = blob.get() {
                        let mut batch = Vec::new();
                        for p in &sync.pushnames {
                            if let (Some(id), Some(name)) = (&p.id, &p.pushname) {
                                let _ = d.send(Update::Name(id.to_string(), name.to_string()));
                            }
                        }
                        for conv in &sync.conversations {
                            let Ok(j) = conv.id.parse::<Jid>() else {
                                continue;
                            };
                            if !(j.is_pn() || j.is_lid() || j.is_group())
                                || conv.ephemeral_expiration.unwrap_or_default() > 0
                            {
                                continue;
                            }
                            let mut chat = Chat {
                                key: j.to_string(),
                                name: conv.name.as_deref().unwrap_or(&conv.id).to_string(),
                                ..Default::default()
                            };
                            for item in &conv.messages {
                                let Some(m) = item.message.as_option() else {
                                    continue;
                                };
                                let Some(msg) = m.message.as_option() else {
                                    continue;
                                };
                                let image_msg = msg.image_message.as_option();
                                let image = image_msg.map(incoming_image);
                                let mut body = msg
                                    .conversation
                                    .clone()
                                    .or_else(|| msg.extended_text_message.as_option()?.text.clone())
                                    .or_else(|| image_msg.and_then(|i| i.caption.clone()))
                                    .unwrap_or_default();
                                if msg.audio_message.as_option().is_some()
                                    && let Some(id) = &m.key.id
                                {
                                    let _ = d.send(Update::Playback(id.to_string(), msg.clone()));
                                    body = "Pesan suara".into();
                                }
                                if image.is_none() && body.is_empty() {
                                    continue;
                                }
                                let Some(id) = m.key.id.as_ref() else {
                                    continue;
                                };
                                let Some(t) = m
                                    .message_timestamp
                                    .and_then(|s| chrono::DateTime::from_timestamp(s as i64, 0))
                                else {
                                    continue;
                                };
                                chat.lines.push(Line {
                                    transient: false,
                                    id: id.to_string(),
                                    mine: m.key.from_me.unwrap_or(false),
                                    body,
                                    ms: t.timestamp_millis(),
                                    time: t
                                        .with_timezone(&chrono::Local)
                                        .format("%d/%m %H:%M")
                                        .to_string(),
                                    status: "",
                                    image,
                                });
                            }
                            if !chat.lines.is_empty() {
                                batch.push(chat)
                            }
                        }
                        if !batch.is_empty() {
                            let _ = d.send(Update::History(batch));
                        }
                    }
                }
                Event::Receipt(r) => {
                    let s = match r.r#type {
                        ReceiptType::Delivered => "Diterima",
                        ReceiptType::Read => "Dibaca",
                        _ => "",
                    };
                    if !s.is_empty() {
                        for id in &r.message_ids {
                            let _ = d.send(Update::Receipt(id.to_string(), s));
                        }
                    }
                }
                _ => {}
            }
            async {}
        })
        .build()
        .await
        .ok()?;
    let client = bot.client();
    // Accept bootstrap and recent history chunks on every new pairing.
    client.set_skip_history_sync(false);
    let mut run = tokio::spawn(bot.run());
    loop {
        let cmd = tokio::select! {
            _=&mut run=>break,
            cmd=input.recv()=>cmd?,
        };
        match cmd {
            Cmd::Answer(offer, video, stop) => {
                tokio::spawn(crate::calls::run(
                    client.clone(),
                    offer.from.to_string(),
                    video,
                    Some(offer),
                    out.clone(),
                    stop,
                ));
            }
            Cmd::Reject(offer) => {
                let client = client.clone();
                tokio::spawn(async move {
                    let _ = client
                        .voip()
                        .reject_call(
                            offer.action.call_id(),
                            &offer.from,
                            offer.action.call_creator(),
                        )
                        .await;
                });
            }
            Cmd::Direct(key, video, stop) => {
                tokio::spawn(crate::calls::run(
                    client.clone(),
                    key,
                    video,
                    None,
                    out.clone(),
                    stop,
                ));
            }
            Cmd::Play(msg) => {
                let c = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    let bytes = if let Some(a) = msg.audio_message.as_option() {
                        c.download(a, DownloadLimits::default()).await
                    } else if let Some(v) = msg.video_message.as_option() {
                        c.download(v, DownloadLimits::default()).await
                    } else if let Some(i) = msg.image_message.as_option() {
                        c.download(i, DownloadLimits::default()).await
                    } else {
                        return;
                    };
                    let ok = if let Ok(bytes) = bytes {
                        let photo = msg.image_message.as_option().is_some();
                        tokio::task::spawn_blocking(move || play_media(bytes, photo))
                            .await
                            .unwrap_or(false)
                    } else {
                        false
                    };
                    let _ = output.send(Update::Played(if ok {
                        ""
                    } else {
                        "Media gagal diputar. Periksa FFplay dan ketersediaan media."
                    }));
                });
            }
            Cmd::Contacts => {
                let client = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    if client
                        .resync_app_state_collection(whatsapp_rust::WAPatchName::CriticalUnblockLow)
                        .await
                        .is_err()
                    {
                        let _ = output.send(Update::Info("Sinkronisasi kontak gagal"));
                    }
                });
            }
            Cmd::Recording(events) => {
                let output = out.clone();
                tokio::task::spawn_blocking(move || {
                    if let Ok(event) = events.recv() {
                        let _ = output.send(event);
                    }
                });
            }
            Cmd::CallLink(video) => {
                let c = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    use whatsapp_rust::wacore::types::group_call::CallLinkMedia;
                    let media = if video {
                        CallLinkMedia::Video
                    } else {
                        CallLinkMedia::Audio
                    };
                    match c.voip().create_call_link(media).await {
                        Ok(link) => {
                            let _ = output.send(Update::CallLink(format!(
                                "https://call.whatsapp.com/{}/{}",
                                media.url_segment(),
                                link.token
                            )));
                        }
                        Err(_) => {
                            let _ = output.send(Update::State("Pengiriman tautan panggilan gagal"));
                        }
                    }
                });
            }
            Cmd::Voice(key, bytes, seconds) => {
                let c = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    let result = async {
                        let jid = key.parse::<Jid>().ok()?;
                        let upload = c
                            .upload(bytes, MediaType::Audio, UploadOptions::default())
                            .await
                            .ok()?;
                        let options = media::AudioOptions::default()
                            .with_duration_seconds(seconds)
                            .with_ptt(true);
                        let message = media::audio_message(upload, options);
                        let sent = c.send_message(jid, message.clone()).await.ok()?;
                        let _ = output.send(Update::Playback(sent.message_id.to_string(), message));
                        Some(sent)
                    }
                    .await;
                    if let Some(sent) = result {
                        let _ = output.send(Update::Line(
                            key,
                            String::new(),
                            Line {
                                transient: false,
                                id: sent.message_id.to_string(),
                                body: "Pesan suara".into(),
                                mine: true,
                                ms: chrono::Utc::now().timestamp_millis(),
                                time: chrono::Local::now().format("%d/%m %H:%M").to_string(),
                                status: "Terkirim",
                                image: None,
                            },
                        ));
                    } else {
                        let _ = output.send(Update::State("Pengiriman pesan suara gagal"));
                    }
                });
            }
            Cmd::Profile(key) => {
                let c = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    if let Ok(jid) = key.parse::<Jid>()
                        && let Ok(Some(entry)) = c.get_lid_pn_entry(&jid).await
                    {
                        let _ = output.send(Update::Alias(
                            format!("{}@lid", entry.lid),
                            format!("{}@s.whatsapp.net", entry.phone_number),
                        ));
                    }
                    let photo = tokio::time::timeout(Duration::from_secs(15), picture(&c, &key))
                        .await
                        .ok()
                        .flatten();
                    let _ = output.send(Update::Photo(key, photo));
                });
            }
            Cmd::Directory(tab) => {
                let c = client.clone();
                let output = out.clone();
                tokio::spawn(async move {
                    let entries = if tab == 2 {
                        c.newsletter().list_subscribed().await.ok().map(|list| {
                            list.into_iter()
                                .map(|n| (n.name, n.jid.to_string()))
                                .collect()
                        })
                    } else {
                        c.groups().list_participating().await.ok().map(|list| {
                            list.into_iter()
                                .filter(|g| {
                                    if tab == 3 {
                                        !g.is_parent_group()
                                    } else {
                                        g.is_parent_group()
                                    }
                                })
                                .map(|g| (g.subject.unwrap_or_default(), g.id.to_string()))
                                .collect()
                        })
                    };
                    let _ = output.send(Update::Directory(
                        tab,
                        entries.unwrap_or_else(|| vec![("Gagal memuat".into(), String::new())]),
                    ));
                });
            }
            Cmd::Stop(logout) => {
                if logout {
                    let result =
                        tokio::time::timeout(Duration::from_secs(15), client.logout()).await;
                    let confirmed = result.is_ok_and(|report| {
                        matches!(report.deregistration, DeregistrationOutcome::Confirmed)
                    });
                    let _ = out.send(Update::Revoked(confirmed));
                } else {
                    let _ = tokio::time::timeout(Duration::from_secs(5), client.shutdown()).await;
                }
                let _ = tokio::time::timeout(Duration::from_secs(2), &mut run).await;
                break;
            }
            Cmd::Save(owner, chats) => {
                if crate::storage::save(&owner, &chats).is_none() {
                    let _ = out.send(Update::Info("Riwayat lokal gagal disimpan"));
                }
            }
            Cmd::History((key, id, mine, ms)) => {
                let c = client.clone();
                let o = out.clone();
                tokio::spawn(async move {
                    if let Ok(j) = key.parse::<Jid>()
                        && c.fetch_message_history(&j, &id, mine, ms, 50).await.is_ok()
                    {
                        return;
                    }
                    let _ = o.send(Update::Info("Permintaan riwayat gagal"));
                });
            }
            Cmd::Send(key, body) => {
                let c = client.clone();
                let o = out.clone();
                tokio::spawn(async move {
                    if let Ok(j) = key.parse::<Jid>()
                        && c.is_session_ready()
                        && let Ok(Ok(sent)) = tokio::time::timeout(
                            Duration::from_secs(30),
                            c.send_text(j, body.clone()),
                        )
                        .await
                    {
                        let _ = o.send(Update::Line(
                            key,
                            String::new(),
                            Line {
                                transient: false,
                                id: sent.message_id.to_string(),
                                body,
                                mine: true,
                                ms: chrono::Utc::now().timestamp_millis(),
                                time: chrono::Local::now().format("%d/%m %H:%M").to_string(),
                                status: "Terkirim",
                                image: None,
                            },
                        ));
                    } else {
                        let _ = o.send(Update::State(
                            "Pengiriman belum terkonfirmasi. Periksa ponsel.",
                        ));
                    }
                });
            }
            Cmd::SendImage(key, path, caption) => {
                let c = client.clone();
                let o = out.clone();
                tokio::spawn(async move {
                    let result = async {
                        let bytes = tokio::fs::read(&path).await.ok()?;
                        let (mime, ext) = image_mime(&bytes)?;
                        let (width, height, thumb) = image_check(&bytes)?;
                        let j = key.parse::<Jid>().ok()?;
                        if !c.is_session_ready() {
                            return None;
                        }
                        let upload = c
                            .upload(bytes.clone(), MediaType::Image, UploadOptions::default())
                            .await
                            .ok()?;
                        let mut opts = ImageOptions::default()
                            .with_mimetype(mime)
                            .with_jpeg_thumbnail(thumb);
                        if !caption.trim().is_empty() {
                            opts = opts.with_caption(caption.trim().to_string());
                        }
                        let msg = media::image_message(upload, opts);
                        let sent = c.send_message(j, msg).await.ok()?;
                        Some((sent, bytes, mime, ext, width, height))
                    };
                    if let Ok(Some((sent, bytes, mime, ext, width, height))) =
                        tokio::time::timeout(Duration::from_secs(90), result).await
                    {
                        let id = sent.message_id.to_string();
                        let local =
                            crate::storage::save_media(&id, ext, &bytes).unwrap_or_default();
                        let _ = o.send(Update::Line(
                            key,
                            String::new(),
                            Line {
                                transient: false,
                                id,
                                body: caption.trim().to_string(),
                                mine: true,
                                ms: chrono::Utc::now().timestamp_millis(),
                                time: chrono::Local::now().format("%d/%m %H:%M").to_string(),
                                status: "Terkirim",
                                image: Some(Image {
                                    local,
                                    mime: mime.to_string(),
                                    width,
                                    height,
                                    ..Default::default()
                                }),
                            },
                        ));
                    } else {
                        let _ = o.send(Update::State(
                            "Pengiriman gambar belum terkonfirmasi. Periksa ponsel.",
                        ));
                    }
                });
            }
            Cmd::Download(key, id, image) => {
                let c = client.clone();
                let o = out.clone();
                tokio::spawn(async move {
                    let result = async {
                        let mut m = wa::message::ImageMessage::default();
                        m.url = Some(image.url.clone());
                        m.direct_path = Some(image.direct_path.clone());
                        m.media_key = Some(image.media_key.clone());
                        m.file_sha256 = Some(image.file_sha256.clone());
                        m.file_enc_sha256 = Some(image.file_enc_sha256.clone());
                        m.file_length = Some(image.file_length);
                        m.mimetype = Some(image.mime.clone());
                        if !image.static_url.is_empty() {
                            m.static_url = Some(image.static_url.clone());
                        }
                        let data = c.download(&m, DownloadLimits::default()).await.ok()?;
                        let (_, ext) = image_mime(&data)?;
                        crate::storage::save_media(&id, ext, &data)
                    };
                    let saved = tokio::time::timeout(Duration::from_secs(90), result)
                        .await
                        .ok()
                        .flatten();
                    let _ = o.send(Update::Media(key, id, saved));
                });
            }
        }
    }
    Some(())
}

fn play_media(bytes: Vec<u8>, photo: bool) -> bool {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new("ffplay.exe");
    cmd.args([
        "-loglevel",
        "error",
        "-window_title",
        "Whazzap Media",
        "-i",
        "pipe:0",
    ]);
    if !photo {
        cmd.arg("-autoexit");
    }
    let Ok(mut player) = cmd
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut pipe) = player.stdin.take() {
        let _ = pipe.write_all(&bytes);
    }
    player.wait().is_ok_and(|s| s.success())
}

#[test]
#[ignore = "Manual live group check with explicit permission"]
fn live_group_check() {
    assert_eq!(
        std::env::var("WHAZZAP_GROUP_TEST").as_deref(),
        Ok("Whazzap Test"),
        "Explicit live test opt-in required"
    );
    let _owner = crate::storage::init().unwrap();
    let link = Link::start();
    let mut target = None;
    let mut requested = false;
    let mut sent = 0;
    let mut received = false;
    let mut receipts = 0;
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 100 {
        let Ok(event) = link.rx.recv_timeout(Duration::from_millis(300)) else {
            continue;
        };
        match event {
            Update::State(ONLINE) if !requested => {
                requested = true;
                link.tx.send(Cmd::Directory(3)).unwrap();
            }
            Update::Directory(3, groups) if target.is_none() => {
                let matches = groups
                    .iter()
                    .filter(|(name, key)| name == "Whazzap Test" && key.ends_with("@g.us"))
                    .collect::<Vec<_>>();
                assert_eq!(matches.len(), 1, "Group unavailable or ambiguous");
                let key = matches[0].1.clone();
                target = Some(key.clone());
                let tone = std::process::Command::new("ffmpeg.exe")
                    .args([
                        "-v",
                        "error",
                        "-f",
                        "lavfi",
                        "-i",
                        "sine=frequency=440:duration=2",
                        "-c:a",
                        "libopus",
                        "-f",
                        "ogg",
                        "pipe:1",
                    ])
                    .output()
                    .unwrap();
                assert!(tone.status.success());
                assert!(play_media(tone.stdout.clone(), false));
                println!("Local audio playback OK");
                link.tx
                    .send(Cmd::Send(key.clone(), "Uji Whazzap".into()))
                    .unwrap();
                link.tx.send(Cmd::Voice(key, tone.stdout, 2)).unwrap();
                println!("Two requests submitted once");
            }
            Update::Line(key, _, line) if target.as_ref() == Some(&key) => {
                if line.mine && line.status == "Terkirim" {
                    sent += 1;
                    println!("Sent {sent}");
                }
                if !line.mine {
                    received = true;
                    println!("Incoming group message");
                }
            }
            Update::Receipt(..) => {
                receipts += 1;
            }
            Update::State(s) if s.starts_with("Pengiriman") => println!("{s}"),
            Update::End(_) => break,
            _ => {}
        }
        if sent == 2 && received {
            break;
        }
    }
    println!("Sent {sent}, received {received}, receipt events {receipts}");
    assert_eq!(sent, 2);
    assert!(received);
}
fn record_audio(stop: Receiver<bool>) -> Option<(Vec<u8>, u32)> {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows::Media::{Capture::*, MediaProperties::*};
    use windows::Storage::Streams::*;
    let capture = MediaCapture::new().ok()?;
    let settings = MediaCaptureInitializationSettings::new().ok()?;
    settings
        .SetStreamingCaptureMode(StreamingCaptureMode::Audio)
        .ok()?;
    capture
        .InitializeWithSettingsAsync(&settings)
        .ok()?
        .join()
        .ok()?;
    let stream = InMemoryRandomAccessStream::new().ok()?;
    let format = MediaEncodingProfile::CreateWav(AudioEncodingQuality::Medium).ok()?;
    capture
        .StartRecordToStreamAsync(&format, &stream)
        .ok()?
        .join()
        .ok()?;
    let start = std::time::Instant::now();
    let keep = stop.recv_timeout(Duration::from_secs(90)).unwrap_or(false);
    capture.StopRecordAsync().ok()?.join().ok()?;
    capture.Close().ok()?;
    if !keep {
        return None;
    }
    let length = u32::try_from(stream.Size().ok()?).ok()?;
    if length > 32_000_000 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    reader.LoadAsync(length).ok()?.join().ok()?;
    let mut bytes = vec![0; length as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    let mut encoder = Command::new("ffmpeg.exe")
        .args([
            "-v", "error", "-f", "wav", "-i", "pipe:0", "-ac", "1", "-c:a", "libopus", "-b:a",
            "32k", "-f", "ogg", "pipe:1",
        ])
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = encoder.stdin.take()?;
    thread::spawn(move || {
        let _ = input.write_all(&bytes);
    });
    let output = encoder.wait_with_output().ok()?;
    output
        .status
        .success()
        .then_some((output.stdout, start.elapsed().as_secs().max(1) as u32))
}
async fn picture(client: &Client, key: &str) -> Option<iced::widget::image::Handle> {
    use whatsapp_rust::{ProfilePictureRequest, ProfilePictureTarget, ProfilePictureType};
    let jid = key.parse::<Jid>().ok()?.to_non_ad();
    let request = ProfilePictureRequest::new(
        ProfilePictureTarget::Contact(&jid),
        ProfilePictureType::Preview,
    );
    let photo = client.pictures().lookup(request).await.ok()?.into_found()?;
    let host = photo.url.strip_prefix("https://")?.split('/').next()?;
    if !host.ends_with(".whatsapp.net") && !host.ends_with(".fbcdn.net") {
        return None;
    }
    let response = client
        .http_client()
        .execute(whatsapp_rust::http::HttpRequest::get(photo.url))
        .await
        .ok()?;
    if response.status_code != 200 || response.body.len() > 2_000_000 {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(response.body))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    reader.limits(limits);
    let mut pixels = reader
        .decode()
        .ok()?
        .resize_to_fill(96, 96, image::imageops::FilterType::Triangle)
        .to_rgba8();
    for (x, y, pixel) in pixels.enumerate_pixels_mut() {
        if (x as f32 - 47.5).powi(2) + (y as f32 - 47.5).powi(2) > 2304. {
            pixel[3] = 0;
        }
    }
    Some(iced::widget::image::Handle::from_rgba(
        96,
        96,
        pixels.into_raw(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn sqlite_bot_offline() {
        let path = std::env::temp_dir().join(format!("whazzap-test-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        let db = path.join("test.db");
        let store = SqliteStore::open(db.to_str().unwrap()).await.unwrap();
        let bot = Bot::builder().with_backend(store).build().await.unwrap();
        assert!(db.exists());
        assert!(!bot.client().is_session_ready());
        drop(bot);
        let _ = std::fs::remove_dir_all(path);
    }
}

#[cfg(test)]
impl Link {
    pub fn offline_event(event: Update) -> Self {
        let (out, rx) = channel();
        let (tx, _) = unbounded_channel();
        let _ = out.send(event);
        Self {
            rx,
            tx,
            handle: None,
        }
    }
}

#[cfg(test)]
mod outage {
    use super::*;
    use std::sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::SeqCst},
    };
    use whatsapp_rust_tokio_transport::{BoxedStream, StreamDialer, TokioTransportError};
    static SOCKET: Mutex<Option<std::net::TcpStream>> = Mutex::new(None);
    static OFFLINE: AtomicBool = AtomicBool::new(false);
    static BLOCKED: AtomicBool = AtomicBool::new(false);
    pub struct Dial;
    #[whatsapp_rust::async_trait]
    impl StreamDialer for Dial {
        async fn dial(&self, host: &str, port: u16) -> Result<BoxedStream, TokioTransportError> {
            if OFFLINE.load(SeqCst) {
                BLOCKED.store(true, SeqCst);
                return Err(std::io::Error::from(std::io::ErrorKind::NetworkUnreachable).into());
            }
            let socket = tokio::net::TcpStream::connect((host, port))
                .await?
                .into_std()?;
            *SOCKET.lock().unwrap() = Some(socket.try_clone()?);
            Ok(Box::new(tokio::net::TcpStream::from_std(socket)?))
        }
    }
    #[test]
    #[ignore = "Requires a linked account and the desktop client closed"]
    fn live_outage() {
        let _lock = crate::storage::init().unwrap();
        let link = Link::start();
        let start = std::time::Instant::now();
        let mut down = false;
        let mut cut = false;
        let mut restored = false;
        while start.elapsed().as_secs() < 95 {
            if cut && !restored && start.elapsed().as_secs() >= 15 {
                OFFLINE.store(false, SeqCst);
                restored = true;
                println!("network available, blocked retry={}", BLOCKED.load(SeqCst))
            }
            match link.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(Update::State(ONLINE)) if !cut => {
                    println!("online, cutting TCP");
                    cut = true;
                    OFFLINE.store(true, SeqCst);
                    SOCKET
                        .lock()
                        .unwrap()
                        .take()
                        .unwrap()
                        .shutdown(std::net::Shutdown::Both)
                        .unwrap();
                }
                Ok(Update::State(ONLINE)) if restored && down => {
                    println!("automatic reconnect after {} s", start.elapsed().as_secs());
                    return;
                }
                Ok(Update::State(s)) if s.starts_with("Koneksi putus") => {
                    down = true;
                    println!("disconnect observed")
                }
                Ok(Update::Qr(..) | Update::End(_) | Update::State(EXPIRED)) => {
                    panic!("session unavailable or ended")
                }
                _ => {}
            }
        }
        panic!("reconnect timeout, disconnected={down}")
    }
}
