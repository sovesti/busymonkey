use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use dioxus::logger::tracing;

use crate::monkey::model::{Coordinate, Direction, TimedToken, Token};
use crate::monkey::record::storage::RecordingStorage;

/// Path of the CSV to dump raw mouse movement into. Dumping is off when unset.
pub const PATH_DUMP_ENV: &str = "BUSYMONKEY_PATH_DUMP";

/// Writes every mouse move and button event as a CSV row `t,x,y,event`,
/// so real movement can be plotted next to generated paths
/// (see `tools/movement_plots`). Moves are not truncated.
#[derive(Clone)]
pub struct PathDump {
    out: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl PathDump {
    pub fn from_env() -> Option<Self> {
        let path = PathBuf::from(std::env::var_os(PATH_DUMP_ENV)?);
        match Self::create(&path) {
            Ok(dump) => {
                tracing::info!("dumping mouse paths to {}", path.display());
                Some(dump)
            }
            Err(err) => {
                tracing::error!("failed to create {}: {err:?}", path.display());
                None
            }
        }
    }

    pub fn create(path: &PathBuf) -> io::Result<Self> {
        Self::new(BufWriter::new(File::create(path)?))
    }

    pub fn new(out: impl Write + Send + 'static) -> io::Result<Self> {
        let mut out: Box<dyn Write + Send> = Box::new(out);
        writeln!(out, "t,x,y,event")?;
        Ok(Self {
            out: Arc::new(Mutex::new(out)),
        })
    }

    fn write(&self, token: &TimedToken) -> io::Result<()> {
        let t = token.timestamp().as_secs_f64();
        let mut out = self.out.lock().unwrap_or_else(|err| err.into_inner());
        match token.token() {
            Token::MoveMouse(x, y, Coordinate::Abs) => writeln!(out, "{t:.6},{x},{y},move"),
            Token::Button(button, direction) => {
                let direction = match direction {
                    Direction::Press => "press",
                    Direction::Release => "release",
                    Direction::Click => "click",
                };
                writeln!(out, "{t:.6},,,{direction}_{button:?}")?;
                out.flush()
            }
            _ => Ok(()),
        }
    }
}

impl RecordingStorage for PathDump {
    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        if let Ok(token) = token
            && let Err(err) = self.write(&token)
        {
            tracing::error!("failed to dump mouse path: {err:?}");
        }
    }

    fn active(&self) -> bool {
        true
    }

    fn finish(&mut self) {
        let _ = self
            .out
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .flush();
    }
}

#[cfg(test)]
mod test {
    use std::time::Duration;

    use super::*;
    use crate::monkey::model::{Button, Key};

    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn dumps_moves_and_buttons() {
        let buf = Shared::default();
        let mut dump = PathDump::new(buf.clone()).unwrap();
        let at = |ms, token| Ok(TimedToken::new(Duration::from_millis(ms), token));
        dump.add(at(1000, Token::MoveMouse(10, 20, Coordinate::Abs)));
        dump.add(at(1010, Token::Key(Key::Shift, Direction::Press)));
        dump.add(at(1020, Token::Button(Button::Left, Direction::Press)));
        dump.add(Err(anyhow::anyhow!("lagged")));
        dump.finish();
        let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        assert_eq!(
            text,
            "t,x,y,event\n1.000000,10,20,move\n1.020000,,,press_Left\n"
        );
    }
}
