use std::io::{self, BufWriter, Write, stdout};
use std::thread;
use std::time::Duration;

use crossterm::{cursor, execute, queue, terminal};

pub struct Canvas {
    delay: Duration,
}

impl Canvas {
    pub fn new(delay: Duration) -> io::Result<Self> {
        execute!(stdout(), cursor::Hide)?;
        Ok(Self { delay })
    }

    pub fn draw(&self, text: &str) -> io::Result<()> {
        {
            let mut out = BufWriter::new(stdout().lock());
            queue!(
                out,
                cursor::MoveTo(0, 0),
                terminal::Clear(terminal::ClearType::FromCursorDown)
            )?;
            out.write_all(text.as_bytes())?;
            out.flush()?;
        }
        thread::sleep(self.delay);
        Ok(())
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        let _ = execute!(stdout(), cursor::Show);
    }
}
