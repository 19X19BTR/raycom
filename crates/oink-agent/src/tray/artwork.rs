//! The 16×16 pointer, tail and badge paths used by the designer tray artwork.
use super::{TrayLook, TrayState};

#[derive(Clone, Copy, Debug)]
pub enum TrayPaint {
    MacTemplate,
    Windows { dark: bool, accent: [u8; 3] },
}

pub fn svg(look: TrayLook, paint: TrayPaint) -> String {
    // Raycom 标记：三个互联节点（与 App 图标同源）。
    let (mark, badge) = match paint {
        TrayPaint::MacTemplate => ("#000000".to_string(), "#000000".to_string()),
        TrayPaint::Windows { dark, accent: [r, g, b] } => {
            let accent = format!("#{r:02X}{g:02X}{b:02X}");
            let badge = if matches!(look.state, TrayState::Paused | TrayState::ScreenOff) {
                "#F04452".to_string()
            } else {
                accent.clone()
            };
            let ink = if dark { "#F2F3F5" } else { "#1B1E28" };
            (format!("{ink}|{accent}"), badge)
        }
    };
    let (ink, accent) = match mark.split_once('|') {
        Some((i, a)) => (i.to_string(), a.to_string()),
        None => (mark.clone(), mark),
    };
    let r_node = 2.1;
    let nodes = [(8.0, 3.4), (3.4, 12.2), (12.6, 12.2)];
    let mut body = String::new();
    for (i, (x1, y1)) in nodes.iter().enumerate() {
        for (x2, y2) in nodes.iter().skip(i + 1) {
            body.push_str(&format!(
                r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{accent}" stroke-width="1.3" stroke-linecap="round"/>"#
            ));
        }
    }
    for (x, y) in nodes {
        if look.solid {
            body.push_str(&format!(
                r#"<circle cx="{x}" cy="{y}" r="{r_node}" fill="{accent}"/>"#
            ));
        } else {
            body.push_str(&format!(
                r#"<circle cx="{x}" cy="{y}" r="{r_node}" fill="none" stroke="{accent}" stroke-width="1.3"/>"#
            ));
        }
    }
    let badge_mark = match look.state {
        TrayState::Paused => r##"<g fill="#fff"><rect x="11.2" y="1.6" width="1.1" height="3.4" rx=".4"/><rect x="13.1" y="1.6" width="1.1" height="3.4" rx=".4"/></g>"##,
        TrayState::ScreenOff => r##"<g fill="none" stroke="#fff" stroke-width="1.1" stroke-linecap="round"><circle cx="12.6" cy="3.4" r="2.4"/><path d="M10.9 1.7l3.4 3.4"/></g>"##,
        TrayState::Locked => r##"<g fill="#fff"><path d="M10.9 4.2V3.1a1.7 1.7 0 0 1 3.4 0v1.1" fill="none" stroke="#fff" stroke-width="1.2" stroke-linecap="round"/><rect x="10.5" y="4" width="4.2" height="3.2" rx=".8"/></g>"##,
        TrayState::Game => r##"<g fill="#fff"><rect x="10.4" y="1.8" width="4.4" height="3.2" rx="1.6"/></g>"##,
        TrayState::Default | TrayState::Cursor => "",
    };
    let content = if badge_mark.is_empty() {
        body
    } else {
        format!(
            r##"<defs><mask id="knock" maskUnits="userSpaceOnUse" x="0" y="0" width="16" height="16"><rect width="16" height="16" fill="#fff"/><circle cx="12.6" cy="3.4" r="3.9" fill="#000"/></mask><mask id="badge" maskUnits="userSpaceOnUse" x="0" y="0" width="16" height="16">{badge_mark}</mask></defs><g mask="url(#knock)">{body}</g><rect width="16" height="16" fill="{badge}" mask="url(#badge)"/>"##
        )
    };
    let _ = ink;
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">{content}</svg>"#)
}

