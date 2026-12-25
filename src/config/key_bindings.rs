use crate::{
	config::{
		ConfigError,
		utils::{get_input, get_optional_string},
	},
	git::Config,
};

fn map_single_ascii_to_lower(s: &str) -> String {
	if s.is_ascii() && s.len() == 1 {
		s.to_lowercase()
	}
	else {
		String::from(s)
	}
}

/// Read a key binding from the documented configuration key, falling back to a legacy key name.
fn get_input_with_legacy_name(
	config: Option<&Config>,
	name: &str,
	legacy_name: &str,
	default: &str,
) -> Result<Vec<String>, ConfigError> {
	if get_optional_string(config, name)?.is_some() {
		get_input(config, name, default)
	}
	else {
		get_input(config, legacy_name, default)
	}
}

/// Represents the key binding configuration options.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub(crate) struct KeyBindings {
	/// Key bindings for aborting.
	pub(crate) abort: Vec<String>,
	/// Key bindings for the break action.
	pub(crate) action_break: Vec<String>,
	/// Key bindings for the drop action.
	pub(crate) action_drop: Vec<String>,
	/// Key bindings for the edit action.
	pub(crate) action_edit: Vec<String>,
	/// Key bindings for the fixup action.
	pub(crate) action_fixup: Vec<String>,
	/// Key bindings for the pick action.
	pub(crate) action_pick: Vec<String>,
	/// Key bindings for the reword action.
	pub(crate) action_reword: Vec<String>,
	/// Key bindings for the squash action.
	pub(crate) action_squash: Vec<String>,
	/// Key bindings for negative confirmation.
	pub(crate) confirm_no: Vec<String>,
	/// Key bindings for positive confirmation.
	pub(crate) confirm_yes: Vec<String>,
	/// Key bindings for editing.
	pub(crate) edit: Vec<String>,
	/// Key bindings for forcing a abort.
	pub(crate) force_abort: Vec<String>,
	/// Key bindings for forcing a rebase.
	pub(crate) force_rebase: Vec<String>,
	/// Key bindings for showing help.
	pub(crate) help: Vec<String>,
	/// Key bindings for inserting a line.
	pub(crate) insert_line: Vec<String>,
	/// Key bindings for duplicating a line.
	pub(crate) duplicate_line: Vec<String>,

	/// Key bindings for moving down.
	pub(crate) move_down: Vec<String>,
	/// Key bindings for moving to the end.
	pub(crate) move_end: Vec<String>,
	/// Key bindings for moving to the start.
	pub(crate) move_home: Vec<String>,
	/// Key bindings for moving to the left.
	pub(crate) move_left: Vec<String>,
	/// Key bindings for moving to the right.
	pub(crate) move_right: Vec<String>,
	/// Key bindings for moving up.
	pub(crate) move_up: Vec<String>,
	/// Key bindings for moving down a step.
	pub(crate) move_down_step: Vec<String>,
	/// Key bindings for moving up a step.
	pub(crate) move_up_step: Vec<String>,
	/// Key bindings for moving the selection down.
	pub(crate) move_selection_down: Vec<String>,
	/// Key bindings for moving the selection up.
	pub(crate) move_selection_up: Vec<String>,

	/// Key bindings for scrolling down.
	pub(crate) scroll_down: Vec<String>,
	/// Key bindings for scrolling to the end.
	pub(crate) scroll_end: Vec<String>,
	/// Key bindings for scrolling to the start.
	pub(crate) scroll_home: Vec<String>,
	/// Key bindings for scrolling to the left.
	pub(crate) scroll_left: Vec<String>,
	/// Key bindings for scrolling to the right.
	pub(crate) scroll_right: Vec<String>,
	/// Key bindings for scrolling up.
	pub(crate) scroll_up: Vec<String>,
	/// Key bindings for scrolling down a step.
	pub(crate) scroll_step_down: Vec<String>,
	/// Key bindings for scrolling up a step.
	pub(crate) scroll_step_up: Vec<String>,

	/// Key bindings for opening the external editor.
	pub(crate) open_in_external_editor: Vec<String>,
	/// Key bindings for rebasing.
	pub(crate) rebase: Vec<String>,
	/// Key bindings for redoing a change.
	pub(crate) redo: Vec<String>,
	/// Key bindings for removing a line.
	pub(crate) remove_line: Vec<String>,
	/// Key bindings for starting search.
	pub(crate) search_start: Vec<String>,
	/// Key bindings for next search match.
	pub(crate) search_next: Vec<String>,
	/// Key bindings for previous search match.
	pub(crate) search_previous: Vec<String>,
	/// Key bindings for showing a commit.
	pub(crate) show_commit: Vec<String>,
	/// Key bindings for showing a diff.
	pub(crate) show_diff: Vec<String>,
	/// Key bindings for toggling visual mode.
	pub(crate) toggle_visual_mode: Vec<String>,
	/// Key bindings for undoing a change.
	pub(crate) undo: Vec<String>,
	/// Key bindings for the fixup specific action to toggle the c option.
	pub(crate) fixup_keep_message_with_editor: Vec<String>,
	/// Key bindings for the fixup specific action to toggle the c option.
	pub(crate) fixup_keep_message: Vec<String>,
}

