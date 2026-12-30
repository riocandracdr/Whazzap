use super::*;
use iced::{
    Alignment::Center,
    Color, Element, Fill, Font, Theme,
    widget::{
        button, checkbox, column, container, horizontal_rule, horizontal_space, row, scrollable,
        text, text_input, tooltip, vertical_rule, vertical_space,
    },
};
fn rgb(n: u32) -> Color {
    Color::from_rgb8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
fn panel(bg: Color, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(bg.into()),
        border: iced::border::rounded(r),
        ..Default::default()
    }
}
fn primary(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(
            rgb(match status {
                button::Status::Hovered => 0x0e7a48,
                button::Status::Disabled => 0x74877c,
                _ => 0x005f36,
            })
            .into(),
        ),
        text_color: Color::WHITE,
        border: iced::border::rounded(9),
        ..Default::default()
    }
}
fn icon(glyph: char, size: f32) -> iced::widget::Text<'static> {
    text(glyph.to_string())
        .font(Font::with_name("Whazzap Symbols"))
        .size(size)
}
fn bold() -> Font {
    Font {
        weight: iced::font::Weight::Semibold,
        ..Font::with_name("Whazzap Title")
    }
}
fn tool(glyph: char, hint: &'static str, msg: Msg, active: bool) -> Element<'static, Msg> {
    let b = button(container(icon(glyph, 18.)).center(32))
        .padding(2)
        .style(if active { primary } else { button::text })
        .on_press(msg);
    tooltip(b, text(hint).size(13), tooltip::Position::FollowCursor)
        .style(container::rounded_box)
        .into()
}
fn short(s: &str, n: usize) -> String {
    let mut v = s
        .chars()
        .take(n)
        .collect::<String>()
        .replace(['\n', '\r'], " ");
    if s.chars().nth(n).is_some() {
        v.push('…')
    }
    v
}
fn picture(a: &App, key: &str, name: &str, size: u16) -> Element<'static, Msg> {
    if let Some(Some(photo)) = a.photos.get(key) {
        return iced::widget::image(photo.clone())
            .width(size)
            .height(size)
            .into();
    }
    if key == a.owner {
        return container(icon('\u{f0d3}', 22.)).center(size).into();
    }
    avatar(name)
}
fn avatar(name: &str) -> Element<'static, Msg> {
    if name.contains('@') {
        return container(icon('\u{f0d3}', 24.).color(rgb(0x44664f)))
            .center(44)
            .style(panel(rgb(0xc5ecce), 22.))
            .into();
    }
    let label = name
        .split('@')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_uppercase();
    let colors = [0xc5ecce, 0xd5e6ff, 0xffe0bd, 0xe6dafb, 0xbdebe7];
    let idx = name.bytes().fold(0usize, |n, b| (n + b as usize) % 5);
    container(text(label).font(bold()).size(16).color(rgb(0x153723)))
        .center(44)
        .style(panel(rgb(colors[idx]), 22.))
        .into()
}
impl App {
    pub(super) fn view(&self) -> Element<'_, Msg> {
        let dark = self.cfg.dark;
        let choose = move |l, d| rgb(if dark { d } else { l });
        let green = choose(0x005f36, 0x7cda9e);
        let bg = choose(0xf6fbf3, 0x101511);
        let side = choose(0xf0f5ee, 0x181d19);
        let paper = choose(0xffffff, 0x181d19);
        let outline = choose(0xbecabe, 0x414c43);
        let high = choose(0xe5eae2, 0x262b27);
        let selected = choose(0xc5ecce, 0x2c4e38);
        let muted = choose(0x3f4941, 0xbecabe);
        let ink = choose(0x181d19, 0xdfe4dd);
        let status = if self.online {
            rgb(0x16ad60)
        } else if self.link.is_some() && self.state != EXPIRED {
            rgb(0xe6a121)
        } else {
            rgb(0xc35148)
        };
        let dot = tooltip(
            container(iced::widget::Space::new(10, 10)).style(panel(status, 6.)),
            text(if self.state.is_empty() {
                "Offline"
            } else {
                self.state
            })
            .size(13),
            tooltip::Position::Bottom,
        )
        .style(container::rounded_box);
        let bar = container(
            row![
                iced::widget::image(iced::widget::image::Handle::from_bytes(
                    &include_bytes!(concat!(env!("OUT_DIR"), "/whazzap.png"))[..]
                ))
                .width(24)
                .height(24),
                text(if self.settings {
                    "Whazzap — Pengaturan"
                } else {
                    "Whazzap"
                })
                .font(bold())
                .size(12),
                dot,
                horizontal_space(),
                if self.settings {
                    action('\u{e5c4}', "Kembali ke Chat", Msg::GoChat)
                } else {
                    action('\u{e326}', "Perangkat", Msg::Section(4))
                },
                action(
                    if dark { '\u{e518}' } else { '\u{e51c}' },
                    if dark { "Terang" } else { "Gelap" },
                    Msg::ToggleTheme
                )
            ]
            .spacing(8)
            .align_y(Center),
        )
        .padding([0, 16])
        .height(40)
        .align_y(Center)
        .style(panel(side, 0.));
        let total: usize = self.chats.iter().map(|c| c.unread).sum();
        let chat = rail_item('\u{e0c9}', "Chat (Ctrl+1)", Msg::GoChat, !self.settings);
        let top: Element<Msg> = if total > 0 {
            iced::widget::stack![
                chat,
                container(
                    container(
                        text(if total > 99 {
                            "99+".to_string()
                        } else {
                            total.to_string()
                        })
                        .size(11)
                        .color(Color::WHITE)
                    )
                    .center(19)
                    .style(panel(rgb(0x005f36), 12.))
                )
                .align_right(40)
            ]
            .into()
        } else {
            chat
        };
        let profile = button(
            container(picture(self, &self.owner, "", 36))
                .center(36)
                .style(panel(selected, 18.)),
        )
        .padding(0)
        .style(button::text)
        .on_press(Msg::Section(0));
        let nav = container(
            column![
                top,
                rail_item('\u{e917}', "Status", Msg::Directory(4), self.tab == 4),
                rail_item('\u{f233}', "Komunitas", Msg::Directory(1), self.tab == 1),
                rail_item('\u{ef49}', "Channel", Msg::Directory(2), self.tab == 2),
                rail_item('\u{f0d4}', "Panggilan", Msg::Directory(5), self.tab == 5),
                vertical_space(),
                rail_item('\u{e429}', "Tampilan", Msg::Section(1), false),
                rail_item(
                    '\u{e8b8}',
                    "Pengaturan (Ctrl+,)",
                    Msg::Section(1),
                    self.settings
                ),
                profile
            ]
            .align_x(Center)
            .spacing(8),
        )
        .width(56)
        .align_x(Center)
        .padding([12, 0])
        .style(panel(side, 0.));
        let content: Element<Msg> = if self.settings {
            settings_view(self)
        } else if self.tab != 0 {
            let title = ["", "Komunitas", "Channel", "Grup", "Status", "Panggilan"][self.tab];
            let mut page = column![
                text(title).font(head()).size(24),
                action('\u{e5c4}', "Kembali ke Chat", Msg::GoChat)
            ]
            .spacing(12)
            .padding(24);
            if self.tab == 5 {
                page = page.push(text(self.call_status));
                if self.microphone == Some(false) {
                    page=page.push(text("Windows belum mendeteksi mikrofon. Sambungkan mikrofon lalu buka kembali Panggilan.").size(14));
                }
                if let Some((offer, video)) = &self.incoming {
                    page = page
                        .push(text(format!(
                            "Panggilan {} dari {}",
                            if *video { "video" } else { "suara" },
                            offer.notify.as_deref().unwrap_or("kontak")
                        )))
                        .push(
                            row![
                                button("Jawab").on_press(Msg::Answer(true)),
                                button("Tolak").on_press(Msg::Answer(false))
                            ]
                            .spacing(12),
                        );
                }
                if let Some(frame) = &self.frame {
                    page = page.push(iced::widget::image(frame.clone()).width(Fill).height(360));
                }
                if self.call_stop.is_some() {
                    page = page.push(
                        button("Akhiri panggilan")
                            .style(button::danger)
                            .on_press(Msg::Hangup),
                    );
                }
                page = page.push(
                    row![
                        button("Buat tautan suara")
                            .on_press_maybe(self.online.then_some(Msg::Call(false))),
                        button("Buat tautan video")
                            .on_press_maybe(self.online.then_some(Msg::Call(true)))
                    ]
                    .spacing(12),
                );
                if !self.call_link.is_empty() {
                    page = page
                        .push(text(&self.call_link))
                        .push(button("Salin tautan").on_press(Msg::CopyCall));
                }
            } else if self.tab == 4 {
                page = page.push(text("Status yang diterima selama sesi ini").size(14));
                for (id, name, body, ms) in self.statuses.iter().rev() {
                    if chrono::Utc::now().timestamp_millis() - ms < 86400000 {
                        page = page.push(
                            container(
                                column![
                                    text(name).font(bold()),
                                    text(body),
                                    button("Buka media").on_press_maybe(
                                        self.playback
                                            .contains_key(id)
                                            .then(|| Msg::Play(id.clone()))
                                    )
                                ]
                                .spacing(8),
                            )
                            .width(Fill)
                            .padding(16)
                            .style(panel(paper, 12.)),
                        );
                    }
                }
            } else if self.entries.is_empty() {
                page = page.push(text(if self.online {
                    "Daftar kosong"
                } else {
                    "Offline"
                }))
            }
            for (name, key) in &self.entries {
                if self.tab == 3 && !key.is_empty() {
                    page = page.push(
                        button(text(if name.is_empty() { key } else { name }))
                            .style(highlight(false))
                            .width(Fill)
                            .padding(12)
                            .on_press(Msg::OpenGroup(key.clone(), name.clone())),
                    );
                    continue;
                }
                page = page.push(
                    container(text(if name.is_empty() { key } else { name }))
                        .padding(12)
                        .style(panel(paper, 8.))
                        .width(Fill),
                )
            }
            scrollable(page).width(Fill).height(Fill).into()
        } else if self.qr.is_some() || (!self.online && self.chats.is_empty()) {
            let steps = column![
                text("Sambungkan ke\nWhazzap Desktop").size(32),
                text("1    Buka WhatsApp di ponsel Anda."),
                text("2    Pilih Perangkat tertaut di Menu atau Pengaturan."),
                text("3    Ketuk Tautkan perangkat lalu pindai kode QR."),
                text("Klien tidak resmi. Penggunaan dapat berisiko pembatasan akun.")
                    .size(14)
                    .color(green)
            ]
            .spacing(22)
            .width(320);
            let side: Element<Msg> = if let Some((q, _)) = &self.qr {
                pairing_grid(q)
            } else if self.state == EXPIRED {
                text("Buka Pengaturan untuk menghapus sesi lama.").into()
            } else if self.link.is_none() {
                button("Sambungkan perangkat")
                    .style(primary)
                    .padding(14)
                    .on_press(Msg::Connect)
                    .into()
            } else {
                text(self.state).into()
            };
            container(
                container(
                    row![steps, container(side).center_x(338)]
                        .spacing(16)
                        .align_y(Center),
                )
                .padding(18)
                .style(container::rounded_box),
            )
            .center(Fill)
            .into()
        } else {
            let mut list = column![].spacing(3).padding([0, 8]);
            let mut visible = 0;
            let query = self.search.to_lowercase();
            for c in &self.chats {
                if self.unread_only && c.unread == 0 {
                    continue;
                }
                if !query.is_empty()
                    && !format!("{} {}", self.label(c), c.key)
                        .to_lowercase()
                        .contains(&query)
                {
                    continue;
                }
                visible += 1;
                let last = c.lines.last();
                let preview = if let Some(d) = self.drafts.get(&c.key) {
                    format!("Draf: {}", short(d, 20))
                } else {
                    last.map(line_preview).unwrap_or_default()
                };
                let time = last.map(list_time).unwrap_or_default();
                let title = row![
                    text(short(self.label(c), 19))
                        .shaping(iced::widget::text::Shaping::Advanced)
                        .font(bold())
                        .size(14)
                        .width(Fill),
                    text(time)
                        .size(12)
                        .color(if c.unread > 0 { green } else { muted })
                ]
                .align_y(Center);
                let mut summary = row![
                    text(preview)
                        .shaping(iced::widget::text::Shaping::Advanced)
                        .size(12)
                        .color(muted)
                        .width(Fill)
                ]
                .align_y(Center);
                if c.unread > 0 {
                    summary = summary.push(
                        container(text(c.unread.to_string()).size(11).color(Color::WHITE))
                            .padding([2, 7])
                            .style(panel(rgb(0x005f36), 12.)),
                    )
                }
                let chosen = self.active == c.key;
                list = list.push(
                    button(
                        row![
                            picture(self, &c.key, self.label(c), 44),
                            column![title, summary].spacing(4).width(Fill)
                        ]
                        .spacing(12)
                        .align_y(Center),
                    )
                    .padding(8)
                    .width(Fill)
                    .on_press(Msg::Open(c.key.clone()))
                    .style(move |_, s| button::Style {
                        background: Some(
                            if chosen {
                                choose(0xdfe4dd, 0x313631)
                            } else if s == button::Status::Hovered {
                                paper
                            } else {
                                side
                            }
                            .into(),
                        ),
                        text_color: ink,
                        border: iced::border::rounded(10),
                        ..Default::default()
                    }),
                )
            }
            if visible == 0 {
                list = list.push(
                    container(
                        text(if self.unread_only {
                            "Tidak ada chat belum dibaca"
                        } else {
                            "Tidak ada percakapan"
                        })
                        .size(14)
                        .color(muted),
                    )
                    .padding(16),
                )
            }
            let filter = |label: &'static str, v: bool| {
                button(text(label).size(12))
                    .padding([5, 12])
                    .style(move |_, s| button::Style {
                        background: Some(
                            if self.unread_only == v {
                                selected
                            } else if s == button::Status::Hovered {
                                bg
                            } else {
                                high
                            }
                            .into(),
                        ),
                        text_color: if self.unread_only == v { green } else { muted },
                        border: iced::border::rounded(18),
                        ..Default::default()
                    })
                    .on_press(Msg::Filter(v))
            };
            let mut controls = column![
                row![
                    text("Chat").font(head()).size(20).width(Fill),
                    tool('\u{f88d}', "Pilih chat", Msg::FocusSearch, false),
                    tool(
                        '\u{e152}',
                        "Filter belum dibaca",
                        Msg::Filter(!self.unread_only),
                        self.unread_only
                    )
                ]
                .align_y(Center),
                container(
                    row![
                        icon('\u{ef7a}', 17.).color(muted),
                        text_input("Cari percakapan", &self.search)
                            .id(text_input::Id::new("search"))
                            .style(|t, s| {
                                let mut v = field(t, s);
                                v.background = Color::TRANSPARENT.into();
                                v.border = iced::Border::default();
                                v
                            })
                            .padding(3)
                            .size(13)
                            .on_input(Msg::Search)
                    ]
                    .align_y(Center)
                    .spacing(8)
                )
                .padding([5, 10])
                .style(surface(paper, outline, 8.)),
                row![
                    filter("Semua", false),
                    filter("Belum dibaca", true),
                    button(text("Grup").size(12))
                        .padding([5, 12])
                        .style(highlight(false))
                        .on_press(Msg::Directory(3))
                ]
                .spacing(8)
            ]
            .spacing(12)
            .padding(16);
            if !self.history.is_empty()
                && self.history != "Riwayat lokal dimuat"
                && self.history != "Riwayat diterima"
            {
                controls = controls.push(text(self.history).size(12).color(muted))
            }
            if !self.online && self.link.is_none() {
                controls = controls.push(button("Coba lagi").style(primary).on_press(Msg::Connect))
            }
            let left = container(column![controls, scrollable(list.width(Fill)).height(Fill)])
                .width(320)
                .height(Fill)
                .style(panel(side, 0.));
            let right: Element<Msg> = if let Some(c) =
                self.chats.iter().find(|c| c.key == self.active)
            {
                let header = container(
                    row![
                        picture(self, &c.key, self.label(c), 44),
                        button(
                            column![
                                text(short(self.label(c), 24))
                                    .shaping(iced::widget::text::Shaping::Advanced)
                                    .font(bold())
                                    .size(16),
                                text("Info kontak").size(12).color(muted)
                            ]
                            .spacing(2)
                        )
                        .style(button::text)
                        .on_press(Msg::Drawer)
                        .width(Fill),
                        tool('\u{e04b}', "Panggilan video", Msg::Direct(true), false),
                        tool('\u{f0d4}', "Panggilan suara", Msg::Direct(false), false),
                        tool('\u{f7e5}', "Info kontak", Msg::Drawer, self.drawer),
                        tool(
                            '\u{ef7a}',
                            "Cari pesan (Ctrl+F)",
                            Msg::Find(if self.find.is_some() {
                                None
                            } else {
                                Some(String::new())
                            }),
                            false
                        )
                    ]
                    .align_y(Center)
                    .spacing(12),
                )
                .padding([8, 16])
                .style(panel(paper, 0.));
                let mut pane = column![header];
                if let Some(q) = &self.find {
                    pane = pane.push(
                        container(
                            row![
                                icon('\u{ef7a}', 18.).color(muted),
                                text_input("Cari pesan dalam percakapan ini...", q)
                                    .id(text_input::Id::new("find"))
                                    .style(field)
                                    .on_input(|s| Msg::Find(Some(s)))
                                    .padding(8),
                                text(format!(
                                    "{} hasil",
                                    c.lines
                                        .iter()
                                        .filter(|l| l
                                            .body
                                            .to_lowercase()
                                            .contains(&q.to_lowercase()))
                                        .count()
                                ))
                                .size(12)
                                .color(muted),
                                tool('\u{e5cd}', "Tutup pencarian", Msg::Find(None), false)
                            ]
                            .spacing(8)
                            .align_y(Center),
                        )
                        .padding(10),
                    )
                }
                let mut lines = column![
                    container(
                        button(text("Muat 50 pesan sebelumnya").size(12))
                            .style(button::text)
                            .on_press_maybe(self.online.then_some(Msg::Older))
                    )
                    .center_x(Fill)
                ]
                .spacing(6)
                .padding(14);
                let mut day = String::new();
                let mut found = false;
                let filter = self.find.as_deref().unwrap_or("").to_lowercase();
                for l in &c.lines {
                    if !filter.is_empty() && !l.body.to_lowercase().contains(&filter) {
                        continue;
                    }
                    found = true;
                    let date = chrono::DateTime::from_timestamp_millis(l.ms)
                        .map(|t| {
                            t.with_timezone(&chrono::Local)
                                .format("%d/%m/%Y")
                                .to_string()
                        })
                        .unwrap_or_default();
                    if date != day {
                        day = date;
                        let today = chrono::Local::now().format("%d/%m/%Y").to_string();
                        lines = lines.push(
                            container(
                                container(
                                    text(if day == today {
                                        "Hari ini".to_string()
                                    } else {
                                        day.clone()
                                    })
                                    .size(12)
                                    .color(muted),
                                )
                                .padding([4, 11])
                                .style(panel(side, 12.)),
                            )
                            .center_x(Fill)
                            .padding(6),
                        )
                    }
                    let time = l.time.split_whitespace().last().unwrap_or("");
                    let mut meta = row![text(time).font(mono()).size(11).color(muted)]
                        .spacing(4)
                        .align_y(Center);
                    if l.mine && !l.status.is_empty() {
                        meta = meta.push(
                            tooltip(
                                text(if l.status == "Terkirim" {
                                    "\u{e876}"
                                } else {
                                    "\u{e877}"
                                })
                                .font(Font::with_name("Whazzap Symbols"))
                                .size(12)
                                .color(if l.status == "Dibaca" {
                                    choose(0x00639a, 0x77ccff)
                                } else {
                                    muted
                                }),
                                text(l.status).size(12),
                                tooltip::Position::Top,
                            )
                            .style(container::rounded_box),
                        )
                    }
                    let mut content = column![].spacing(6).align_x(iced::Alignment::End);
                    if self.playback.contains_key(&l.id) {
                        content = content.push(
                            button("Putar pesan suara")
                                .on_press_maybe(self.online.then(|| Msg::Play(l.id.clone()))),
                        );
                    }
                    if let Some(img) = &l.image {
                        if let Some(Some(viewed)) = self.media.get(&l.id) {
                            let (w, h) = fit_media(viewed.width, viewed.height, 360., 260.);
                            content = content.push(
                                container(
                                    iced::widget::image(viewed.handle.clone())
                                        .content_fit(iced::ContentFit::Contain)
                                        .width(w)
                                        .height(h),
                                )
                                .style(surface(paper, outline, 8.)),
                            );
                        } else if !img.local.is_empty() {
                            content =
                                content.push(text("Gambar tidak tersedia").size(13).color(muted));
                        } else if img.remote {
                            if self.downloading.contains(&l.id) {
                                content =
                                    content.push(text("Mengunduh gambar...").size(13).color(muted));
                            } else {
                                content = content.push(
                                    button(text("Unduh gambar").size(13))
                                        .style(button::secondary)
                                        .padding([5, 10])
                                        .on_press_maybe(
                                            self.online.then(|| Msg::Download(l.id.clone())),
                                        ),
                                );
                            }
                        }
                    }
                    if !l.body.is_empty() {
                        content = content.push(
                            text(&l.body)
                                .shaping(iced::widget::text::Shaping::Advanced)
                                .size(15)
                                .color(ink),
                        );
                    }
                    content = content.push(meta);
                    let bubble = container(content).padding(12).max_width(512).style(surface(
                        if l.mine { selected } else { paper },
                        if l.mine { selected } else { outline },
                        12.,
                    ));
                    lines = lines.push(if l.mine {
                        container(bubble).align_right(Fill)
                    } else {
                        container(bubble).align_left(Fill)
                    })
                }
                if !found {
                    lines = lines.push(
                        container(text("Pesan tidak ditemukan").size(14).color(muted))
                            .center_x(Fill),
                    )
                }
                let pending = self.pending_active();
                let mut compose = column![].spacing(8);
                if self.recording.is_some() {
                    compose = compose.push(
                        row![
                            text("Merekam · maks. 90 detik"),
                            button("Selesai").on_press(Msg::StopRecord(true)),
                            button("Batal").on_press(Msg::StopRecord(false))
                        ]
                        .spacing(8),
                    );
                } else if self.encoding {
                    compose = compose.push(text("Memproses rekaman…"));
                } else if let Some((_, _, seconds)) = &self.voice {
                    compose = compose.push(
                        row![
                            text(format!("Rekaman {seconds} detik")),
                            button("Kirim suara").on_press(Msg::SendVoice),
                            button("Hapus").on_press(Msg::StopRecord(false))
                        ]
                        .spacing(8),
                    );
                }
                if let Some(p) = pending {
                    let (pw, ph) = fit_media(p.preview.width, p.preview.height, 64., 64.);
                    compose = compose.push(
                        container(
                            row![
                                iced::widget::image(p.preview.handle.clone())
                                    .content_fit(iced::ContentFit::Contain)
                                    .width(pw)
                                    .height(ph),
                                column![
                                    text("Gambar siap dikirim").size(12).font(bold()),
                                    text(short(&p.name, 34)).size(12).color(muted)
                                ]
                                .spacing(3)
                                .width(Fill),
                                tool('\u{e5cd}', "Hapus gambar", Msg::RemoveAttachment, false)
                            ]
                            .align_y(Center)
                            .spacing(10),
                        )
                        .padding(8)
                        .width(Fill)
                        .style(panel(high, 8.)),
                    );
                }
                let placeholder = if pending.is_some() {
                    "Tambah keterangan gambar...".to_string()
                } else {
                    format!("Ketik pesan kepada {}...", short(self.label(c), 24))
                };
                compose = compose.push(
                    row![
                        tool('\u{e813}', "Emoji", Msg::Emoji, self.emoji),
                        tool(
                            '\u{e226}',
                            "Lampirkan gambar",
                            Msg::Attach,
                            pending.is_some()
                        ),
                        text_input(&placeholder, &self.draft)
                            .style(field)
                            .on_input(Msg::Draft)
                            .on_submit(Msg::Send)
                            .padding(12)
                            .size(15),
                        tool(
                            '\u{e31d}',
                            "Rekam pesan suara",
                            Msg::Record,
                            self.recording.is_some()
                        ),
                        button(container(icon('\u{e163}', 18.)).center(24))
                            .style(primary)
                            .padding(6)
                            .on_press_maybe(
                                (self.online
                                    && (!self.draft.trim().is_empty() || pending.is_some()))
                                .then_some(Msg::Send)
                            )
                    ]
                    .align_y(Center)
                    .spacing(10),
                );
                if self.emoji {
                    let mut choices = row![].spacing(4);
                    for ch in "😀😂😍🥰😊😅😢😎👍🙏🔥🎉".chars() {
                        choices = choices.push(
                            button(
                                text(ch.to_string())
                                    .font(Font::with_name("Segoe UI Emoji"))
                                    .size(21),
                            )
                            .style(button::text)
                            .on_press(Msg::Insert(ch)),
                        );
                    }
                    pane = pane.push(
                        scrollable(choices)
                            .direction(scrollable::Direction::Horizontal(Default::default())),
                    );
                }
                let composer = container(compose).padding([12, 16]).style(panel(paper, 0.));
                pane.push(
                    scrollable(lines.width(Fill))
                        .id(scrollable::Id::new("chat"))
                        .height(Fill),
                )
                .push(composer)
                .width(Fill)
                .into()
            } else {
                container(
                    column![
                        iced::widget::image(iced::widget::image::Handle::from_bytes(
                            &include_bytes!(concat!(env!("OUT_DIR"), "/whazzap.png"))[..]
                        ))
                        .width(88)
                        .height(88),
                        text("Whazzap Desktop").font(bold()).size(26).color(ink),
                        text(if self.chats.is_empty() {
                            "Belum ada pesan"
                        } else {
                            "Pilih percakapan untuk mulai berkirim pesan."
                        })
                        .color(muted)
                        .size(14)
                    ]
                    .spacing(14)
                    .align_x(Center),
                )
                .center(Fill)
                .into()
            };
            let base = row![left, vertical_rule(1), right].height(Fill);
            if self.drawer
                && let Some(c) = self.chats.iter().find(|c| c.key == self.active)
            {
                let details = container(
                    column![
                        row![
                            text("Info Kontak").size(16).font(bold()).width(Fill),
                            tool('\u{e5cd}', "Tutup", Msg::Drawer, false)
                        ]
                        .align_y(Center),
                        horizontal_rule(1),
                        picture(self, &c.key, self.label(c), 44),
                        text(self.label(c)).size(20).font(head()),
                        text(&c.key).size(12).color(muted),
                        horizontal_rule(1),
                        text(format!("{} pesan teks", c.lines.len())).size(14),
                        action('\u{ef7a}', "Cari pesan", Msg::Find(Some(String::new())))
                    ]
                    .align_x(Center)
                    .spacing(16),
                )
                .width(320)
                .height(Fill)
                .padding(16)
                .style(surface(side, outline, 0.));
                iced::widget::stack![
                    base,
                    container(iced::widget::opaque(details)).align_right(Fill)
                ]
                .into()
            } else {
                base.into()
            }
        };
        let mut layout = column![bar, horizontal_rule(1)];
        if !self.error.is_empty() {
            layout = layout.push(container(text(self.error).size(14)).padding(8))
        }
        container(layout.push(row![nav, vertical_rule(1), content].height(Fill)))
            .style(move |_| container::Style {
                background: Some(bg.into()),
                text_color: Some(ink),
                ..Default::default()
            })
            .into()
    }
}
// Render solid runs directly through Iced layout, with four quiet modules per side.
fn pairing_grid(code: &qrcode::QrCode) -> Element<'static, Msg> {
    let n = code.width();
    let cell = (336 / (n + 8)).max(1) as f32;
    let mut grid = column![];
    for y in 0..n {
        let mut strip = row![];
        let mut x = 0;
        while x < n {
            let start = x;
            let dark = code[(x, y)] == qrcode::Color::Dark;
            x += 1;
            while x < n && (code[(x, y)] == qrcode::Color::Dark) == dark {
                x += 1;
            }
            let block = iced::widget::Space::new((x - start) as f32 * cell, cell);
            strip = strip.push(container(block).style(move |_| container::Style {
                background: Some(if dark { Color::BLACK } else { Color::WHITE }.into()),
                ..Default::default()
            }));
        }
        grid = grid.push(strip);
    }
    container(grid)
        .padding(4. * cell)
        .style(|_| container::Style {
            background: Some(Color::WHITE.into()),
            ..Default::default()
        })
        .into()
}

