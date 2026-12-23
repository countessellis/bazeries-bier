use ellis_std::{
  protocol::*,
  databases::secretsdb::*,
  security::cert_auth::{CA,CertProfile},
  util,
};

use super::*;

use crate::defaults::*;

///////////// Bier

impl Bier {
  pub(super) fn process(&mut self, command: &str) -> SubsystemResponse {
    let parts: Vec<&str> = command.split(" ").collect();
    match parts[0] {
      "new"|"add"|"insert" => {
        if parts.len() > 1 {
          match parts[1] {
            "artifact" => {
              if parts.len() >= 4 {
                let format: ArtifactFormat = match ArtifactFormat::from_str(parts[3]) {
                  Ok(format) => format,
                  Err(err)   => return SubsystemResponse::Error(format!("Invalid format provided, please choose from data/text/x509/aes/rsa: {}",err)),
                };
                let artifact: Artifact = match Artifact::from_file(parts[2],&format) {
                  Ok(artifact) => artifact,
                  Err(err)   => return SubsystemResponse::Error(format!("Failed to load artifact from {}: {}",parts[2],err)),
                };
                match SecretsDBClient::insert_artifact(&self.subsystems.channel("secrets"),&parts[2].to_string(),&artifact) {
                  Ok(()) => SubsystemResponse::Text(format!("Successfully added secret labeled '{}'.",parts[2])),
                  Err(err) => SubsystemResponse::Error(format!("Failed to add secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Adding a secret requires a label, a key, and the secret.")) }
            },
            "secret" => {
              if parts.len() >= 5 {
                match SecretsDBClient::insert_secret(&self.subsystems.channel("secrets"),&parts[2].to_string(),&Secret::new(&parts[3].to_string(),&parts[4].to_string())) {
                  Ok(()) => SubsystemResponse::Text(format!("Successfully added secret labeled '{}'.",parts[2])),
                  Err(err) => SubsystemResponse::Error(format!("Failed to add secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Adding a secret requires a label, a key, and the secret.")) }
            },
            "cert" => {
              if parts.len() >= 5 {
                let profile: CertProfile = match CertProfile::from_str(parts[3]) {
                  Ok(profile) => profile,
                  Err(err)    => return SubsystemResponse::Error(err),
                };
                let valid_days: u32 = match parts[4].parse::<u32>() {
                  Ok(valid_days) => valid_days,
                  Err(err)       => return SubsystemResponse::Error(format!("Failed to parse number of days from {}: {}",parts[3],err)),
                };
                let mut sans: Vec<&str> = match profile {
                  CertProfile::Server => vec![parts[2]],
                  CertProfile::Client => Vec::new(),
                };
                for extra in &parts[5..] {
                  sans.push(extra);
                }
                let (csr,key) = match CA::generate_csr(parts[2],&sans,DEFAULT_KEY_SIZE) {
                  Ok((csr,key)) => (csr,key),
                  Err(err)      => return SubsystemResponse::Error(format!("Failed to generate certificate signing request: {}",err)),
                };
                let cert = match SecretsDBClient::sign_cert(&self.subsystems.channel("secrets"),&csr,profile,valid_days) {
                  Ok(cert) => cert,
                  Err(err) => return SubsystemResponse::Error(format!("Failed to sign certificate: {}", err)),
                };
                let key = match DecodedArtifact::Rsa(key).encode() {
                  Ok(key)  => key,
                  Err(err) => return SubsystemResponse::Error(format!("Failed to encode private key: {}", err)),
                };
                let key_label:  String = format!("{}.key.pem",parts[2]);
                let cert_label: String = format!("{}.cert.pem",parts[2]);
                match SecretsDBClient::insert_artifact(&self.subsystems.channel("secrets"),&key_label,&key) {
                  Ok(()) => (),
                  Err(err) => return SubsystemResponse::Error(format!("Failed to store key as {}: {}",key_label,err)),
                }
                match SecretsDBClient::insert_artifact(&self.subsystems.channel("secrets"),&cert_label,&cert) {
                  Ok(()) => (),
                  Err(err) => return SubsystemResponse::Error(format!("Failed to store cert as {}: {}",cert_label,err)),
                }
                SubsystemResponse::Text(format!("New cert {} and new private key {} stored in bier.",key_label,cert_label))
              } else { SubsystemResponse::Error(format!("Generating a new cert requires a common name, the cert type, and how many days it should be valid.")) }
            },
            _ => SubsystemResponse::Error(format!("Adding {} {} not implemented.",util::get_article(parts[1]),parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for adding.")) }
      },
      "get" => {
        if parts.len() > 1 {
          match parts[1] {
            "artifact" => {
              if parts.len() >= 3 {
                match SecretsDBClient::get_artifact(&self.subsystems.channel("secrets"),&parts[2].to_string()) {
                  Ok(artifact) => {
                    let path: String = format!("{}/{}",self.config.get("cache_dir"),parts[2]);
                    match artifact.to_file(&path) {
                      Ok(())   => SubsystemResponse::Text(format!("Artifact saved to cache at {}, be sure to protect file!",path)),
                      Err(err) => SubsystemResponse::Error(format!("Failed to save artifact to cache at {}: {}",path,err)),
                    }
                  },
                  Err(err) => SubsystemResponse::Error(format!("Failed to get artifact labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Getting artifact requires a label.")) }
            },
            "secret" => {
              if parts.len() >= 3 {
                match SecretsDBClient::get_secret(&self.subsystems.channel("secrets"),&parts[2].to_string()) {
                  Ok(secret) => SubsystemResponse::Text(format!("Label: '{}', Key: '{}', Value: '{}'.",parts[2],secret.key,secret.value.expose_secret())),
                  Err(err) => SubsystemResponse::Error(format!("Failed to get secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Getting a secret requires a label.")) }
            },
            _ => SubsystemResponse::Error(format!("Getting {} {} not implemented.",util::get_article(parts[1]),parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for get.")) }
      },
      "delete" => {
        if parts.len() > 1 {
          match parts[1] {
            "artifact" => {
              if parts.len() >= 3 {
                match SecretsDBClient::delete_artifact(&self.subsystems.channel("secrets"),&parts[2].to_string()) {
                  Ok(()) => SubsystemResponse::Text(format!("Successfully deleted artifact named {}.",parts[2])),
                  Err(err) => SubsystemResponse::Error(format!("Failed to delete artifact labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Deleting an artifact requires a label.")) }
            },
            "secret" => {
              if parts.len() >= 3 {
                match SecretsDBClient::delete_secret(&self.subsystems.channel("secrets"),&parts[2].to_string()) {
                  Ok(()) => SubsystemResponse::Text(format!("Successfully deleted secret named {}.",parts[2])),
                  Err(err) => SubsystemResponse::Error(format!("Failed to delete secret labeled '{}': {}",parts[2],err)),
                }
              } else { SubsystemResponse::Error(format!("Deleting a secret requires a label.")) }
            },
            _ => SubsystemResponse::Error(format!("Getting {} {} not implemented.",util::get_article(parts[1]),parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for delete.")) }
      },
      "list" => {
        if parts.len() > 1 {
          match parts[1] {
            "artifacts" => {
              match SecretsDBClient::list_artifacts(&self.subsystems.channel("secrets")) {
                Ok(artifacts) => SubsystemResponse::Text(artifacts),
                Err(err) => SubsystemResponse::Error(format!("Failed to list artifacts: {}",err)),
              }
            },
            "secrets" => {
              match SecretsDBClient::list_secrets(&self.subsystems.channel("secrets")) {
                Ok(secrets) => SubsystemResponse::Text(secrets),
                Err(err) => SubsystemResponse::Error(format!("Failed to list secrets: {}",err)),
              }
            },
            _ => SubsystemResponse::Error(format!("Listing {} not implemented.",parts[1])),
          }
        } else { SubsystemResponse::Error(format!("Type is required for list.")) }
      },
      "exit"|"quit" => {
       match SecretsDBClient::exit(&self.subsystems.channel("secrets")) {
         Ok(()) => SubsystemResponse::Exit,
         Err(err) => SubsystemResponse::Error(format!("Failed to process database exit command: {}",err)),
        }
      },
      _ => {
        log::error!("Command {} not implemented.",command);
        SubsystemResponse::Error(format!("Command {} not implemented.",command))
      },
    }
  }
}
