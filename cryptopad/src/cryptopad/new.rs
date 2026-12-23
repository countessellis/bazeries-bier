use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn new(&mut self, filename: &String) {
    if filename.is_empty() {
      eprintln!("Error: Filename required!");
      return;
    }
    let text: SecretString = match self.exec(&SecretString::from(String::new())) {
      Ok(text) => text,
      Err(err) => {
        eprintln!("ERROR: Failed to create new note: {}",err);
        return;
      },
    };
    let decoded: DecodedArtifact = DecodedArtifact::from(text.expose_secret());
    let artifact: Artifact = match decoded.encode() {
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
