//! The only place that names the YAML crate.
//!
//! rompom reads three kinds of YAML file — the configuration, `state.yml` and `run.yml` —
//! and all of them predate the parser now in use. Two options decide whether those files
//! still load and whether a mistake in one of them can be reported safely, so they are
//! set here, once, rather than at each call site where one would eventually be forgotten.

use serde::{de::DeserializeOwned, Serialize};

/// What a document that cannot be read fails with. Its `Display` carries the line and
/// the column, and no value from the document. It can name a *key* — an unknown variant,
/// a field — which is why a secret must never be one.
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
///
/// - `budget`: see [`no_size_limit`].
/// - `duplicate_keys: LastWins`: a key written twice keeps its last value, as it always
///   did, instead of the whole file being refused. Nothing here writes one, but a
///   `state.yml` refused whole means every ROM downloaded again.
pub fn from_str<T: DeserializeOwned>(document: &str) -> Result<T, Error> {
  let options = serde_saphyr::options! {
    null_as_string: true,
    with_snippet: false,
    budget: no_size_limit(),
    duplicate_keys: serde_saphyr::DuplicateKeyPolicy::LastWins,
  };
  serde_saphyr::from_str_with_options(document, options)
}

/// The parser's budget, without its caps on how long a document may be.
///
/// The defaults stop at a million events, which a `state.yml` reaches around 30 000 ROMs
/// — an arcade set on Internet Archive is past that. The state was then refused whole,
/// every ROM treated as new, and the file written back just as long for the next run to
/// refuse again. These files are the user's own and are as long as their collection is.
/// The caps on nesting depth and on alias expansion are left as they come: they guard
/// against a document built to exhaust memory, and no honest file gets near them.
fn no_size_limit() -> Option<serde_saphyr::Budget> {
  serde_saphyr::budget! {
    max_events: usize::MAX,
    max_nodes: usize::MAX,
    max_total_scalar_bytes: usize::MAX,
  }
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
    budget: no_size_limit(),
    duplicate_keys: serde_saphyr::DuplicateKeyPolicy::LastWins,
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

  /// A `state.yml` is as long as the system has ROMs, and the parser ships with a cap of
  /// a million events — about 30 000 ROMs. Past it the state was refused whole, every
  /// ROM treated as new, and the file rewritten just as large for the next run to
  /// refuse again.
  #[test]
  fn a_long_document_is_read_to_the_end() {
    // One past the default cap, and no more: every entry is parsed in a debug build.
    let entries = 1_000_001;
    let document = "- 7\n".repeat(entries);

    let read: Vec<u8> = from_str(&document).unwrap();

    assert_eq!(read.len(), entries);
  }

  /// No writer here produces a key twice, but a hand edit or a botched merge does. The
  /// later one wins, as it always has, rather than the whole file being refused.
  #[test]
  fn a_key_written_twice_keeps_the_last() {
    let sha1s: std::collections::HashMap<String, String> =
      from_str("a.zip: first\nb.zip: other\na.zip: second\n").unwrap();

    assert_eq!(sha1s["a.zip"], "second");
    assert_eq!(sha1s.len(), 2);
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
