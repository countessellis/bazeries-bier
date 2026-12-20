use ellis_std::{
  protocol::*,
  databases::secretsdb::*,
  util,
};

use super::*;

///////////// Bier

impl Bier {
  pub(super) fn process(&mut self, command: &str) -> SubsystemResponse {
    let parts: Vec<&str> = command.split(" ").collect();
    match parts[0] {
      "new"|"add"|"insert" => {
        if parts.len() > 1 {
          match parts[1] {
            "secret" => {
              if parts.len() >= 5 {
                match SecretsDBClient::insert_secret(&self.subsystems.channel("secrets"),&parts[2].to_string(),&Secret::new(&parts[3].to_string(),&parts[4].to_string())) {
                  Ok(()) => SubsystemResponse::Text(format!("Successfully added secret labeled '{}'.",parts[2])),
                  Err(err) => SubsystemResponse::Error(format!("Failed to add secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Adding a secret requires a label, a key, and the secret.")) }
            },
            _ => SubsystemResponse::Error(format!("Adding {} {} not implemented.",util::get_article(parts[1]),parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for adding.")) }
      },
      "get" => {
        if parts.len() > 1 {
          match parts[1] {
            "secret" => {
              if parts.len() >= 3 {
                match SecretsDBClient::get_secret(&self.subsystems.channel("secrets"),&parts[2].to_string()) {
                  Ok(secret) => SubsystemResponse::Text(format!("Label: '{}', Key: '{}', Value: '{}'.",parts[2],secret.key,secret.value.expose_secret())),
                  Err(err) => SubsystemResponse::Error(format!("Failed to get secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Adding a secret requires a label, a key, and the secret.")) }
            },
            _ => SubsystemResponse::Error(format!("Adding {} {} not implemented.",util::get_article(parts[1]),parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for get.")) }
      },
      "exit" => SubsystemResponse::Exit,
      _ => {
        log::error!("Command {} not implemented.",command);
        SubsystemResponse::Error(format!("Command {} not implemented.",command))
      },
    }
  }
}
