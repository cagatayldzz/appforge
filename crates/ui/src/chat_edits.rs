//! Edits the AI proposes for the store listing: the assistant wraps a final text in an `<appforge-edit>` tag, the chat shows it
//! as an Apply button, and the text only reaches the form when the user presses it.

/// The listing field an edit sets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditField {
  Name,
  Short,
  Description,
}

/// One proposed value for one field of one or both stores.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatEdit {
  pub ios: bool,
  pub android: bool,
  pub field: EditField,
  pub value: String,
  pub applied: bool,
}

const OPEN: &str = "<appforge-edit";
const CLOSE: &str = "</appforge-edit>";

fn attribute<'a>(attributes: &'a str, name: &str) -> Option<&'a str> {
  let start = attributes.find(&format!("{name}=\""))? + name.len() + 2;
  let end = attributes[start..].find('"')? + start;
  Some(&attributes[start..end])
}

/// Splits an answer into the text to show and the edits it proposes. A tag that is incomplete or names an unknown platform
/// or field is left out of the edits but never shown as raw markup.
pub fn parse_answer(raw: &str) -> (String, Vec<ChatEdit>) {
  let mut text = String::new();
  let mut edits = Vec::new();
  let mut rest = raw;
  while let Some(start) = rest.find(OPEN) {
    text.push_str(&rest[..start]);
    let after = &rest[start + OPEN.len()..];
    let Some(close_of_open) = after.find('>') else {
      rest = "";
      break;
    };
    let attributes = &after[..close_of_open];
    let body = &after[close_of_open + 1..];
    let Some(end) = body.find(CLOSE) else {
      rest = "";
      break;
    };
    let value = body[..end].trim().to_owned();
    let platform = attribute(attributes, "platform");
    let field = match attribute(attributes, "field") {
      Some("name") => Some(EditField::Name),
      Some("short") => Some(EditField::Short),
      Some("description") => Some(EditField::Description),
      _ => None,
    };
    if let (Some(platform), Some(field)) = (platform, field) {
      let (ios, android) = match platform {
        "ios" => (true, false),
        "android" => (false, true),
        "both" => (true, true),
        _ => (false, false),
      };
      if (ios || android) && !value.is_empty() {
        edits.push(ChatEdit { ios, android, field, value, applied: false });
      }
    }
    rest = &body[end + CLOSE.len()..];
  }
  text.push_str(rest);
  (text.trim().to_owned(), edits)
}
