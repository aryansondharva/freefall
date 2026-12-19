//! Continuous audio is opt-in. A one-shot recording never starts a Live turn.
use crate::{
    Client,
    audio::{Mic, PcmChunker, PcmConverter, RATE},
    protocol::{BrainEvent, ev},
    transport::Transport,
};
use serde_json::json;
use std::time::{Duration, Instant};

/// Queue PCM16 without blocking the emergency stop or microphone.
pub trait Speaker {
    fn play(&mut self, pcm: Vec<u8>) -> Result<(), String>;
    fn interrupt(&mut self);
}

pub struct Live {
    pub mic: Box<dyn Mic>,
    pub speaker: Option<Box<dyn Speaker>>,
}

fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(600).collect()
}

impl Live {
    pub fn run<T: Transport>(
        &mut self,
        c: &mut Client<T>,
        seconds: u64,
        output: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        c.send(ev::LIVE_START, &json!({"speak":self.speaker.is_some()}))?;
        let result = self.stream(c, Duration::from_secs(seconds), output);
        c.listening = false;
        self.mic.stop();
        if let Some(s) = &mut self.speaker {
            s.interrupt();
        }
        c.cancel_live();
        let stop = c.send(ev::LIVE_STOP, &json!({}));
        result.and(stop)
    }

