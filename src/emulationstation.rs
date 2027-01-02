use serde::Serialize;

use screenscraper::jeuinfo::JeuInfo;

#[derive(Serialize, Debug)]
#[serde(rename = "game")]
pub struct Game {
  pub path: String,
  pub name: String,
  pub desc: String,
  pub rating: f32,
  pub releasedate: String,
  pub developer: String,
  pub publisher: String,
  pub genre: String,
  pub players: String,
  pub region: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub image: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub thumbnail: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub video: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub marquee: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub screenshot: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub wheel: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub manual: Option<String>,
}

/// Format EmulationStation expects in `<releasedate>`.
/// What `release_date` answers when ScreenScraper has no usable date.
const EPOCH: &str = "19700101T000000";

/// Converts a ScreenScraper release date into the EmulationStation format
/// (`YYYYMMDDTHHMMSS`), falling back to the epoch on anything it cannot parse.
///
/// ScreenScraper sends either a year (`"1994"`), a full date (`"1994-10-18"`), or a
/// placeholder (`"0000-00-00"`, empty). This used to test the string *length* and then
/// `unwrap()` the parse, which is not a validation at all: `"abcd"` is four characters
/// and `"2024-13-45"` is ten. Either one killed the worker thread mid-run.
///
/// Written by hand rather than on a date crate: there is no time zone, no clock and no
/// arithmetic here, only three numbers to check and print back.
fn release_date(ss_date: &str) -> String {
  let (year, month, day) = match ss_date.as_bytes() {
    y if y.len() == 4 => (digits(y), Some(1), Some(1)),
    [y @ .., b'-', m1, m2, b'-', d1, d2] if y.len() == 4 && ss_date != "0000-00-00" => {
      (digits(y), digits(&[*m1, *m2]), digits(&[*d1, *d2]))
    }
    _ => return EPOCH.to_string(),
  };

  match (year, month, day) {
    (Some(y), Some(m), Some(d)) if (1..=days_in_month(y, m)).contains(&d) => {
      format!("{y:04}{m:02}{d:02}T000000")
    }
    _ => EPOCH.to_string(),
  }
}

/// The number written in `bytes`, when every one of them is an ASCII digit. `str::parse`
/// would also take a leading `+`, and `"+994"` is not a year.
fn digits(bytes: &[u8]) -> Option<u32> {
  bytes.iter().try_fold(0u32, |n, b| {
    b.is_ascii_digit().then(|| n * 10 + u32::from(b - b'0'))
  })
}

/// Days in a month of the Gregorian calendar, and 0 for a month that does not exist —
/// so that no day can fall inside it.
fn days_in_month(year: u32, month: u32) -> u32 {
  let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
  match month {
    1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
    4 | 6 | 9 | 11 => 30,
    2 if leap => 29,
    2 => 28,
    _ => 0,
  }
}

