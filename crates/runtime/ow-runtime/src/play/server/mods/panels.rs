//! Panels that the scripts of mods show players, and the line a script keeps before them.
//!
//! A panel is a `panel` of the mod's text, with other words where the script has put some. It
//! is shown as every list to choose from is, headed by the title of the mod, so that no mod can
//! pass for the game. As a player chooses, it is closed and `pressed(panel, button)` is called,
//! which may show it again or another.

use super::super::PlayServer;
use super::super::town::Panel;
use crate::ServerContext;
use ow_mods::LONGEST_PANEL_LINE;
use ow_port_net::PeerId;
use ow_port_script::ScriptValue;
use std::collections::BTreeMap;

/// The longest line a script keeps before a player, in characters.
const LONGEST_BOARD: usize = 120;

/// What a script has put in place of the words of its panels, by the number of the panel and
/// the part.
pub(super) type PanelWords = BTreeMap<(usize, String), String>;

/// Words as they are put on a panel: in one line, and not too long.
fn on_a_line(words: &str, most: usize) -> String {
    let words = words.replace(char::is_control, " ");
    words.trim().chars().take(most).collect()
}

impl PlayServer {
    fn panel_number(&self, index: usize, name: &str) -> Result<usize, String> {
        let panels = self.mods.loaded.get(index).map(|it| &it.it.panels);
        panels
            .and_then(|all| all.iter().position(|panel| panel.name == name))
            .ok_or_else(|| format!("the mod has no panel called {name:?}"))
    }

    /// Shows a player a panel of the mod `index`. Gives false while they have something else
    /// open or their hands full.
    pub(in crate::play::server) fn show_panel(
        &mut self,
        index: usize,
        peer: PeerId,
        name: &str,
    ) -> Result<bool, String> {
        let panel = self.panel_number(index, name)?;
        let Some(player) = self.players.get_mut(&peer) else {
            return Ok(false);
        };
        let is_free = matches!(player.panel, Panel::Closed | Panel::OfMod { .. })
            && Self::has_hands_free(player)
            && player.driving.is_none()
            && player.at_pier.is_none()
            && player.character.is_alive();
        if is_free {
            player.panel = Panel::OfMod { index, panel };
        }
        Ok(is_free)
    }

    /// Closes a panel of the mod `index`, if the player has one open.
    pub(in crate::play::server) fn close_panel(&mut self, index: usize, peer: PeerId) {
        if let Some(player) = self.players.get_mut(&peer)
            && matches!(player.panel, Panel::OfMod { index: of, .. } if of == index)
        {
            player.panel = Panel::Closed;
        }
    }

    /// Puts other words on a part of a panel, for the player the script knows as `who`.
    pub(in crate::play::server) fn set_words(
        &mut self,
        (index, who): (usize, u64),
        (name, part, words): (&str, &str, &str),
    ) -> Result<(), String> {
        let number = self.panel_number(index, name)?;
        let gone = || "the mod is not here".to_owned();
        let loaded = self.mods.loaded.get_mut(index).ok_or_else(gone)?;
        let panel = loaded.it.panels.get(number);
        if !panel.is_some_and(|panel| panel.has_part(part)) {
            return Err(format!(
                "the panel {name:?} has title, text, text-2 and its buttons, not {part:?}"
            ));
        }
        let all = (loaded.words_for(who)).ok_or("the mod remembers too many players already")?;
        let words = on_a_line(words, LONGEST_PANEL_LINE);
        all.insert((number, part.to_owned()), words);
        Ok(())
    }

    /// Keeps a line before a player, or takes it away if it is empty.
    pub(in crate::play::server) fn show_board(&mut self, index: usize, peer: PeerId, words: &str) {
        let words = on_a_line(words, LONGEST_BOARD);
        if !words.is_empty() {
            self.mods.boards.insert(peer, (index, words));
        } else if self.mods.boards.get(&peer).is_some_and(|it| it.0 == index) {
            self.mods.boards.remove(&peer);
        }
    }

    /// The line a mod keeps before a player, with the title of the mod first.
    pub(in crate::play::server) fn board_for(&self, peer: PeerId) -> Option<(String, String)> {
        let (index, words) = self.mods.boards.get(&peer)?;
        let loaded = self.mods.loaded.get(*index).filter(|it| !it.stopped)?;
        Some((loaded.it.title.clone(), words.clone()))
    }

    /// The lines of a panel as a player reads them, and the names of its buttons.
    fn panel_of_mod(
        &self,
        peer: PeerId,
        (index, number): (usize, usize),
    ) -> Option<(Vec<String>, Vec<String>)> {
        let loaded = self.mods.loaded.get(index)?;
        let panel = loaded.it.panels.get(number)?;
        let who = self.mods.known_as.get(&peer);
        let words = who.and_then(|who| loaded.words.get(who));
        let instead = |part: &str| words?.get(&(number, part.to_owned())).cloned();
        let (title, texts, buttons) = panel.read(instead);
        let heading = if title == loaded.it.title || title.is_empty() {
            loaded.it.title.clone()
        } else {
            format!("{}: {title}", loaded.it.title)
        };
        let mut lines = vec![heading];
        lines.extend(texts);
        let mut names = Vec::new();
        for (at, (name, words)) in buttons.into_iter().enumerate() {
            lines.push(format!("{} {words}", at + 1));
            names.push(name);
        }
        lines.push("0 Close".to_owned());
        Some((lines, names))
    }

    /// What a player reads of an open panel of a mod.
    pub(in crate::play::server) fn mod_panel_lines(
        &self,
        peer: PeerId,
        of: (usize, usize),
    ) -> Vec<String> {
        self.panel_of_mod(peer, of)
            .map(|(lines, _)| lines)
            .unwrap_or_default()
    }

    /// Acts on a line chosen on a panel of a mod, counted from 0.
    pub(in crate::play::server) fn choose_on_mod_panel(
        &mut self,
        peer: PeerId,
        (index, panel): (usize, usize),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let buttons = self.panel_of_mod(peer, (index, panel));
        let button = buttons.and_then(|(_, names)| names.get(line).cloned());
        let name = (self.mods.loaded.get(index))
            .and_then(|loaded| loaded.it.panels.get(panel))
            .map(|panel| panel.name.clone());
        let (Some(button), Some(name)) = (button, name) else {
            return;
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
        }
        let pressed = [name, button].map(ScriptValue::Text);
        self.call_mod(index, "pressed", &pressed, peer, context);
    }

    /// Whether an open panel of a mod still has a script that answers.
    pub(in crate::play::server) fn answers_on_panel(&self, index: usize) -> bool {
        (self.mods.loaded.get(index)).is_some_and(|loaded| !loaded.stopped)
    }
}
