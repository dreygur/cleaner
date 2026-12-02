//! gpui-lens devtools, built only with `--features lens`: a pill in the
//! window opens the element picker and frame timings.

use gpui::{App, Edges, Entity, px};
use gpui_lens::{Agent, AgentConfig, Dock};

use crate::theme::FOOT_H;

/// Keeps the agent alive with the window; dropping it stops the server.
pub struct Lens {
    _agent: Agent,
    pub dock: Entity<Dock>,
}

pub fn start(cx: &mut App) -> Option<Lens> {
    let config = AgentConfig {
        app: "cleaner".into(),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        // Clear of the footer bar most screens draw.
        dock_insets: Edges {
            bottom: px(FOOT_H),
            ..Edges::default()
        },
        ..AgentConfig::default()
    };
    match Agent::start(cx, config) {
        Ok(agent) => {
            let dock = agent.dock(cx);
            Some(Lens {
                _agent: agent,
                dock,
            })
        }
        Err(e) => {
            eprintln!("[-] lens: {e}");
            None
        }
    }
}
