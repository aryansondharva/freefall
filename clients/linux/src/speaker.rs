//! A new player per uninterrupted stream. Killing it also drops audio that
//! has already left our queue and is buffered by the player.
use freefall_client_core::live::Speaker;
use std::{
    io::Write,
    process::{Child, Command, Stdio},
    sync::mpsc::{SyncSender, sync_channel},
};

pub struct Player {
    program: &'static str,
    args: &'static [&'static str],
    active: Option<(Child, SyncSender<Vec<u8>>)>,
}

impl Player {
    pub fn detect() -> Result<Self, String> {
        let path = std::env::var("PATH").ok();
        let (program, args): (_, &[&str]) = if crate::mic::on_path("pw-play", path.as_deref()) {
            (
                "pw-play",
                &[
                    "--raw",
                    "--format=s16",
                    "--rate=24000",
                    "--channels=1",
                    "--latency=40ms",
                    "-",
                ],
            )
        } else if crate::mic::on_path("paplay", path.as_deref()) {
            (
                "paplay",
                &[
                    "--raw",
                    "--format=s16le",
                    "--rate=24000",
                    "--channels=1",
                    "--latency-msec=40",
                ],
            )
        } else {
            return Err("--speak needs pw-play or paplay".into());
        };
        Ok(Self {
            program,
            args,
            active: None,
        })
    }

    fn start(&mut self) -> Result<(), String> {
        let mut child = Command::new(self.program)
            .args(self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", self.program))?;
        let mut stdin = child.stdin.take().ok_or("missing speaker pipe")?;
        let (tx, rx) = sync_channel::<Vec<u8>>(64);
        std::thread::spawn(move || {
            for pcm in rx {
                if stdin.write_all(&pcm).is_err() {
                    break;
                }
            }
        });
        self.active = Some((child, tx));
        Ok(())
    }
}

impl Speaker for Player {
    fn play(&mut self, pcm: Vec<u8>) -> Result<(), String> {
        if self.active.is_none() {
            self.start()?;
        }
        let (child, tx) = self.active.as_mut().unwrap();
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Err(format!("speaker exited ({status})"));
        }
        tx.try_send(pcm).map_err(|e| format!("speaker unavailable: {e}"))
    }
    fn interrupt(&mut self) {
        if let Some((mut child, _)) = self.active.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.interrupt();
    }
}
