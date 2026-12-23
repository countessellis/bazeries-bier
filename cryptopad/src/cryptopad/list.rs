use ellis_std::databases::secretsdb::*;

use super::*;

///////////// Cryptopad

impl Cryptopad {
  pub(crate) fn list(&mut self) {
    match SecretsDBClient::list_artifacts(&self.subsystems.channel("secrets")) {
      Ok(artifacts) => println!("{}",artifacts),
      Err(err) => eprintln!("ERROR: Failed to list notesi in the bier: {}",err),
    }
  }
}