fn field(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut style = text_input::default(theme, status);
    style.border.radius = 8.into();
    style.background = rgb(if theme.extended_palette().is_dark {
        0x1c211d
    } else {
        0xf0f5ee
    })
    .into();
    style.border.color = if matches!(status, text_input::Status::Focused) {
        rgb(0x0e7a48)
    } else {
        theme.extended_palette().background.weak.color
    };
    style.placeholder = if theme.extended_palette().is_dark {
        rgb(0xbecabe)
    } else {
        rgb(0x606f64)
    };
    style
}
fn surface(color: Color, line: Color, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(color.into()),
        border: iced::border::rounded(r).width(1).color(line),
        ..Default::default()
    }
}
fn head() -> Font {
    Font::with_name("Whazzap Head")
}
fn mono() -> Font {
    Font::with_name("Whazzap Mono")
}
fn highlight(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |t, s| {
        let d = t.extended_palette().is_dark;
        let color = if active {
            Some(if d { 0x2c4e38 } else { 0xc5ecce })
        } else if s == button::Status::Hovered {
            Some(if d { 0x262b27 } else { 0xe5eae2 })
        } else {
            None
        };
        button::Style {
            background: color.map(|v| rgb(v).into()),
            text_color: rgb(match (d, active) {
                (false, false) => 0x3f4941,
                (false, true) => 0x005f36,
                (true, true) => 0x7cda9e,
                _ => 0xbecabe,
            }),
            border: iced::border::rounded(8),
            ..Default::default()
        }
    }
}
fn action(g: char, title: &'static str, m: Msg) -> Element<'static, Msg> {
    button(
        row![icon(g, 16.), text(title).size(12)]
            .spacing(5)
            .align_y(Center),
    )
    .style(highlight(false))
    .on_press(m)
    .padding([5, 8])
    .into()
}
fn rail_item(g: char, title: &'static str, m: Msg, on: bool) -> Element<'static, Msg> {
    tooltip(
        button(container(icon(g, 21.)).center(40))
            .style(highlight(on))
            .on_press(m)
            .padding(0),
        text(title).size(12),
        tooltip::Position::Right,
    )
    .style(container::rounded_box)
    .into()
}
fn settings_view(a: &App) -> Element<'_, Msg> {
    let dark = a.cfg.dark;
    let pick = |l, d| rgb(if dark { d } else { l });
    let side = pick(0xf0f5ee, 0x181d19);
    let paper = pick(0xffffff, 0x1c211d);
    let muted = pick(0x3f4941, 0xbecabe);
    let line = pick(0xbecabe, 0x414c43);
    let green = pick(0x005f36, 0x7cda9e);
    let tabs = [
        ('\u{f0d3}', "Profil"),
        ('\u{e40a}', "Tampilan & Tema"),
        ('\u{e7f5}', "Notifikasi"),
        ('\u{e899}', "Privasi"),
        ('\u{e326}', "Perangkat Tertaut"),
        ('\u{e1db}', "Penyimpanan"),
        ('\u{e312}', "Pintasan Keyboard"),
        ('\u{e8fd}', "Bantuan"),
    ];
    let mut menu = column![container(text("Pengaturan").font(head()).size(20)).padding(8)]
        .spacing(4)
        .padding(12);
    for (i, (glyph, title)) in tabs.iter().enumerate() {
        let active = a.section == i;
        menu = menu.push(
            button(
                row![
                    icon(*glyph, 20.),
                    text(*title).size(14).font(if active {
                        bold()
                    } else {
                        Font::with_name("Whazzap Body")
                    })
                ]
                .align_y(Center)
                .spacing(12),
            )
            .width(Fill)
            .padding(9)
            .style(move |t, s| {
                let mut st = highlight(false)(t, s);
                if active {
                    st.background = Some(rgb(if dark { 0x313631 } else { 0xdfe4dd }).into());
                }
                st
            })
            .on_press(Msg::Section(i)),
        );
    }
    let id = a.owner.split([':', '@']).next().unwrap_or_default();
    let account = if id.is_empty() {
        "Belum ada akun".to_string()
    } else {
        format!("+{id}")
    };
    let portrait = container(picture(a, &a.owner, "", 64))
        .center(64)
        .style(panel(pick(0xc5ecce, 0x2c4e38), 32.));
    let card = |content: Element<'static, Msg>| {
        container(content)
            .padding(16)
            .width(Fill)
            .style(surface(paper, line, 12.))
    };
    let profile = card(
        row![
            portrait,
            column![
                text(
                    a.names
                        .get(&a.owner)
                        .cloned()
                        .unwrap_or_else(|| "Profil Anda".into())
                )
                .font(bold())
                .size(16),
                text(account).color(muted).size(13)
            ]
            .spacing(5)
            .width(Fill),
            action('\u{e326}', "Perangkat", Msg::Section(4))
        ]
        .align_y(Center)
        .spacing(12)
        .into(),
    );
    let theme = |d: bool| {
        button(
            row![
                icon(if d { '\u{e51c}' } else { '\u{e518}' }, 20.),
                text(if d { "Tema Gelap" } else { "Tema Terang" })
                    .size(14)
                    .width(Fill),
                icon(if d == dark { '\u{e876}' } else { ' ' }, 16.)
            ]
            .spacing(8)
            .align_y(Center),
        )
        .on_press(Msg::Dark(d))
        .width(Fill)
        .padding(12)
        .style(move |_, _| button::Style {
            background: Some(rgb(if d { 0x1c211d } else { 0xf0f5ee }).into()),
            text_color: rgb(if d { 0xdfe4dd } else { 0x181d19 }),
            border: iced::border::rounded(8)
                .width(if d == dark { 2 } else { 1 })
                .color(if d == dark { green } else { line }),
            ..Default::default()
        })
    };
    let themes = card(
        column![
            text("Tampilan Aplikasi").font(bold()).size(16),
            row![theme(false), theme(true)].spacing(12)
        ]
        .spacing(12)
        .into(),
    );
    let mut keys = column![text("Pintasan Keyboard Windows 11").font(bold()).size(16)].spacing(10);
    for (name, key) in [
        ("Buka Chat", "Ctrl+1"),
        ("Cari Percakapan", "Ctrl+Shift+F"),
        ("Cari Pesan", "Ctrl+F"),
        ("Ubah Tema", "Ctrl+Shift+T"),
        ("Pengaturan", "Ctrl+,"),
    ] {
        keys = keys.push(
            container(
                row![
                    text(name).size(14).width(Fill),
                    container(text(key).size(12).font(mono()))
                        .padding([3, 7])
                        .style(surface(paper, line, 4.))
                ]
                .align_y(Center),
            )
            .width(Fill)
            .padding(8)
            .style(panel(side, 8.)),
        );
    }
    let shortcuts = card(keys.into());
    let details = |title: &'static str, body: &'static str| {
        card(
            column![
                text(title).font(bold()).size(16),
                text(body).size(14).color(muted)
            ]
            .spacing(12)
            .into(),
        )
    };
    let mut page = column![].spacing(24).max_width(672);
    if a.section == 0 {
        let names = a
            .chats
            .iter()
            .filter(|c| {
                a.label(c) != c.key && a.label(c) != c.key.split('@').next().unwrap_or_default()
            })
            .count();
        let photos = a
            .chats
            .iter()
            .filter(|c| a.photos.get(&c.key).is_some_and(Option::is_some))
            .count();
        page = page.push(text(format!("{names} nama · {photos} foto profil")).size(14));
    }
    match a.section{
0=>page=page.push(profile).push(details("Akun WhatsApp","Nama dan foto profil dapat diubah melalui WhatsApp di ponsel.")),
1=>page=page.push(profile).push(themes).push(shortcuts),
2=>page=page.push(card(column![text("Notifikasi").font(bold()).size(16),checkbox("Notifikasi Windows",a.cfg.notify).on_toggle(Msg::Notify),text("Banner menampilkan Pesan baru tanpa isi percakapan.").size(14).color(muted),action('\u{e7f5}',"Uji notifikasi",Msg::TestToast)].spacing(16).into())),
3=>page=page.push(details("Privasi","Riwayat teks lokal dilindungi Windows DPAPI. Basis data sesi SQLite mengikuti izin akun Windows dan belum dienkripsi oleh aplikasi.")),
4=>page=page.push(profile).push(card(column![text("Perangkat Tertaut").font(bold()).size(16),text("Keluar akan mencabut perangkat ini dan menghapus sesi serta riwayat lokal. Periksa perangkat tertaut di ponsel setelah keluar.").color(muted).size(14),button(if a.confirm{"Konfirmasi hapus sesi lokal"}else{"Keluar dari akun"}).style(button::danger).on_press_maybe((!a.logout).then_some(Msg::Logout))].spacing(16).into())),
5=>page=page.push(card(column![text("Penyimpanan").size(16).font(bold()),text(format!("{} chat   ·   {} pesan dalam aplikasi",a.chats.len(),a.chats.iter().map(|c|c.lines.len()).sum::<usize>())),text("Cache lokal menyimpan hingga 200 pesan per chat untuk 300 chat terakhir.").color(muted).size(14)].spacing(12).into())),
6=>page=page.push(shortcuts),
_=>page=page.push(details(concat!("Tentang Whazzap ",env!("WHAZZAP_DISPLAY_VERSION")),"Klien pihak ketiga yang tidak berafiliasi dengan WhatsApp atau Meta. Penggunaan dapat menyebabkan pembatasan akun.")).push(details("Bantuan","Gunakan Perangkat tertaut pada ponsel untuk memindai QR. Arahkan kursor ke titik di atas untuk memeriksa koneksi.")),
}
    row![
        container(menu)
            .width(288)
            .height(Fill)
            .style(panel(side, 0.)),
        vertical_rule(1),
        scrollable(container(page).padding(32).width(Fill))
            .width(Fill)
            .height(Fill)
    ]
    .into()
}

