use std::collections::HashSet;

/// Detects a configured multi-control shortcut from normalized control names.
///
/// A shortcut fires once when every required control is down. It cannot fire
/// again until at least one required control is released.
#[derive(Debug, Clone)]
pub struct ShortcutDetector {
    required_controls: Vec<String>,
    is_active: bool,
}

impl ShortcutDetector {
    pub fn new(required_controls: Vec<String>) -> anyhow::Result<Self> {
        anyhow::ensure!(
            (2..=8).contains(&required_controls.len()),
            "shortcut must contain between 2 and 8 controls"
        );

        let normalized: Vec<String> = required_controls
            .into_iter()
            .map(|control| control.trim().to_ascii_lowercase())
            .collect();

        anyhow::ensure!(
            normalized.iter().all(|control| !control.is_empty()),
            "shortcut controls cannot be empty"
        );

        let unique: HashSet<&str> = normalized.iter().map(String::as_str).collect();
        anyhow::ensure!(
            unique.len() == normalized.len(),
            "shortcut controls must be unique"
        );

        Ok(Self {
            required_controls: normalized,
            is_active: false,
        })
    }

    /// Returns true only on the transition into the fully-pressed chord.
    pub fn update<'a, I>(&mut self, pressed_controls: I) -> bool
    where
        I: IntoIterator<Item = &'a str>,
    {
        let pressed: HashSet<&str> = pressed_controls.into_iter().collect();
        let chord_is_down = self
            .required_controls
            .iter()
            .all(|control| pressed.contains(control.as_str()));

        let triggered = chord_is_down && !self.is_active;
        self.is_active = chord_is_down;
        triggered
    }

    pub fn reset(&mut self) {
        self.is_active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detector() -> ShortcutDetector {
        ShortcutDetector::new(vec!["back".into(), "start".into()]).unwrap()
    }

    #[test]
    fn triggers_when_controls_are_pressed_in_either_order() {
        let mut shortcut = detector();
        assert!(!shortcut.update(["back"]));
        assert!(shortcut.update(["back", "start"]));
    }

    #[test]
    fn triggers_when_both_controls_arrive_in_one_sample() {
        let mut shortcut = detector();
        assert!(shortcut.update(["start", "back"]));
    }

    #[test]
    fn does_not_repeat_while_chord_remains_held() {
        let mut shortcut = detector();
        assert!(shortcut.update(["back", "start"]));
        assert!(!shortcut.update(["back", "start"]));
        assert!(!shortcut.update(["back", "start", "a"]));
    }

    #[test]
    fn rearms_after_any_required_control_is_released() {
        let mut shortcut = detector();
        assert!(shortcut.update(["back", "start"]));
        assert!(!shortcut.update(["back"]));
        assert!(shortcut.update(["back", "start"]));
    }

    #[test]
    fn unrelated_controls_do_not_trigger_shortcut() {
        let mut shortcut = detector();
        assert!(!shortcut.update(["a", "b", "x", "y"]));
    }

    #[test]
    fn supports_three_control_shortcuts() {
        let mut shortcut = ShortcutDetector::new(vec![
            "back".into(),
            "start".into(),
            "guide".into(),
        ])
        .unwrap();

        assert!(!shortcut.update(["back", "start"]));
        assert!(shortcut.update(["back", "start", "guide"]));
    }

    #[test]
    fn rejects_invalid_control_lists() {
        assert!(ShortcutDetector::new(vec!["back".into()]).is_err());
        assert!(ShortcutDetector::new(vec!["back".into(), "back".into()]).is_err());
        assert!(ShortcutDetector::new(vec!["back".into(), " ".into()]).is_err());
    }
}
