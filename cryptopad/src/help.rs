use std::fmt;

use ellis_std::{
  collections::{Fields,HashMap},
  util,
};

use crate::defaults::*;

///////////// Help

#[derive(Debug,Clone)]
pub(crate) struct Help;

impl fmt::Display for Help {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let details: Vec<String> = vec![
      format!(""),
      format!(" Command"),
      format!(""),
      format!("    <COMMAND>                              The <COMMAND> argument is one of the below."),
      format!(""),
      format!("  new <NOTE>                               Start editing a new note named <NOTE>."),
      format!("  edit <NOTE>                              Edit an existing note named <NOTE>."),
      format!("  list <NOTE>                              List notes in the bier."),
      format!("  delete <NOTE>                            Delete an existing note named <NOTE>."),
      format!("  import <FILENAME>                        Import a file as a note, <FILENAME> being the filesystem path"),
      format!("                                             filename in the vault will match."),
      format!("  export <NOTE>                            Export an existing note named <NOTE> as a file,"),
      format!("                                             unencrypted stored in the same directory as the"),
      format!("                                             bier with the same name as the note in the bier."),
      format!(""),
      format!(" Vault Settings"),
      format!(""),
      format!("  --path <FILENAME>                        Path to bier file (default: {})",DEFAULT_PATH),
      format!("  --cache_dir <DIR>                        Cache directory (default: {})",DEFAULT_CACHE_DIR),
      format!(""),
      format!(" General Application Settings"),
      format!(""),
      format!("  --mode <MODE>                            Mode to run in (default: {}, choices: {})",DEFAULT_MODE,MODE_LIST.join(", ")),
      format!("  --help | -h                              Display this help message"),
      format!("  --version | -V                           Display version"),
    ];
    let fields: Fields = Fields::new(&HashMap::from([
      ("RUNAS",format!("{} <COMMAND>",util::bin_name(BUILD_NAME))),
      ("DESCRIPTION",DESCRIPTION.to_string()),
      ("DETAILS",details.join("\n")),
      ("COPYRIGHT",COPYRIGHT.to_string()),
      ("AUTHORS",AUTHORS.to_string()),
    ]));
    let help: String = util::render(&HELP_TEMPLATE.to_string(),&fields);
    write!(f, "{}",help)
  }
}

impl Help {
  pub(crate) fn new() -> Self {
    Self 
  }
}

