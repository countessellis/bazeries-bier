use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn delete(&mut self, filename: &String) {
    if filename.is_empty() {
      eprintln!("ERROR: Filename required!");
      return;
    }
    match SecretsDBClient::delete_artifact(&self.subsystems.channel("secrets"),&filename) {
      Ok(()) => println!("SUCCESS: Successfully deleted the note {}.",filename),
      Err(err) => {
        eprintln!("ERROR: Failed to delete note {}: {}",filename,err);
      },
    }
  }
}
