use freefall_client_core::{
    audio::{CHUNK_MS, CHUNK_SAMPLES, Mic, MicFormat, Pcm, RATE},
    live::Live,
    protocol::Mode,
    runner::Args,
};
use std::time::{Duration, Instant};

/// Two bursts separated by silence, paced like a real capture device.
struct DemoMic {
    next: Instant,
    chunk: usize,
}
impl Mic for DemoMic {
    fn start(&mut self) -> Result<MicFormat, String> {
        self.next = Instant::now();
        self.chunk = 0;
        Ok(MicFormat {
            rate: RATE,
            channels: 1,
        })
    }
    fn read(&mut self, _: Duration) -> Result<Option<Pcm>, String> {
        if Instant::now() < self.next {
            return Ok(Some(Pcm::I16(Vec::new())));
        }
        let tone = matches!(self.chunk, 5..=14 | 45..=54);
        self.chunk += 1;
        self.next += Duration::from_millis(CHUNK_MS.into());
        let samples = (0..CHUNK_SAMPLES)
            .map(|i| {
                if !tone {
                    0
                } else if i % 48 < 24 {
                    4000
                } else {
                    -4000
                }
            })
            .collect();
        Ok(Some(Pcm::I16(samples)))
    }
    fn stop(&mut self) {}
}

pub fn devices(a: &Args, live: bool, speak: bool) -> Result<Option<Live>, String> {
    if !live {
        if speak {
            return Err("--speak requires --live".into());
        }
        return Ok(None);
    }
    if a.text.is_some() || a.voice || a.seconds == 0 {
        return Err("--live requires positive --seconds and cannot be combined with --text or --voice".into());
    }
    if a.fake {
        if speak || a.mode != Mode::DryRun {
            return Err("Live demo uses dry-run without speakers".into());
        }
        return Ok(Some(Live {
            mic: Box::new(DemoMic {
                next: Instant::now(),
                chunk: 0,
            }),
            speaker: None,
        }));
    }
    #[cfg(unix)]
    {
        let mut live = Live {
            mic: Box::new(crate::mic::CommandMic::detect()?),
            speaker: None,
        };
        if speak {
            live.speaker = Some(Box::new(crate::speaker::Player::detect()?));
        }
        Ok(Some(live))
    }
    #[cfg(not(unix))]
    Err("Live devices require Linux".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use freefall_client_core::runner::parse_args;
    #[test]
    fn live_flags_are_opt_in_and_exclusive() {
        let args = parse_args(&["--fake".to_owned()]).unwrap();
        assert!(devices(&args, false, true).is_err());
        assert!(devices(&args, true, true).is_err());
        assert!(devices(&args, true, false).unwrap().unwrap().speaker.is_none());
        assert!(devices(&args, false, false).unwrap().is_none());
        for flags in [vec!["--voice"], vec!["--text", "one"], vec!["--seconds", "0"]] {
            let a = parse_args(&flags.into_iter().map(str::to_owned).collect::<Vec<_>>()).unwrap();
            assert!(devices(&a, true, false).is_err());
        }
    }
}
