//! The only place that names the YAML crate.
//!
//! rompom reads three kinds of YAML file — the configuration, `state.yml` and `run.yml` —
//! and all of them predate the parser now in use. Two options decide whether those files
//! still load and whether a mistake in one of them can be reported safely, so they are
//! set here, once, rather than at each call site where one would eventually be forgotten.

use serde::{de::DeserializeOwned, Serialize};

/// What a document that cannot be read fails with. Its `Display` carries the line and
/// the column, and nothing of the document itself.
pub type Error = serde_saphyr::Error;

/// What a value that cannot be written fails with.
pub type WriteError = serde_saphyr::SerializeError;

/// Reads a YAML document.
///
/// - `null_as_string`: a key left blank (`login:`) is an empty string for a `String`
///   field, as it always was. Without it the starter config `--init` writes, where the
///   credentials are blank, does not load at all.
/// - `with_snippet: false`: by default an error quotes the lines around the mistake.
///   The configuration holds the ScreenScraper passwords a few lines from anything a
///   user is likely to get wrong, and an error message ends up in a terminal, a log or
///   a bug report.
pub fn from_str<T: DeserializeOwned>(document: &str) -> Result<T, Error> {
  let options = serde_saphyr::options! {
    null_as_string: true,
    with_snippet: false,
  };
  serde_saphyr::from_str_with_options(document, options)
}

/// Reads a YAML document nobody has described, to edit it and write it back.
///
/// Without a Rust type to aim for, the parser has to guess what each scalar is, and the
/// defaults guess generously: a directory called `007` comes back as the number 7 and a
/// system called `yes` as a boolean. Rewriting the file would then change values the
/// edit never touched. These options keep such spellings as the strings they were
/// written as — which is also what the previous parser did.
pub fn from_str_untyped(document: &str) -> Result<serde_json::Value, Error> {
  let options = serde_saphyr::options! {
    null_as_string: true,
    with_snippet: false,
    strict_booleans: true,
    leading_zero_numbers_as_strings: true,
    allow_numeric_underscores: false,
  };
  serde_saphyr::from_str_with_options(document, options)
}

/// Writes a value as a YAML document.
pub fn to_string<T: Serialize>(value: &T) -> Result<String, WriteError> {
  serde_saphyr::to_string(value)
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde::Deserialize;

  #[derive(Deserialize, Debug)]
  struct Account {
    login: String,
    password: String,
    #[allow(dead_code)]
    quota: u32,
  }

  /// The whole reason `from_str` exists. The mistake is on the line after the password,
  /// which is where a snippet of the surrounding lines would reach.
  #[test]
  fn an_error_names_the_line_and_quotes_nothing() {
    let document = "login: someone\npassword: hunter2-do-not-print\nquota: plenty\n";
    let message = from_str::<Account>(document).unwrap_err().to_string();

    assert!(message.contains("line 3"), "got: {}", message);
    assert!(!message.contains("hunter2"), "got: {}", message);
    assert!(!message.contains("someone"), "got: {}", message);
  }

  /// Same, with the mistake on the password itself.
  #[test]
  fn an_error_on_a_secret_does_not_quote_it() {
    let document = "login: someone\npassword: [hunter2-do-not-print]\nquota: 3\n";
    let message = from_str::<Account>(document).unwrap_err().to_string();

    assert!(message.contains("line 2"), "got: {}", message);
    assert!(!message.contains("hunter2"), "got: {}", message);
  }

  /// An untyped read followed by a write must hand back the scalars it was given.
  #[test]
  fn an_untyped_read_keeps_the_spelling_of_strings() {
    let document = "dir: 007\nname: yes\nbasename: 1_000\nid: 42\nfilter: \"*.zip\"\n";
    let value = from_str_untyped(document).unwrap();

    assert_eq!(value["dir"], "007");
    assert_eq!(value["name"], "yes");
    assert_eq!(value["basename"], "1_000");
    assert_eq!(value["id"], 42);

    let reread = from_str_untyped(&to_string(&value).unwrap()).unwrap();
    assert_eq!(reread, value);
    let keys: Vec<&String> = reread.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["dir", "name", "basename", "id", "filter"]);
  }

  /// A key with nothing after it is YAML null, and a `String` field has always taken
  /// it as the empty string here.
  #[test]
  fn a_blank_value_is_an_empty_string() {
    let account: Account = from_str("login:\npassword: ~\nquota: 3\n").unwrap();

    assert_eq!(account.login, "");
    assert_eq!(account.password, "~");
  }
}
