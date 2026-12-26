//! Persistent PTY-backed interactive shell for AuriTerm.
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize, PtySystem};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use vt100::Parser;

pub struct PtySession {
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send>,
    writer: Box<dyn Write + Send>,
    output: Receiver<String>,
    parser: Parser,
}

impl PtySession {
    pub fn spawn(shell: &str, cwd: &Path, rows: u16, cols: u16) -> Result<Self, String> {
        let system = native_pty_system();
        let pair = system.openpty(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| format!("cannot create terminal PTY: {e}"))?;
        let mut command = CommandBuilder::new(shell);
        command.arg("-i");
        command.cwd(cwd);
        command.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(command)
            .map_err(|e| format!("cannot start shell {shell}: {e}"))?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader()
            .map_err(|e| format!("cannot open terminal output: {e}"))?;
        let writer = pair.master.take_writer()
            .map_err(|e| format!("cannot open terminal input: {e}"))?;
        let (sender, output) = mpsc::channel();
        thread::Builder::new().name("auriterm-pty-reader".into()).spawn(move || {
            let mut buffer = [0_u8; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        if sender.send(String::from_utf8_lossy(&buffer[..count]).into_owned()).is_err() { break; }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        }).map_err(|e| format!("cannot start terminal reader: {e}"))?;
        Ok(Self { master: pair.master, child, writer, output, parser: Parser::new(rows, cols, 1000) })
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.writer.write_all(bytes).map_err(|e| format!("terminal input failed: {e}"))
    }

    pub fn resize(&self, rows: u16, cols: u16) -> Result<(), String> {
        self.master.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| format!("terminal resize failed: {e}"))
    }

    pub fn update_screen(&mut self) -> bool {
        let mut changed = false;
        while let Ok(chunk) = self.output.try_recv() {
            self.parser.process(chunk.as_bytes());
            changed = true;
        }
        changed
    }

    pub fn screen_contents(&self) -> String {
        self.parser.screen().contents()
    }

    pub fn try_wait(&mut self) -> Result<Option<String>, String> {
        self.child.try_wait().map(|status| status.map(|value| format!("exit code {}", value.exit_code())))
            .map_err(|e| format!("cannot poll shell process: {e}"))
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}
