use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn import(&mut self, filename: &String) {
    if filename.is_empty() {
      eprintln!("Error: Filename required!");
      return;
    }
    let artifact: Artifact = match Artifact::from_file(&filename,&ArtifactFormat::Text) {
      Ok(artifact) => artifact,
      Err(err) => {
        eprintln!("ERROR: Failed to store new note in the bier: {}",err);
        return;
      },
    };
    match SecretsDBClient::insert_artifact(&self.subsystems.channel("secrets"),filename,&artifact) {
      Ok(()) => println!("SUCCESS: Successfully saved new note {} in the bier.",filename),
      Err(err) => eprintln!("ERROR: Failed to store new note in the bier: {}",err),
    }
  }
}
