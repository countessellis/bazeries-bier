#![allow(dead_code)]

use env_logger::TimestampPrecision;
use log::LevelFilter;

use crate::logger::LogTarget;

// Build Constants:

pub(crate) const APP_NAME:    &str = "Bazeries' Bier";
pub(crate) const BUILD_NAME:  &str = env!("BUILD_NAME");
pub(crate) const VERSION_ID:  &str = env!("CARGO_PKG_VERSION");
pub(crate) const BUILD_TIME:  &str = env!("BUILD_TIME");
pub(crate) const BUILD_ID:    &str = env!("BUILD_ID");
pub(crate) const AUTHORS:     &str = env!("CARGO_PKG_AUTHORS");
pub(crate) const COPYRIGHT:   &str = "2026";
pub(crate) const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");
pub(crate) const LICENSE:     &str = env!("CARGO_PKG_LICENSE");


// Logging Constants:
pub(crate) const DEFAULT_LOG_LEVEL:            LevelFilter                                 = LevelFilter::Debug; // LevelFilter::Info;
pub(crate) const DEFAULT_LOG_FORMAT_TIMESTAMP: Option<env_logger::fmt::TimestampPrecision> = Some(TimestampPrecision::Millis); // None;
pub(crate) const DEFAULT_LOG_FORMAT_LEVEL:     bool                                        = true; // false;
pub(crate) const DEFAULT_LOG_FORMAT_TARGET:    bool                                        = true; // false;
pub(crate) const DEFAULT_LOG_DIR:              &'static str                                = "logs";
pub(crate) const DEFAULT_LOG_FILE:             &'static str                                = "bazeries-bier.log";
pub(crate) const DEFAULT_LOG_TARGET:           LogTarget                                   = LogTarget::Stdout;
//pub(crate) const DEFAULT_LOG_TARGET:           LogTarget                                   = LogTarget::File(DEFAULT_LOG_DIR, DEFAULT_LOG_FILE);
pub(crate) const DEFAULT_LOG_NO_DEBUG_MODULES: &[&str]                                     = &[
];
pub(crate) const REDACT_LOG_LIST:              &str                                        = "config/redact_list.txt";

// Path Constants:

pub(crate) const DEFAULT_CONFIG_DIR:  &str = "config";
pub(crate) const DEFAULT_CONFIG_FILE: &str = "bazeries-bier.cfg";
pub(crate) const DEFAULT_CACHE_DIR:   &str = "cache";

// Bazeries' Bier Defaults:
pub(crate) const MODE_LIST:        &[&str] = &["help"];
pub(crate) const DEFAULT_MODE:     &str    = "vault";
pub(crate) const DEFAULT_WAIT:     u64     = 0;
pub(crate) const DEFAULT_PATH:     &str    = "bazeries.bier";
pub(crate) const DEFAULT_PROMPT:   &str    = "Bazeries' Bier> ";
pub(crate) const DEFAULT_INTRO:    &str    = "Welcome to Bazeries' Bier!";
pub(crate) const DEFAULT_KEY_SIZE: u32     = 8196;
pub(crate) const BIER_SYNTAX:      &[&str] = &[
  "new artifact",
  "new secret",
  "new cert",
  "add artifact",
  "add secret",
  "insert artifact",
  "insert secret",
  "get artifact",
  "get secret",
  "delete artifact",
  "delete secret",
  "list artifacts",
  "list secrets",
  "exit",
];

// Includes:
pub(crate) const SPLASH_COLOUR:          u8    = 23;
pub(crate) const SPLASH_PNG:             &[u8] = include_bytes!("../../resources/bazeries-bier.png");
pub(crate) const SPLASH_TXT:             &str  = include_str!("../../resources/bazeries-bier.txt");
pub(crate) const HELP_TEMPLATE:          &str  = include_str!("../../resources/help.tpl");
