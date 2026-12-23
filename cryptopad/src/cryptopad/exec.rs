use ::edit::{edit_file,Builder};
use std::{
  env,
  fs::{self,File,OpenOptions},
  io::{Read,Seek,SeekFrom,Write},
  path::PathBuf,
};
use ellis_std::databases::secretsdb::*;

use crate::SecureTempGuard;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  fn get_temp_dir(&self) -> Result<PathBuf,String> {
    match env::var("XDG_RUNTIME_DIR") {
      Ok(runtime_dir) if !runtime_dir.is_empty() => {
        return Ok(PathBuf::from(runtime_dir).join("bier"));
      },
      _ => {},
    }
    let cache: String = self.config.get("cache_dir");
    if cache.is_empty() {
      return Err(format!("Neither XDG_RUNTIME_DIR nor cache_dir is defined!"));
    }
    Ok(PathBuf::from(cache))
  }

  pub(crate) fn exec(&self, note: &SecretString) -> Result<SecretString,String> {
    let cache_dir = match self.get_temp_dir() {
      Ok(dir) => dir,
      Err(err) => return Err(err),
    };
    match fs::create_dir_all(&cache_dir) {
      Ok(_) => {},
      Err(err) => return Err(format!("Failed to create cache directory: {}", err)),
    }
    #[cfg(unix)]
    {
      use std::os::unix::fs::PermissionsExt;
      match fs::set_permissions(&cache_dir, fs::Permissions::from_mode(0o700)) {
        Ok(_) => {},
        Err(err) => return Err(format!("Failed to set cache directory permissions: {}", err)),
      }
    }
    let mut temp = match Builder::new().prefix(".tmp-bier-").suffix(".md").tempfile_in(cache_dir) {
      Ok(temp) => temp,
      Err(err) => return Err(format!("Failed to create temporary file: {}", err)),
    };
    match temp.write_all(note.expose_secret().as_bytes()) {
      Ok(_) => { let _ = temp.flush(); },
      Err(err) => return Err(format!("Failed to write temporary file: {}", err)),
    }
    let temp = SecureTempGuard::new(temp);
    let edit_result = edit_file(temp.path());
    let mut buffer = Zeroizing::new(String::new());
    let read_result = match File::open(temp.path()) {
      Ok(mut file) => file.read_to_string(&mut buffer),
      Err(err) => Err(err),
    };
    if let Ok(mut file) = OpenOptions::new().write(true).open(temp.path()) {
      if let Ok(meta) = file.metadata() {
        let zeros = vec![0u8;meta.len() as usize];
        let _ = file.seek(SeekFrom::Start(0));
        let _ = file.write_all(&zeros);
        let _ = file.sync_all();
      }
    }
    match edit_result {
      Ok(_) => {},
      Err(err) => return Err(format!("Failed to edit note: {}", err)),
    }
    match read_result {
      Ok(_) => {
        let owned = std::mem::take(&mut *buffer);
        Ok(SecretString::from(owned))
      },
      Err(err) => return Err(format!("Failed to read note from temporary file: {}", err)),
    }
  }
}
