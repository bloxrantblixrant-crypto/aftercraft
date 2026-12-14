//! Virtual mouse: a scriptable input layer that injects pointer events into egui.
//! Lets scripts, tests and automation drive the real UI.
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Move(Pos2),
    Down(Pos2),
    Up(Pos2),
    Click(Pos2),
}

#[derive(Default)]
pub struct VirtualMouse {
    queue: VecDeque<Action>,
    pending_up: Option<Pos2>,
}

impl VirtualMouse {
    pub fn push(&mut self, a: Action) {
        self.queue.push_back(a);
    }
    pub fn is_busy(&self) -> bool {
        !self.queue.is_empty() || self.pending_up.is_some()
    }

    /// Call once per frame; emits at most one logical action.
    pub fn inject(&mut self, input: &mut RawInput) {
        let btn = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        if let Some(p) = self.pending_up.take() {
            input.events.push(btn(p, false));
            return;
        }
        match self.queue.pop_front() {
            Some(Action::Move(p)) => input.events.push(Event::PointerMoved(p)),
            Some(Action::Down(p)) => input.events.push(btn(p, true)),
            Some(Action::Up(p)) => input.events.push(btn(p, false)),
            Some(Action::Click(p)) => {
                input.events.push(Event::PointerMoved(p));
                input.events.push(btn(p, true));
                self.pending_up = Some(p);
            }
            None => {}
        }
    }
}