impl App {
    pub(super) fn label<'a>(&'a self, c: &'a Chat) -> &'a str {
        self.names
            .get(&c.key)
            .or_else(|| self.aliases.get(&c.key).and_then(|key| self.names.get(key)))
            .map(String::as_str)
            .unwrap_or_else(|| contact_label(c))
    }
}
fn contact_label(c: &Chat) -> &str {
    if c.name == c.key {
        c.key.split('@').next().unwrap_or(&c.name)
    } else {
        &c.name
    }
}
fn line_preview(l: &Line) -> String {
    if l.body.is_empty() && l.image.is_some() {
        "Gambar".into()
    } else {
        short(&l.body, 25)
    }
}
fn fit_media(w: u32, h: u32, max_w: f32, max_h: f32) -> (f32, f32) {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let scale = (max_w / w).min(max_h / h).min(1.0);
    ((w * scale).max(1.0), (h * scale).max(1.0))
}
fn list_time(l: &Line) -> String {
    let Some(t) = chrono::DateTime::from_timestamp_millis(l.ms) else {
        return String::new();
    };
    let t = t.with_timezone(&chrono::Local);
    match (chrono::Local::now().date_naive() - t.date_naive()).num_days() {
        0 => t.format("%H:%M").to_string(),
        1 => "Kemarin".into(),
        _ => t.format("%d/%m/%y").to_string(),
    }
}
