use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    pending: bool,
    permissions_granted: bool,
    active_tab_position: Option<usize>,
    is_fullscreen: Option<bool>,
    panes: Option<PaneManifest>,
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
        ]);
        subscribe(&[
            EventType::TabUpdate,
            EventType::PaneUpdate,
            EventType::PermissionRequestResult,
        ]);
    }

    fn pipe(&mut self, _pipe_message: PipeMessage) -> bool {
        self.pending = true;
        self.try_act();
        false
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(_) => {
                self.permissions_granted = true;
            }
            Event::TabUpdate(tabs) => {
                if let Some(tab) = get_focused_tab(&tabs) {
                    self.active_tab_position = Some(tab.position);
                    self.is_fullscreen = Some(tab.is_fullscreen_active);
                }
            }
            Event::PaneUpdate(panes) => {
                self.panes = Some(panes);
            }
            _ => {}
        }
        self.try_act();
        false
    }
}

impl State {
    fn try_act(&mut self) {
        if !self.pending || !self.permissions_granted {
            return;
        }
        let (Some(is_fullscreen), Some(tab_pos), Some(panes)) =
            (self.is_fullscreen, self.active_tab_position, self.panes.as_ref())
        else {
            return;
        };
        if !is_fullscreen {
            self.pending = false;
            return;
        }
        // Use toggle_pane_id_fullscreen on the focused tiled pane to bypass the
        // "no-op when floating panes are visible" guard in Zellij's
        // toggle_active_pane_fullscreen — relevant when this plugin itself was
        // launched as a (visible) floating pane.
        let Some(pane_id) = focused_tiled_pane_id(panes, tab_pos) else {
            return;
        };
        toggle_pane_id_fullscreen(pane_id);
        // Optimistically clear our cached fullscreen flag: TogglePaneIdFullscreen
        // does not trigger a TabUpdate broadcast (unlike ToggleActiveTerminalFullscreen),
        // so without this we'd see stale `is_fullscreen=true` on the next press
        // and re-toggle back into fullscreen.
        self.is_fullscreen = Some(false);
        self.pending = false;
    }
}

fn focused_tiled_pane_id(panes: &PaneManifest, tab_position: usize) -> Option<PaneId> {
    let pane = panes
        .panes
        .get(&tab_position)?
        .iter()
        .find(|p| p.is_focused && !p.is_floating && !p.is_suppressed)?;
    Some(if pane.is_plugin {
        PaneId::Plugin(pane.id)
    } else {
        PaneId::Terminal(pane.id)
    })
}
