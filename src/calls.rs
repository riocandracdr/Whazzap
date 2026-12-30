use crate::domain::Update;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    io::{Read, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::mpsc::Sender,
};
use whatsapp_rust::{
    async_channel as channel,
    voip::{AudioSink, AudioSource, VideoFrame, VideoSink, VideoSource},
};

#[derive(Clone)]
struct Audio {
    input: channel::Receiver<Vec<i16>>,
    output: channel::Sender<Vec<i16>>,
}
impl AudioSource for Audio {
    fn frames(&self) -> channel::Receiver<Vec<i16>> {
        self.input.clone()
    }
}
impl AudioSink for Audio {
    fn playout(&self) -> channel::Sender<Vec<i16>> {
        self.output.clone()
    }
}
fn audio() -> Option<(Audio, cpal::Stream, cpal::Stream)> {
    let host = cpal::default_host();
    let mic = host.default_input_device().or_else(|| {
        host.input_devices()
            .ok()?
            .find(|d| d.default_input_config().is_ok())
    })?;
    let speaker = host.default_output_device()?;
    let input = mic.default_input_config().ok()?;
    let output = speaker.default_output_config().ok()?;
    if input.sample_format() != cpal::SampleFormat::F32
        || output.sample_format() != cpal::SampleFormat::F32
    {
        return None;
    }
    let (tx, rx) = channel::bounded(8);
    let (play, queue) = channel::bounded::<Vec<i16>>(8);
    let channels = input.channels() as usize;
    let rate = input.sample_rate().0;
    let mut phase = 0;
    let mut frame = Vec::with_capacity(320);
    let capture = mic
        .build_input_stream(
            &input.config(),
            move |data: &[f32], _| {
                for samples in data.chunks_exact(channels) {
                    phase += 16000;
                    while phase >= rate {
                        phase -= rate;
                        frame.push((samples[0].clamp(-1., 1.) * 32767.) as i16);
                        if frame.len() == 320 {
                            let _ =
                                tx.try_send(std::mem::replace(&mut frame, Vec::with_capacity(320)));
                        }
                    }
                }
            },
            |_| {},
            None,
        )
        .ok()?;
    let channels = output.channels() as usize;
    let rate = output.sample_rate().0;
    let mut phase = rate;
    let mut samples = Vec::new().into_iter();
    let mut value = 0.;
    let playback = speaker
        .build_output_stream(
            &output.config(),
            move |data: &mut [f32], _| {
                for group in data.chunks_exact_mut(channels) {
                    while phase >= rate {
                        phase -= rate;
                        value = samples
                            .next()
                            .or_else(|| {
                                samples = queue.try_recv().ok()?.into_iter();
                                samples.next()
                            })
                            .unwrap_or(0) as f32
                            / 32768.;
                    }
                    group.fill(value);
                    phase += 16000;
                }
            },
            |_| {},
            None,
        )
        .ok()?;
    capture.play().ok()?;
    playback.play().ok()?;
    Some((
        Audio {
            input: rx,
            output: play,
        },
        capture,
        playback,
    ))
}
#[derive(Clone)]
struct Video {
    input: channel::Receiver<Vec<u8>>,
    output: channel::Sender<VideoFrame>,
}
impl VideoSource for Video {
    fn frames(&self) -> channel::Receiver<Vec<u8>> {
        self.input.clone()
    }
}
impl VideoSink for Video {
    fn playout(&self) -> channel::Sender<VideoFrame> {
        self.output.clone()
    }
}
struct Processes(Vec<Child>);
impl Drop for Processes {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
fn ffmpeg() -> Command {
    let mut cmd = Command::new("ffmpeg.exe");
    cmd.creation_flags(0x08000000)
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    cmd
}
fn video(events: Sender<Update>) -> Option<(Video, Processes)> {
    let devices = ffmpeg()
        .stderr(Stdio::piped())
        .args(["-list_devices", "true", "-f", "dshow", "-i", "dummy"])
        .output()
        .ok()?;
    let names = String::from_utf8_lossy(&devices.stderr);
    let camera = names
        .lines()
        .find(|l| l.contains("(video)"))?
        .split('"')
        .nth(1)?;
    let mut jobs = Processes(Vec::new());
    let mut encoder = ffmpeg()
        .args([
            "-f",
            "dshow",
            "-i",
            &format!("video={camera}"),
            "-vf",
            "scale=640:360,fps=15",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-tune",
            "zerolatency",
            "-profile:v",
            "baseline",
            "-pix_fmt",
            "yuv420p",
            "-x264-params",
            "aud=1:repeat-headers=1:keyint=30",
            "-f",
            "h264",
            "pipe:1",
        ])
        .spawn()
        .ok()?;
    let mut encoded = encoder.stdout.take()?;
    jobs.0.push(encoder);
    let (tx, rx) = channel::bounded(8);
    std::thread::spawn(move || {
        let mut data = Vec::new();
        let mut buf = [0; 8192];
        while let Ok(n) = encoded.read(&mut buf) {
            if n == 0 {
                break;
            }
            data.extend_from_slice(&buf[..n]);
            while let Some(index) = data
                .windows(5)
                .enumerate()
                .skip(1)
                .find_map(|(i, w)| (w == [0, 0, 0, 1, 9]).then_some(i))
            {
                let frame = data.drain(..index).collect();
                if tx.send_blocking(frame).is_err() {
                    return;
                }
            }
            if data.len() > 2_000_000 {
                break;
            }
        }
    });
    let mut decoder = ffmpeg()
        .stdin(Stdio::piped())
        .args([
            "-flags",
            "low_delay",
            "-probesize",
            "32768",
            "-analyzeduration",
            "1",
            "-f",
            "h264",
            "-i",
            "pipe:0",
            "-vf",
            "scale=640:360",
            "-pix_fmt",
            "rgba",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .spawn()
        .ok()?;
    let mut input = decoder.stdin.take()?;
    let mut pixels = decoder.stdout.take()?;
    jobs.0.push(decoder);
    let (send, receive) = channel::bounded::<VideoFrame>(8);
    std::thread::spawn(move || {
        while let Ok(frame) = receive.recv_blocking() {
            if input.write_all(&frame.data).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        loop {
            let mut bytes = vec![0; 640 * 360 * 4];
            if pixels.read_exact(&mut bytes).is_err() {
                break;
            }
            if events
                .send(Update::Frame(iced::widget::image::Handle::from_rgba(
                    640, 360, bytes,
                )))
                .is_err()
            {
                break;
            }
        }
    });
    Some((
        Video {
            input: rx,
            output: send,
        },
        jobs,
    ))
}
pub async fn run(
    client: std::sync::Arc<whatsapp_rust::Client>,
    key: String,
    video_enabled: bool,
    incoming: Option<Box<whatsapp_rust::wacore::types::call::IncomingCall>>,
    events: Sender<Update>,
    mut stop: tokio::sync::oneshot::Receiver<()>,
) {
    let result=async{
        let jid=key.parse::<whatsapp_rust::Jid>().ok()?;
        let (audio,_mic,_speaker)=audio()?;
        let camera=if video_enabled{Some(video(events.clone())?)}else{None};
        let voip=client.voip();
        let handle=if let Some(offer)=incoming{
            let mut call=voip.accept(&offer).audio(audio.clone(),audio);
            if let Some((v,_))=&camera{call=call.video(v.clone(),v.clone());}
            tokio::select!{_=&mut stop=>return Some(()),result=call.start()=>result.ok()?}
        }else{
            let mut call=voip.call(&jid).audio(audio.clone(),audio);
            if let Some((v,_))=&camera{call=call.video(v.clone(),v.clone());}
            tokio::select!{_=&mut stop=>return Some(()),result=call.start()=>result.ok()?}
        };
        loop{
            if matches!(handle.phase(),None|Some(whatsapp_rust::wacore::voip_control::CallPhase::Ended)){break}
            let _=events.send(Update::CallState(if handle.media_connected(){"Panggilan aktif"}else{"Menghubungkan panggilan…"}));
            tokio::select!{_=&mut stop=>{let _=handle.terminate().await;break},_=tokio::time::sleep(std::time::Duration::from_millis(500))=>{}}
        }
        Some(())
    }.await;
    let _ = events.send(Update::CallEnd(if result.is_some() {
        "Panggilan berakhir"
    } else {
        "Panggilan gagal. Periksa mikrofon, speaker, kamera, dan koneksi."
    }));
}

pub fn microphone_available() -> bool {
    let host = cpal::default_host();
    host.input_devices()
        .is_ok_and(|mut devices| devices.any(|device| device.default_input_config().is_ok()))
}

#[test]
#[ignore = "Windows audio and camera check"]
fn local_devices() {
    let host = cpal::default_host();
    println!(
        "Input {:?} output {:?}",
        host.default_input_device()
            .and_then(|d| d.default_input_config().ok()),
        host.default_output_device()
            .and_then(|d| d.default_output_config().ok())
    );
    let (events, display) = std::sync::mpsc::channel();
    let (camera, _jobs) = video(events).expect("camera unavailable");
    for _ in 0..40 {
        let frame = camera.input.recv_blocking().unwrap();
        assert!(frame.starts_with(&[0, 0, 0, 1, 9]));
    }
    drop(display);
    println!("H264 camera ready");
    let (audio, _capture, _playback) = audio().expect("audio unavailable");
    let frame = audio.input.recv_blocking().unwrap();
    assert_eq!(frame.len(), 320);
    println!("PCM input ready");
}