impl KeyBindings {
	pub(super) fn new_with_config(git_config: Option<&Config>) -> Result<Self, ConfigError> {
		let confirm_no = get_input(git_config, "interactive-rebase-tool.inputConfirmNo", "n")?
			.iter()
			.map(|s| map_single_ascii_to_lower(s))
			.collect();
		let confirm_yes = get_input(git_config, "interactive-rebase-tool.inputConfirmYes", "y")?
			.iter()
			.map(|s| map_single_ascii_to_lower(s))
			.collect();
		Ok(Self {
			abort: get_input(git_config, "interactive-rebase-tool.inputAbort", "q")?,
			action_break: get_input(git_config, "interactive-rebase-tool.inputActionBreak", "b")?,
			action_drop: get_input(git_config, "interactive-rebase-tool.inputActionDrop", "d")?,
			action_edit: get_input(git_config, "interactive-rebase-tool.inputActionEdit", "e")?,
			action_fixup: get_input(git_config, "interactive-rebase-tool.inputActionFixup", "f")?,
			action_pick: get_input(git_config, "interactive-rebase-tool.inputActionPick", "p")?,
			action_reword: get_input(git_config, "interactive-rebase-tool.inputActionReword", "r")?,
			action_squash: get_input(git_config, "interactive-rebase-tool.inputActionSquash", "s")?,
			confirm_no,
			confirm_yes,
			edit: get_input(git_config, "interactive-rebase-tool.inputEdit", "E")?,
			force_abort: get_input(git_config, "interactive-rebase-tool.inputForceAbort", "Q")?,
			force_rebase: get_input(git_config, "interactive-rebase-tool.inputForceRebase", "W")?,
			help: get_input(git_config, "interactive-rebase-tool.inputHelp", "?")?,
			insert_line: get_input_with_legacy_name(
				git_config,
				"interactive-rebase-tool.inputInsertLine",
				"interactive-rebase-tool.insertLine",
				"I",
			)?,
			duplicate_line: get_input(git_config, "interactive-rebase-tool.inputDuplicateLine", "control+d")?,
			move_down: get_input(git_config, "interactive-rebase-tool.inputMoveDown", "Down")?,
			move_end: get_input(git_config, "interactive-rebase-tool.inputMoveEnd", "End")?,
			move_home: get_input(git_config, "interactive-rebase-tool.inputMoveHome", "Home")?,
			move_left: get_input(git_config, "interactive-rebase-tool.inputMoveLeft", "Left")?,
			move_right: get_input(git_config, "interactive-rebase-tool.inputMoveRight", "Right")?,
			move_down_step: get_input(git_config, "interactive-rebase-tool.inputMoveStepDown", "PageDown")?,
			move_up_step: get_input(git_config, "interactive-rebase-tool.inputMoveStepUp", "PageUp")?,
			move_up: get_input(git_config, "interactive-rebase-tool.inputMoveUp", "Up")?,
			move_selection_down: get_input(git_config, "interactive-rebase-tool.inputMoveSelectionDown", "j")?,
			move_selection_up: get_input(git_config, "interactive-rebase-tool.inputMoveSelectionUp", "k")?,
			scroll_down: get_input(git_config, "interactive-rebase-tool.inputScrollDown", "Down")?,
			scroll_end: get_input(git_config, "interactive-rebase-tool.inputScrollEnd", "End")?,
			scroll_home: get_input(git_config, "interactive-rebase-tool.inputScrollHome", "Home")?,
			scroll_left: get_input(git_config, "interactive-rebase-tool.inputScrollLeft", "Left")?,
			scroll_right: get_input(git_config, "interactive-rebase-tool.inputScrollRight", "Right")?,
			scroll_up: get_input(git_config, "interactive-rebase-tool.inputScrollUp", "Up")?,
			scroll_step_down: get_input(git_config, "interactive-rebase-tool.inputScrollStepDown", "PageDown")?,
			scroll_step_up: get_input(git_config, "interactive-rebase-tool.inputScrollStepUp", "PageUp")?,
			open_in_external_editor: get_input(git_config, "interactive-rebase-tool.inputOpenInExternalEditor", "!")?,
			rebase: get_input(git_config, "interactive-rebase-tool.inputRebase", "w")?,
			redo: get_input(git_config, "interactive-rebase-tool.inputRedo", "control+y")?,
			remove_line: get_input_with_legacy_name(
				git_config,
				"interactive-rebase-tool.inputRemoveLine",
				"interactive-rebase-tool.removeLine",
				"delete",
			)?,
			search_start: get_input(git_config, "interactive-rebase-tool.searchStart", "/")?,
			search_next: get_input(git_config, "interactive-rebase-tool.searchNext", "n")?,
			search_previous: get_input(git_config, "interactive-rebase-tool.searchPrevious", "N")?,
			show_commit: get_input(git_config, "interactive-rebase-tool.inputShowCommit", "c")?,
			show_diff: get_input(git_config, "interactive-rebase-tool.inputShowDiff", "d")?,
			toggle_visual_mode: get_input(git_config, "interactive-rebase-tool.inputToggleVisualMode", "v")?,
			undo: get_input(git_config, "interactive-rebase-tool.inputUndo", "control+z")?,
			fixup_keep_message_with_editor: get_input(
				git_config,
				"interactive-rebase-tool.fixupKeepMessageWithEditor",
				"U",
			)?,
			fixup_keep_message: get_input(git_config, "interactive-rebase-tool.fixupKeepMessage", "u")?,
		})
	}
}

