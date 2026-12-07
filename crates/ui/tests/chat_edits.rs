use appforge_ui::chat_edits::{parse_answer, EditField};

#[test]
fn an_edit_tag_becomes_an_edit_and_leaves_the_rest_of_the_text() {
  let (text, edits) = parse_answer("Sure, here it is.\n<appforge-edit platform=\"both\" field=\"name\">  Hexumi  </appforge-edit>\nAnything else?");
  assert_eq!(text, "Sure, here it is.\n\nAnything else?");
  assert_eq!(edits.len(), 1);
  assert!(edits[0].ios && edits[0].android);
  assert_eq!(edits[0].field, EditField::Name);
  assert_eq!(edits[0].value, "Hexumi");
  assert!(!edits[0].applied);
}

#[test]
fn several_edits_for_one_store_each_are_found() {
  let raw = "<appforge-edit platform=\"ios\" field=\"short\">Trace words</appforge-edit><appforge-edit platform=\"android\" field=\"short\">Trace words through a honeycomb</appforge-edit>";
  let (text, edits) = parse_answer(raw);
  assert!(text.is_empty());
  assert_eq!(edits.len(), 2);
  assert!(edits[0].ios && !edits[0].android);
  assert!(!edits[1].ios && edits[1].android);
}

#[test]
fn an_unknown_field_or_platform_is_dropped_and_never_shown_as_markup() {
  let (text, edits) = parse_answer(
    "A <appforge-edit platform=\"web\" field=\"name\">x</appforge-edit> B <appforge-edit platform=\"ios\" field=\"price\">9</appforge-edit> C",
  );
  assert!(edits.is_empty());
  assert_eq!(text, "A  B  C");
}

#[test]
fn an_unfinished_tag_is_cut_off_and_plain_text_is_untouched() {
  let (text, edits) = parse_answer("Start <appforge-edit platform=\"ios\" field=\"name\">Half");
  assert!(edits.is_empty());
  assert_eq!(text, "Start");
  assert_eq!(parse_answer("Just text.").0, "Just text.");
}
