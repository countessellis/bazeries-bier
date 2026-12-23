use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn edit(&mut self, filename: &String) {
    if filename.is_empty() {
      eprintln!("Error: Filename required!");
      return;
    }
    let artifact: Artifact = match SecretsDBClient::get_artifact(&self.subsystems.channel("secrets"),&filename) {
      Ok(artifact) => artifact,
      Err(err) => {
        eprintln!("ERROR: Failed to load note {}: {}",filename,err);
        return;
      },
    };
    let existing = match artifact.decode() {
      Ok(decoded) => match decoded {
        DecodedArtifact::Text(text) => text,
        _ => {
          eprintln!("ERROR: Only text notes are supported, found {}.",decoded);
          return;
        },
      }
      Err(err) => {
        eprintln!("ERROR: Failed to decode note {}: {}",filename,err);
        return;
      },
    };
    let text: SecretString = match self.exec(&existing) {
      Ok(text) => text,
      Err(err) => {
        eprintln!("ERROR: Failed to edit note {}: {}",filename,err);
        return;
      },
    };
    let decoded: DecodedArtifact = DecodedArtifact::from(text.expose_secret());
    let artifact: Artifact = match decoded.encode() {
      Ok(artifact) => artifact,
      Err(err) => {
        eprintln!("ERROR: Failed to store edited note {} in the bier: {}",filename,err);
        return;
      },
    };
    match SecretsDBClient::insert_artifact(&self.subsystems.channel("secrets"),filename,&artifact) {
      Ok(()) => println!("SUCCESS: Successfully saved edited note {} in the bier.",filename),
      Err(err) => eprintln!("ERROR: Failed to store edited note in the bier: {}",err),
    }
  }
}