impl TryFrom<&Config> for KeyBindings {
	type Error = ConfigError;

	fn try_from(config: &Config) -> Result<Self, Self::Error> {
		Self::new_with_config(Some(config))
	}
}

#[cfg(test)]
mod tests {
	use claims::assert_ok;

	use super::*;
	use crate::test_helpers::with_git_config;

	macro_rules! config_test {
		($key:ident, $config_name:literal, $default:literal) => {
			let config = KeyBindings::new_with_config(None).unwrap();
			let value = config.$key[0].as_str();
			assert_eq!(
				value,
				String::from($default),
				"Default value for key binding '{}' was expected to be '{}' but '{}' was found",
				stringify!($key),
				$default,
				value
			);

			let config_value = format!("{} = \"f255\"", $config_name);
			with_git_config(
				&["[interactive-rebase-tool]", config_value.as_str()],
				|git_config| {
					let config = KeyBindings::new_with_config(Some(&git_config)).unwrap();
					assert_eq!(
						config.$key[0].as_str(),
						"F255",
						"Value for key binding '{}' was expected to be changed but was not",
						stringify!($key)
					);
				},
			);
		};
	}

	#[test]
	fn try_from_git_config() {
		with_git_config(&[], |git_config| {
			assert_ok!(KeyBindings::try_from(&git_config));
		});
	}

	#[test]
	fn try_from_git_config_error() {
		with_git_config(&["[interactive-rebase-tool]", "inputAbort = invalid"], |git_config| {
			_ = KeyBindings::try_from(&git_config).unwrap_err();
		});
	}

