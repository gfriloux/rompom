use std::{fs, io};

use crossterm::{
  event::{self, Event, KeyCode, KeyModifiers},
  execute,
  terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
  backend::CrosstermBackend,
  layout::{Constraint, Direction, Layout},
  style::{Color, Modifier, Style},
  widgets::{Block, Borders, List, ListItem, Paragraph},
  Terminal,
};
use snafu::ResultExt;

use super::{
  Conf, ConfRaw, ParseConfigurationSnafu, ReadConfigurationSnafu, Result,
  SerializeConfigurationSnafu, WriteConfigurationSnafu, SUPPORTED_LANGS,
};

pub(super) fn order_languages_tui() -> Option<Vec<String>> {
  enable_raw_mode().ok()?;
  let mut stdout = io::stdout();
  execute!(stdout, EnterAlternateScreen).ok()?;
  let backend = CrosstermBackend::new(stdout);
  let mut terminal = Terminal::new(backend).ok()?;

  // All languages are always present — user just sets their priority order
  let mut order: Vec<usize> = (0..SUPPORTED_LANGS.len()).collect();
  let mut cursor: usize = 0;
  let mut result = None;

  loop {
    let cursor_c = cursor;
    let order_c = order.clone();

    terminal
      .draw(|f| {
        let area = f.area();
        let block = Block::default()
          .title(" rompom — Language priority ")
          .borders(Borders::ALL);
        let inner = block.inner(area);
        f.render_widget(block, area);

        let chunks = Layout::default()
          .direction(Direction::Vertical)
          .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
          ])
          .split(inner);

        let hint =
          Paragraph::new("↑↓ navigate · +/- move item up/down · Enter confirm · Esc cancel");
        f.render_widget(hint, chunks[0]);

        let items: Vec<ListItem> = order_c
          .iter()
          .enumerate()
          .map(|(pos, &lang_idx)| {
            let (code, name) = SUPPORTED_LANGS[lang_idx];
            let style = if pos == cursor_c {
              Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD)
            } else {
              Style::default()
            };
            ListItem::new(format!("{:2}  {} — {}", pos + 1, code, name)).style(style)
          })
          .collect();

        f.render_widget(List::new(items), chunks[1]);

        let priority_text: Vec<&str> = order_c.iter().map(|&i| SUPPORTED_LANGS[i].0).collect();
        f.render_widget(
          Paragraph::new(format!("Priority: {}", priority_text.join(" → ")))
            .style(Style::default().fg(Color::Cyan)),
          chunks[2],
        );
      })
      .ok();

    if let Ok(Event::Key(key)) = event::read() {
      match (key.code, key.modifiers) {
        (KeyCode::Up, KeyModifiers::NONE) | (KeyCode::Char('k'), KeyModifiers::NONE) => {
          cursor = cursor.saturating_sub(1);
        }
        (KeyCode::Down, KeyModifiers::NONE) | (KeyCode::Char('j'), KeyModifiers::NONE) => {
          if cursor < order.len() - 1 {
            cursor += 1;
          }
        }
        (KeyCode::Char('+'), _) => {
          if cursor > 0 {
            order.swap(cursor, cursor - 1);
            cursor -= 1;
          }
        }
        (KeyCode::Char('-'), _) => {
          if cursor < order.len() - 1 {
            order.swap(cursor, cursor + 1);
            cursor += 1;
          }
        }
        (KeyCode::Enter, _) => {
          result = Some(
            order
              .iter()
              .map(|&i| SUPPORTED_LANGS[i].0.to_string())
              .collect(),
          );
          break;
        }
        (KeyCode::Esc, _) | (KeyCode::Char('q'), KeyModifiers::NONE) => {
          break;
        }
        _ => {}
      }
    }
  }

  let _ = disable_raw_mode();
  let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
  result
}

/// Rewrites every system's `ia_items` as a `source.internet_archive` block, and returns
/// the new document. `file` is only there to name the configuration in an error.
///
/// The document is edited as an untyped tree rather than through `ConfRaw`, so that
/// whatever else the file holds — keys rompom does not know included — comes out the
/// other side, in the order it went in. Comments do not: no tree keeps them.
///
/// `filter` was a single string and is now a list, and a system that had no `ia_items`
/// is left exactly as it was.
fn migrate_ia_items(data: &str, file: &str) -> Result<String> {
  use serde_json::{json, Value};

  let mut document =
    crate::yaml::from_str_untyped(data).context(ParseConfigurationSnafu { path: file })?;

  let systems = document
    .get_mut("systems")
    .and_then(Value::as_array_mut)
    .map(Vec::as_mut_slice)
    .unwrap_or_default();

  for system in systems {
    let Some(system) = system.as_object_mut() else {
      continue;
    };
    // `shift_remove`, not `remove`: with insertion order kept, `remove` fills the hole
    // with the last key and so reorders the system it was asked to leave alone.
    let Some(ia_items) = system.shift_remove("ia_items") else {
      continue;
    };

    let items: Vec<Value> = ia_items
      .as_array()
      .map(Vec::as_slice)
      .unwrap_or_default()
      .iter()
      .map(|item| {
        json!({
          "item": item["item"],
          "filter": [item["filter"].as_str().unwrap_or("*")],
        })
      })
      .collect();

    system.insert("source".to_string(), json!({ "internet_archive": items }));
  }

  crate::yaml::to_string(&document).context(SerializeConfigurationSnafu { path: file })
}