    fn stream<T: Transport>(
        &mut self,
        c: &mut Client<T>,
        duration: Duration,
        output: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        let start = Instant::now();
        loop {
            c.poll_user()?;
            if c.stopped() {
                return Ok(());
            }
            if start.elapsed() >= Duration::from_secs(20) {
                return Err("Live startup timed out".into());
            }
            match c.pump(Duration::from_millis(15))? {
                Some(BrainEvent::LiveState(s)) if s.on && s.audio_rate == Some(RATE) => {
                    output(format!(
                        "Live ready ({})",
                        printable(s.provider.as_deref().unwrap_or("configured model"))
                    ));
                    break;
                }
                Some(BrainEvent::LiveState(s)) => {
                    return Err(printable(
                        s.error
                            .as_deref()
                            .unwrap_or("Live unavailable or incompatible audio rate"),
                    ));
                }
                Some(BrainEvent::Error(e)) => return Err(printable(&e.message)),
                _ => {}
            }
        }
        c.poll_user()?;
        if c.stopped() {
            return Ok(());
        }
        let mut converter = PcmConverter::new(self.mic.start()?)?;
        let mut chunker = PcmChunker::default();
        c.listening = true;
        output("Listening for continuous requests".into());
        let started = Instant::now();
        let mut frame = started;
        while started.elapsed() < duration {
            c.poll_user()?;
            if c.stopped() {
                break;
            }
            match c.pump(Duration::from_millis(5))? {
                Some(BrainEvent::LiveState(s)) if !s.on => return s.error.map_or(Ok(()), |e| Err(printable(&e))),
                Some(BrainEvent::Error(e)) => return Err(printable(&e.message)),
                Some(BrainEvent::Say(s)) => output(format!("Freefall: {}", printable(&s.text))),
                Some(BrainEvent::LiveTranscript(t)) if t.complete => {
                    output(format!("{}: {}", printable(&t.role), printable(&t.text)))
                }
                Some(BrainEvent::LiveActivity(a)) if a.interrupted => {
                    if let Some(s) = &mut self.speaker {
                        s.interrupt();
                    }
                    output("Interrupted".into());
                }
                _ => {}
            }
            c.poll_user()?;
            if c.stopped() || started.elapsed() >= duration {
                break;
            }
            if let (Some(s), Some(pcm)) = (&mut self.speaker, c.voice_packet.take()) {
                s.play(pcm)?;
            }
            if frame.elapsed() >= Duration::from_millis(400) {
                if !c.capture_once()? {
                    return Err("Live stopped because capture is unavailable".into());
                }
                frame = Instant::now();
            }
            let pcm = self.mic.read(Duration::ZERO)?.ok_or("Live microphone disconnected")?;
            for chunk in chunker.push(&converter.convert(&pcm)) {
                c.poll_user()?;
                if c.stopped() || started.elapsed() >= duration {
                    return Ok(());
                }
                c.send_audio(&chunk)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ClientConfig,
        audio::{MicFormat, Pcm},
        fakes, media,
        protocol::{self, encode},
        safety::{UserEvent, UserEventKind},
        transport::{Incoming, MemTransport, mem_pair},
    };
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default)]
    struct Trace(Rc<RefCell<Vec<&'static str>>>);
    impl Mic for Trace {
        fn start(&mut self) -> Result<MicFormat, String> {
            self.0.borrow_mut().push("start");
            Ok(MicFormat {
                rate: RATE,
                channels: 1,
            })
        }
        fn read(&mut self, _: Duration) -> Result<Option<Pcm>, String> {
            Ok(Some(Pcm::I16(vec![])))
        }
        fn stop(&mut self) {
            self.0.borrow_mut().push("stop");
        }
    }
    impl Speaker for Trace {
        fn play(&mut self, pcm: Vec<u8>) -> Result<(), String> {
            assert_eq!(pcm, [1, 0]);
            self.0.borrow_mut().push("play");
            Ok(())
        }
        fn interrupt(&mut self) {
            self.0.borrow_mut().push("flush");
        }
    }
    fn fixture() -> (Client<MemTransport>, MemTransport, Live, Trace) {
        let (t, brain) = mem_pair();
        let mut c = Client::new(ClientConfig::new("freefall-linux/0.3"), t, fakes::backends(None).0);
        c.live = Some(true);
        let trace = Trace::default();
        let live = Live {
            mic: Box::new(trace.clone()),
            speaker: Some(Box::new(trace.clone())),
        };
        (c, brain, live, trace)
    }
    fn event(brain: &mut MemTransport, kind: &str, data: serde_json::Value) {
        brain.send_text(encode(kind, Some("s1"), 0., 1, &data)).unwrap();
    }
    fn ready(brain: &mut MemTransport) {
        event(
            brain,
            ev::LIVE_STATE,
            json!({"on":true,"provider":"fake:fixture","audio_rate":24000}),
        );
    }
    #[test]
    fn denied_start_never_opens_the_mic() {
        let (mut c, mut brain, mut live, trace) = fixture();
        event(
            &mut brain,
            ev::LIVE_STATE,
            json!({"on":false,"provider":"fake:fixture","error":"denied"}),
        );
        assert_eq!(live.run(&mut c, 1, &mut |_| {}).unwrap_err(), "denied");
        assert_eq!(*trace.0.borrow(), ["stop", "flush"]);
        for kind in [ev::LIVE_START, ev::LIVE_STOP] {
            let Some(Incoming::Text(text)) = brain.recv(Duration::ZERO).unwrap() else {
                panic!()
            };
            assert!(text.contains(kind));
        }
    }
    #[test]
    fn interruption_flushes_speech_then_new_audio_can_play() {
        let (mut c, mut brain, mut live, trace) = fixture();
        ready(&mut brain);
        let audio = media::encode(media::MediaKind::VoiceOut, 0., 1, &[1, 0]);
        brain.send_binary(audio.clone()).unwrap();
        event(
            &mut brain,
            ev::LIVE_ACTIVITY,
            json!({"interrupted":true,"active":false,"who":"agent"}),
        );
        brain.send_binary(audio).unwrap();
        event(
            &mut brain,
            ev::LIVE_STATE,
            json!({"provider":"fake:fixture","on":false}),
        );
        live.run(&mut c, 1, &mut |_| {}).unwrap();
        assert_eq!(*trace.0.borrow(), ["start", "play", "flush", "play", "stop", "flush"]);
    }
    #[test]
    fn double_escape_stops_live_before_another_audio_frame() {
        let (mut c, mut brain, mut live, trace) = fixture();
        ready(&mut brain);
        let started = trace.clone();
        c.set_user_monitor(Box::new(move || {
            if started.0.borrow().contains(&"start") {
                [1., 1.2]
                    .map(|t| UserEvent {
                        t,
                        tag: 0,
                        kind: UserEventKind::KeyDown { escape: true },
                    })
                    .to_vec()
            } else {
                vec![]
            }
        }));
        brain
            .send_binary(media::encode(media::MediaKind::VoiceOut, 0., 1, &[1, 0]))
            .unwrap();
        live.run(&mut c, 1, &mut |_| {}).unwrap();
        assert!(c.stopped());
        assert_eq!(*trace.0.borrow(), ["start", "stop", "flush"]);
    }
    #[test]
    fn interruption_discards_a_waiting_batch() {
        let (mut c, mut brain, _, _) = fixture();
        c.listening = true;
        event(
            &mut brain,
            protocol::ev::COMMANDS,
            json!({"cmds":[{"cmd_id":"c1","line":"wait 10"},{"cmd_id":"c2","line":"press enter"}]}),
        );
        c.pump(Duration::ZERO).unwrap();
        event(
            &mut brain,
            ev::LIVE_ACTIVITY,
            json!({"interrupted":true,"active":false,"who":"agent"}),
        );
        c.pump(Duration::ZERO).unwrap();
        std::thread::sleep(Duration::from_millis(15));
        c.pump(Duration::ZERO).unwrap();
        assert_eq!(c.results.len(), 2);
        assert!(
            c.results
                .iter()
                .all(|r| !r.ok && r.error.as_deref() == Some("bad_command: Live interrupted"))
        );
    }
}
