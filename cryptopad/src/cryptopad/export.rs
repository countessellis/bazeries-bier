use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn export(&mut self, filename: &String) {
    if filename.is_empty() {
      eprintln!("ERROR: Filename required!");
      return;
    }
    let cache: String = self.config.get("cache_dir");
    if cache.is_empty() {
      eprintln!("ERROR: Cache directory not set!");
      return;
    }
    let artifact: Artifact = match SecretsDBClient::get_artifact(&self.subsystems.channel("secrets"),&filename) {
      Ok(artifact) => artifact,
      Err(err) => {
        eprintln!("ERROR: Failed to load note {}: {}",filename,err);
        return;
      },
    };
    let path: String = format!("{}/{}",cache,filename);
    match artifact.to_file(&path) {
      Ok(()) => println!("SUCCESS: Successfully exported {} to {}. NOTE: Exported note is not encrypted!",filename,path),
      Err(err) => eprintln!("ERROR: Failed to store edited note in the bier: {}",err),
    }
  }
}