impl Game {
  pub fn from_jeuinfo(jeu: &Option<JeuInfo>, path: &str, lang: &[&str]) -> Game {
    let region_fav = &["wor", "eu", "us", "fr", "jp", "ss"];

    let name = jeu
      .as_ref()
      .map(|x| x.find_name(region_fav))
      .unwrap_or_default();
    let desc = jeu.as_ref().map(|x| x.find_desc(lang)).unwrap_or_default();
    let ss_date = jeu
      .as_ref()
      .map(|x| x.find_date(region_fav))
      .unwrap_or_default();
    let genre = jeu.as_ref().map(|x| x.find_genre(lang)).unwrap_or_default();

    let players = jeu
      .as_ref()
      .and_then(|x| x.joueurs.as_ref())
      .map(|y| y.text.clone())
      .unwrap_or_else(|| "Unknown".to_string());

    let rating = match jeu {
      None => 0.8,
      Some(x) => x
        .note
        .as_ref()
        .and_then(|y| y.text.parse::<f32>().ok())
        .map(|n| n / 20.0)
        .unwrap_or(0.0),
    };

    let releasedate = release_date(&ss_date);

    let region = jeu
      .as_ref()
      .and_then(|x| x.rom.as_ref())
      .and_then(|y| y.regions.as_ref())
      .and_then(|z| z.regions_shortname.first())
      .cloned()
      .unwrap_or_default();

    let developer = jeu
      .as_ref()
      .and_then(|x| x.developpeur.as_ref())
      .map(|d| d.text.clone())
      .unwrap_or_else(|| "Unknown".to_string());

    let publisher = jeu
      .as_ref()
      .and_then(|x| x.editeur.as_ref())
      .map(|e| e.text.clone())
      .unwrap_or_else(|| "Unknown".to_string());

    Game {
      path: format!("./{}", path),
      name,
      desc,
      rating,
      releasedate,
      developer,
      publisher,
      genre,
      players,
      region,
      image: None,
      thumbnail: None,
      video: None,
      marquee: None,
      screenshot: None,
      wheel: None,
      manual: None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The shapes ScreenScraper actually sends.
  #[test]
  fn release_date_handles_the_normal_shapes() {
    assert_eq!(release_date("1994"), "19940101T000000");
    assert_eq!(release_date("1994-10-18"), "19941018T000000");
  }

  /// Placeholders, which are common in the ScreenScraper data.
  #[test]
  fn release_date_falls_back_on_placeholders() {
    assert_eq!(release_date("0000-00-00"), EPOCH);
    assert_eq!(release_date(""), EPOCH);
  }

  /// The reason this stopped being an unwrap. Testing the string length is not a
  /// validation: each of these has the "right" length and used to panic on parse,
  /// killing the worker and hanging the run.
  #[test]
  fn release_date_survives_a_malformed_date_of_the_right_length() {
    assert_eq!(release_date("abcd"), EPOCH, "four characters, not a year");
    assert_eq!(release_date("2024-13-45"), EPOCH, "month 13, day 45");
    assert_eq!(release_date("1994-02-30"), EPOCH, "30 February");
    assert_eq!(release_date("xxxx-xx-xx"), EPOCH);
    assert_eq!(release_date("199X"), EPOCH);
  }

  /// Lengths the branches do not cover at all must still produce a usable date.
  #[test]
  fn release_date_falls_back_on_unexpected_lengths() {
    assert_eq!(release_date("1994-10"), EPOCH);
    assert_eq!(release_date("18 October 1994"), EPOCH);
  }

  /// The calendar is the part a hand-written parser gets wrong: 29 February exists one
  /// year in four, except at the turn of a century, except every fourth century.
  #[test]
  fn release_date_knows_the_leap_years() {
    assert_eq!(release_date("1996-02-29"), "19960229T000000");
    assert_eq!(release_date("2000-02-29"), "20000229T000000");
    assert_eq!(release_date("1995-02-29"), EPOCH);
    assert_eq!(release_date("1900-02-29"), EPOCH);
    assert_eq!(release_date("1994-04-31"), EPOCH, "April has 30 days");
    assert_eq!(release_date("1994-12-31"), "19941231T000000");
    assert_eq!(release_date("1994-00-10"), EPOCH, "month 0");
    assert_eq!(release_date("1994-10-00"), EPOCH, "day 0");
  }

  /// A separator that is not a dash, and a length counted in bytes rather than
  /// characters: neither may be read as a date, and neither may panic on a slice.
  #[test]
  fn release_date_wants_dashes_and_digits() {
    assert_eq!(release_date("1994/10/18"), EPOCH);
    assert_eq!(
      release_date("1994-10-é"),
      EPOCH,
      "ten bytes, nine characters"
    );
    assert_eq!(release_date("é99"), EPOCH, "four bytes, three characters");
    assert_eq!(release_date("+994"), EPOCH, "a sign is not a digit");
  }
}