impl Conf {
  pub fn update(file: &str) -> Result<()> {
    let data = fs::read_to_string(file).context(ReadConfigurationSnafu { path: file })?;
    let raw: ConfRaw =
      crate::yaml::from_str(data.as_str()).context(ParseConfigurationSnafu { path: file })?;

    let lang_missing = raw.lang.as_ref().is_none_or(|l| l.is_empty());
    let ia_items_present = raw.systems.iter().any(|s| s.ia_items.is_some());

    if !lang_missing && !ia_items_present {
      println!("Configuration is already up to date.");
      return Ok(());
    }

    // Migration 1 : lang manquant → TUI de sélection
    let data = if lang_missing {
      let chosen = match order_languages_tui() {
        Some(langs) => langs,
        None => {
          eprintln!("No language selected. Aborting.");
          std::process::exit(1);
        }
      };

      let lang_yaml = chosen
        .iter()
        .map(|c| format!("  - {}", c))
        .collect::<Vec<_>>()
        .join("\n");
      let lang_block = format!("lang:\n{}\n\n", lang_yaml);

      let updated = if data.contains("\nlang:") || data.starts_with("lang:") {
        let re_start = data.find("lang:").unwrap();
        let rest = &data[re_start + 5..];
        let re_end = rest
          .find("\n\n")
          .or_else(|| rest.find("\nsystems:"))
          .map(|i| re_start + 5 + i)
          .unwrap_or(data.len());
        format!(
          "{}{}{}",
          &data[..re_start],
          lang_block,
          data[re_end..].trim_start_matches('\n')
        )
      } else {
        data.replacen("systems:", &format!("{}systems:", lang_block), 1)
      };

      fs::write(file, &updated).context(WriteConfigurationSnafu { path: file })?;
      println!(
        "Configuration updated: {} (lang: {})",
        file,
        chosen.join(", ")
      );
      updated
    } else {
      data
    };

    // Migration 2 : ia_items → source.internet_archive
    if ia_items_present {
      let updated = migrate_ia_items(&data, file)?;
      fs::write(file, updated).context(WriteConfigurationSnafu { path: file })?;
      println!("Configuration updated: ia_items migrated to source.internet_archive");
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const OLD_FORMAT: &str = include_str!("../fixtures/conf-ia_items.yml");

  fn migrated() -> serde_json::Value {
    let document = migrate_ia_items(OLD_FORMAT, "rompom.yml").unwrap();
    crate::yaml::from_str_untyped(&document).unwrap()
  }

  /// `ia_items` goes, `source.internet_archive` arrives, and `filter` becomes a list.
  #[test]
  fn ia_items_become_an_internet_archive_source() {
    let document = migrated();
    let atomiswave = &document["systems"][1];

    assert!(atomiswave.get("ia_items").is_none());
    assert_eq!(
      atomiswave["source"]["internet_archive"],
      serde_json::json!([
        { "item": "atomiswave_complete", "filter": ["*.zip"] },
        { "item": "atomiswave_extras", "filter": ["*.7z"] },
      ])
    );
  }

  /// The migration is not the owner of the file. A key it has never heard of stays, the
  /// keys keep their order, and a system with nothing to migrate is not given a `source`.
  /// In the fixture `ia_items` sits in the middle of its system: taking it out must not
  /// pull the last key into the gap.
  #[test]
  fn the_rest_of_the_file_is_left_as_it_was() {
    let document = migrated();

    let top: Vec<&String> = document.as_object().unwrap().keys().collect();
    assert_eq!(top, ["screenscraper", "lang", "systems"]);
    assert_eq!(
      document["screenscraper"]["user"]["password"],
      "userpassword"
    );
    assert_eq!(document["lang"], serde_json::json!(["fr", "en"]));

    let atomiswave: Vec<&String> = document["systems"][1].as_object().unwrap().keys().collect();
    assert_eq!(
      atomiswave,
      [
        "name",
        "id",
        "basename",
        "depends",
        "dir",
        "a_key_rompom_does_not_know",
        "source"
      ]
    );

    let neogeo = &document["systems"][2];
    assert!(neogeo.get("source").is_none());
    assert_eq!(neogeo["dir"], "neogeo");
  }

  /// What the migration is for: the file it writes loads, and no longer asks to be
  /// migrated.
  #[test]
  fn a_migrated_config_loads() {
    let document = migrate_ia_items(OLD_FORMAT, "rompom.yml").unwrap();
    let path = std::env::temp_dir().join("rompom-update-tests-migrated.yml");
    fs::write(&path, document).unwrap();

    let conf = Conf::load(&path.to_str().unwrap().to_string()).unwrap();

    match conf.find_system("snes").unwrap().source {
      Some(super::super::Source::InternetArchive(items)) => {
        assert_eq!(items[0].item, "No-Intro_Nintendo-Super-NES");
        assert_eq!(items[0].filter, vec!["*.zip".to_string()]);
      }
      other => panic!("expected an Internet Archive source, got: {:?}", other),
    }
  }

  /// A mistake in the file is reported with its line, and with none of the file.
  #[test]
  fn a_broken_config_is_not_quoted_back() {
    let broken = "screenscraper:\n  user:\n    password: hunter2-do-not-print\nsystems: [\n";
    let message = migrate_ia_items(broken, "rompom.yml")
      .unwrap_err()
      .to_string();

    assert!(message.contains("rompom.yml"), "got: {}", message);
    assert!(message.contains("line"), "got: {}", message);
    assert!(!message.contains("hunter2"), "got: {}", message);
  }
}
