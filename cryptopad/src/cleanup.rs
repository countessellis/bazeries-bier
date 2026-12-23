use std::{
  fs::{self,OpenOptions},
  io::{Seek,SeekFrom,Write},
  path::{Path,PathBuf},
  sync::{Mutex,OnceLock},
};

///////////// Cleanup

static ACTIVE_TEMP_PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn active_temp_slot() -> &'static Mutex<Option<PathBuf>> {
  ACTIVE_TEMP_PATH.get_or_init(|| Mutex::new(None))
}

fn wipe_and_remove(path: &Path) {
  if let Ok(mut file) = OpenOptions::new().write(true).open(path) {
    if let Ok(meta) = file.metadata() {
      let zeros = vec![0u8; meta.len() as usize];
      let _ = file.seek(SeekFrom::Start(0));
      let _ = file.write_all(&zeros);
      let _ = file.sync_all();
    }
  }
  let _ = fs::remove_file(path);
}

pub fn install_signal_handler() -> Result<(), String> {
  match ctrlc::set_handler(|| {
    if let Ok(mut guard) = active_temp_slot().lock() {
      if let Some(path) = guard.take() {
        wipe_and_remove(&path);
      }
    }
    std::process::exit(130);
  }) {
    Ok(_) => Ok(()),
    Err(err) => Err(format!("Failed to set signal handler: {}", err)),
  }
}

pub(crate) struct SecureTempGuard<T: AsRef<Path>> {
  temp: Option<T>,
}

impl<T: AsRef<Path>> SecureTempGuard<T> {
  pub(crate) fn new(temp: T) -> Self {
    if let Ok(mut guard) = active_temp_slot().lock() {
      *guard = Some(temp.as_ref().to_path_buf());
    }
    Self { temp: Some(temp) }
  }

  pub(crate) fn path(&self) -> &Path {
    self.temp.as_ref().unwrap().as_ref()
  }
}

impl<T: AsRef<Path>> Drop for SecureTempGuard<T> {
  fn drop(&mut self) {
    if let Ok(mut guard) = active_temp_slot().lock() {
      *guard = None;
    }
    if let Some(temp) = self.temp.take() {
      wipe_and_remove(temp.as_ref());
    }
  }
}
