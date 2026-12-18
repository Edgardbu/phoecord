use gpui::{
    App, Application, Bounds, Context, Render, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};
use phoecord_core::Val;
use phoecord_plugins::user_voice_show::Voice;
use serde_json::json;

struct Preview {
    voice: Voice,
    next_channel: usize,
    opened_channel: Option<String>,
}

struct ChannelName(String);

impl Render for ChannelName {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .px_3()
            .py_2()
            .bg(rgb(0x131b24))
            .text_color(rgb(0xeef4fa))
            .child(self.0.clone())
    }
}

impl Preview {
    fn new() -> Self {
        let voice = Voice::default();
        voice.observe(
            "GUILD_CREATE",
            &Val::from_json(json!({
                "id": "3", "name": "Demo",
                "channels": [
                    { "id": "5", "name": "Studio", "type": 2 },
                    { "id": "6", "name": "Lounge", "type": 2 }
                ],
                "voice_states": [{ "user_id": "7", "channel_id": "5" }]
            })),
        );
        Self {
            voice,
            next_channel: 0,
            opened_channel: None,
        }
    }

    fn cycle_voice(&mut self) {
        let channels = [Some("6"), None, Some("5")];
        self.voice.observe(
            "VOICE_STATE_UPDATE",
            &Val::from_json(json!({
                "guild_id": "3", "user_id": "7", "channel_id": channels[self.next_channel]
            })),
        );
        self.next_channel = (self.next_channel + 1) % channels.len();
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .bg(rgb(0x1e2935))
            .text_color(rgb(0xeef4fa));
        if let Some(channel) = &self.opened_channel {
            return panel.child(div().text_xl().child(channel.clone())).child(
                div()
                    .id("back")
                    .debug_selector(|| "back".into())
                    .cursor_pointer()
                    .child("Back to members")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.opened_channel = None;
                        cx.notify();
                    })),
            );
        }

        panel = panel.child(div().text_xl().child("Members"));
        for (id, name) in [(7u64, "Maya"), (8u64, "Eli")] {
            let mut row = div().flex().items_center().gap_2().child(name);
            if let Some((badge, location)) = self.voice.badge_of(id).zip(self.voice.location_of(id))
            {
                let label = location.label;
                row = row.child(
                    div()
                        .id(("voice-indicator", id))
                        .debug_selector(|| name.into())
                        .cursor_pointer()
                        .rounded_md()
                        .px_2()
                        .text_color(rgb(badge.color))
                        .hover(|button| button.bg(rgb(0x334455)))
                        .child(badge.glyph)
                        .tooltip(move |_, cx| cx.new(|_| ChannelName(label.clone())).into())
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if let Some(location) = view.voice.location_of(id)
                                && location.channel_url.is_some()
                            {
                                view.opened_channel = Some(location.label);
                                cx.notify();
                            }
                        })),
                );
            }
            panel = panel.child(row);
        }
        panel.child(
            div()
                .id("cycle")
                .debug_selector(|| "cycle".into())
                .mt_2()
                .cursor_pointer()
                .text_color(rgb(0xa9cef6))
                .child("Simulate Maya moving or leaving")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.cycle_voice();
                    cx.notify();
                })),
        )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(470.), px(280.)), cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("PhoeCord Voice Indicator Preview".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Preview::new()),
        )
        .expect("Open voice indicator preview");
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let bounds = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(bounds.center(), Modifiers::default());
    }

    #[test]
    fn member_badge_navigates_and_disappears_when_the_member_leaves() {
        let mut cx = TestAppContext::single();
        let (view, cx) = cx.add_window_view(|_, _| Preview::new());
        assert!(cx.debug_bounds("Eli").is_none());
        let last_badge_position = cx.debug_bounds("Maya").unwrap().center();
        for destination in ["Demo / #Studio", "Demo / #Lounge"] {
            click(cx, "Maya");
            assert_eq!(
                view.read_with(cx, |view, _| view.opened_channel.clone())
                    .as_deref(),
                Some(destination),
            );
            click(cx, "back");
            click(cx, "cycle");
        }
        assert!(view.read_with(cx, |view, _| view.voice.badge_of(7).is_none()));
        cx.simulate_click(last_badge_position, Modifiers::default());
        assert!(view.read_with(cx, |view, _| view.opened_channel.is_none()));
        click(cx, "cycle");
        click(cx, "Maya");
        assert_eq!(
            view.read_with(cx, |view, _| view.opened_channel.clone())
                .as_deref(),
            Some("Demo / #Studio"),
        );
    }
}
