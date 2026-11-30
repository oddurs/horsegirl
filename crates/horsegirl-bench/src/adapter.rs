//! The adapter between the runner and a model.
//!
//! The runner knows a model only as [`Model`]: a prompt goes in, a reply comes
//! out. [`Recorded`] reads replies from files, so a scored run needs no
//! network. [`Command`] runs any program that reads a prompt on standard
//! input and writes a reply on standard output, so a model of any vendor
//! joins the benchmark with a short script and no change to this crate.
//! [`Recording`] keeps the scored part of each reply of another adapter as
//! a file that [`Recorded`] reads.
//!
//! Each reply has an id: the id of a task, such as `010`, or the id of a
//! read-back case, such as `010-seeded` or `010-control`.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::{extract, read_back};

/// The extension of a recorded reply.
pub const REPLY_EXTENSION: &str = "txt";

/// A model that writes a reply to a prompt.
pub trait Model {
    /// The reply to `prompt`, whose id is `id`, or `None` when the model has
    /// no reply for it.
    ///
    /// # Errors
    ///
    /// The model cannot be reached or fails.
    fn reply(&mut self, id: &str, prompt: &str) -> io::Result<Option<String>>;
}

/// The path of the recorded reply with the id `id` in `dir`.
#[must_use]
pub fn reply_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.{REPLY_EXTENSION}"))
}

/// The part of `reply` that the bench scores: the two answer lines of a
/// read-back case, and the extracted file of a task. A reply can name its
/// model in prose, so a recording keeps only this part. It scores as the
/// whole reply does.
#[must_use]
pub fn scored_part(id: &str, reply: &str) -> String {
    if read_back::is_case(id) {
        let lines: Vec<&str> = reply
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .take(2)
            .collect();
        lines
            .iter()
            .fold(String::new(), |out, line| out + line + "\n")
    } else {
        extract(reply)
    }
}

/// Replies read from a directory: `<id>.txt` for each id. An id with no file
/// has no reply.
pub struct Recorded {
    pub dir: PathBuf,
}

impl Model for Recorded {
    fn reply(&mut self, id: &str, _prompt: &str) -> io::Result<Option<String>> {
        match fs::read_to_string(reply_path(&self.dir, id)) {
            Ok(reply) => Ok(Some(reply)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// A program run once for each prompt through `sh -c`. It reads the prompt
/// on standard input and writes the reply on standard output. The variable
/// `HORSEGIRL_TASK` holds the id of the reply. No error message holds the
/// command, because a run names its model only by its label.
pub struct Command {
    pub command: String,
}

impl Model for Command {
    fn reply(&mut self, id: &str, prompt: &str) -> io::Result<Option<String>> {
        let mut child = std::process::Command::new("sh")
            .arg("-c")
            .arg(&self.command)
            .env("HORSEGIRL_TASK", id)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("the standard input of the model is not a pipe"))?;
        let written = stdin.write_all(prompt.as_bytes());
        // Closing the pipe tells the program that the prompt is complete.
        drop(stdin);
        // A program may answer without reading the prompt and close the pipe.
        match written {
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
            written => written?,
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "the model command failed for task {id} with {}",
                output.status
            )));
        }
        String::from_utf8(output.stdout)
            .map(Some)
            .map_err(|_| io::Error::other(format!("the reply to task {id} is not UTF-8")))
    }
}

/// Another adapter, with the [`scored_part`] of each reply it gives written
/// to `dir` as `<id>.txt`.
pub struct Recording<'m> {
    pub model: &'m mut dyn Model,
    pub dir: PathBuf,
}

impl Model for Recording<'_> {
    fn reply(&mut self, id: &str, prompt: &str) -> io::Result<Option<String>> {
        let reply = self.model.reply(id, prompt)?;
        if let Some(reply) = &reply {
            fs::create_dir_all(&self.dir)?;
            fs::write(reply_path(&self.dir, id), scored_part(id, reply))?;
        }
        Ok(reply)
    }
}