	#[test]
	fn key_bindings() {
		config_test!(abort, "inputAbort", "q");
		config_test!(action_break, "inputActionBreak", "b");
		config_test!(action_drop, "inputActionDrop", "d");
		config_test!(action_edit, "inputActionEdit", "e");
		config_test!(action_fixup, "inputActionFixup", "f");
		config_test!(action_pick, "inputActionPick", "p");
		config_test!(action_reword, "inputActionReword", "r");
		config_test!(action_squash, "inputActionSquash", "s");
		config_test!(confirm_no, "inputConfirmNo", "n");
		config_test!(confirm_yes, "inputConfirmYes", "y");
		config_test!(edit, "inputEdit", "E");
		config_test!(force_abort, "inputForceAbort", "Q");
		config_test!(force_rebase, "inputForceRebase", "W");
		config_test!(help, "inputHelp", "?");
		config_test!(insert_line, "inputInsertLine", "I");
		config_test!(duplicate_line, "inputDuplicateLine", "Controld");
		config_test!(move_down, "inputMoveDown", "Down");
		config_test!(move_end, "inputMoveEnd", "End");
		config_test!(move_home, "inputMoveHome", "Home");
		config_test!(move_left, "inputMoveLeft", "Left");
		config_test!(move_right, "inputMoveRight", "Right");
		config_test!(move_up, "inputMoveUp", "Up");
		config_test!(move_down_step, "inputMoveStepDown", "PageDown");
		config_test!(move_up_step, "inputMoveStepUp", "PageUp");
		config_test!(move_selection_down, "inputMoveSelectionDown", "j");
		config_test!(move_selection_up, "inputMoveSelectionUp", "k");
		config_test!(scroll_down, "inputScrollDown", "Down");
		config_test!(scroll_end, "inputScrollEnd", "End");
		config_test!(scroll_home, "inputScrollHome", "Home");
		config_test!(scroll_left, "inputScrollLeft", "Left");
		config_test!(scroll_right, "inputScrollRight", "Right");
		config_test!(scroll_up, "inputScrollUp", "Up");
		config_test!(scroll_step_down, "inputScrollStepDown", "PageDown");
		config_test!(scroll_step_up, "inputScrollStepUp", "PageUp");
		config_test!(open_in_external_editor, "inputOpenInExternalEditor", "!");
		config_test!(rebase, "inputRebase", "w");
		config_test!(redo, "inputRedo", "Controly");
		config_test!(remove_line, "inputRemoveLine", "Delete");
		config_test!(search_start, "searchStart", "/");
		config_test!(search_next, "searchNext", "n");
		config_test!(search_previous, "searchPrevious", "N");
		config_test!(show_commit, "inputShowCommit", "c");
		config_test!(show_diff, "inputShowDiff", "d");
		config_test!(toggle_visual_mode, "inputToggleVisualMode", "v");
		config_test!(undo, "inputUndo", "Controlz");
		config_test!(fixup_keep_message_with_editor, "fixupKeepMessageWithEditor", "U");
		config_test!(fixup_keep_message, "fixupKeepMessage", "u");
	}

	#[test]
	fn legacy_remove_line_and_insert_line_key_bindings() {
		with_git_config(
			&[
				"[interactive-rebase-tool]",
				"insertLine = \"f255\"",
				"removeLine = \"f254\"",
			],
			|git_config| {
				let config = KeyBindings::new_with_config(Some(&git_config)).unwrap();
				assert_eq!(config.insert_line[0].as_str(), "F255");
				assert_eq!(config.remove_line[0].as_str(), "F254");
			},
		);
	}

	#[test]
	fn documented_remove_line_and_insert_line_key_bindings_take_precedence() {
		with_git_config(
			&[
				"[interactive-rebase-tool]",
				"inputInsertLine = \"f255\"",
				"insertLine = \"f254\"",
				"inputRemoveLine = \"f253\"",
				"removeLine = \"f252\"",
			],
			|git_config| {
				let config = KeyBindings::new_with_config(Some(&git_config)).unwrap();
				assert_eq!(config.insert_line[0].as_str(), "F255");
				assert_eq!(config.remove_line[0].as_str(), "F253");
			},
		);
	}
}
