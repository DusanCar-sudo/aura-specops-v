//! Pending composer input belongs to a single conversation, even in the background.
use crate::{
    api::Message,
    attach::{self, Attachment},
};
use std::{collections::VecDeque, sync::Mutex};
use tokio::sync::Notify;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Queued,
    Steer,
    Paused,
}

struct Pending {
    id: u64,
    draft: String,
    files: Vec<Attachment>,
    delivery: Delivery,
}

#[derive(Default)]
struct State {
    items: VecDeque<Pending>,
    next: u64,
    closed: bool,
}

#[derive(Default)]
pub struct Inbox {
    state: Mutex<State>,
    wake: Notify,
}

impl Inbox {
    pub fn submit(&self, draft: &mut String, files: &mut Vec<Attachment>, steer: bool) -> bool {
        let mut state = self.state.lock().unwrap();
        if state.closed || (draft.trim().is_empty() && files.is_empty()) {
            return false;
        }
        state.next += 1;
        let id = state.next;
        state.items.push_back(Pending {
            id,
            draft: std::mem::take(draft),
            files: std::mem::take(files),
            delivery: if steer {
                Delivery::Steer
            } else {
                Delivery::Queued
            },
        });
        if steer {
            self.wake.notify_one();
        }
        true
    }

    pub fn preview(&self) -> Vec<(u64, String, Delivery)> {
        self.state
            .lock()
            .unwrap()
            .items
            .iter()
            .map(|p| {
                let label = if p.draft.trim().is_empty() {
                    attach::title_for(&p.files)
                } else {
                    p.draft
                        .trim()
                        .lines()
                        .next()
                        .unwrap()
                        .chars()
                        .take(100)
                        .collect()
                };
                (p.id, label, p.delivery)
            })
            .collect()
    }

    pub fn steer(&self, id: u64) {
        if let Some(p) = self
            .state
            .lock()
            .unwrap()
            .items
            .iter_mut()
            .find(|p| p.id == id)
        {
            p.delivery = Delivery::Steer;
            self.wake.notify_one();
        }
    }

    pub fn remove(&self, id: u64) -> Option<(String, Vec<Attachment>)> {
        let mut state = self.state.lock().unwrap();
        let index = state.items.iter().position(|p| p.id == id)?;
        state.items.remove(index).map(|p| (p.draft, p.files))
    }

    pub fn is_empty(&self) -> bool {
        self.state.lock().unwrap().items.is_empty()
    }

    pub fn pause(&self) {
        let mut state = self.state.lock().unwrap();
        state.closed = true;
        for item in &mut state.items {
            item.delivery = Delivery::Paused;
        }
    }

    pub fn resume(&self) {
        self.state.lock().unwrap().closed = false;
    }

    pub fn steering(&self) -> bool {
        self.state
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|p| p.delivery == Delivery::Steer)
    }

    async fn wait_for_steer(&self) {
        while !self.steering() {
            self.wake.notified().await;
        }
    }

    pub(crate) async fn interruptible<T>(
        &self,
        stream: impl std::future::Future<Output = T>,
    ) -> Option<T> {
        tokio::select! {
            biased;
            _ = self.wait_for_steer() => None,
            result = stream => Some(result),
        }
    }

    // Close under the same lock as submission so a late Enter cannot disappear.
    pub(crate) fn take(&self, finished: bool) -> Option<Message> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return None;
        }
        let index = state
            .items
            .iter()
            .position(|p| p.delivery == Delivery::Steer)
            .or_else(|| {
                if finished {
                    state
                        .items
                        .iter()
                        .position(|p| p.delivery == Delivery::Queued)
                } else {
                    None
                }
            });
        let Some(index) = index else {
            state.closed = finished;
            return None;
        };
        let p = state.items.remove(index)?;
        drop(state);
        let mut msg = Message::user(p.draft.trim());
        msg.content.push_str(&attach::render_into_prompt(&p.files));
        msg.images = attach::image_parts(&p.files);
        Some(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn followups_wait_in_order_and_steer_interrupts_only_once() {
        let inbox = Inbox::default();
        for text in ["next", "correction", "last"] {
            assert!(inbox.submit(&mut text.to_string(), &mut vec![], false));
        }
        assert_eq!(inbox.interruptible(async { 42 }).await, Some(42));
        assert!(inbox.take(false).is_none());
        inbox.steer(inbox.preview()[1].0);
        assert_eq!(
            inbox.interruptible(std::future::pending::<()>()).await,
            None
        );
        assert_eq!(inbox.take(false).unwrap().content, "correction");
        assert_eq!(inbox.interruptible(async { 42 }).await, Some(42));
        assert_eq!(inbox.take(true).unwrap().content, "next");
        assert_eq!(inbox.take(true).unwrap().content, "last");
        assert!(inbox.take(true).is_none());
        let mut late = "late".to_string();
        assert!(!inbox.submit(&mut late, &mut vec![], false));
        assert_eq!(late, "late");
    }

    #[test]
    fn stop_preserves_pending_draft_and_attachments() {
        let inbox = Inbox::default();
        let mut files = vec![Attachment {
            path: "example.txt".into(),
            size: 4,
            kind: attach::AttachmentKind::Text("data".into()),
        }];
        assert!(inbox.submit(&mut String::new(), &mut files, true));
        inbox.pause();
        assert!(!inbox.steering());
        assert!(inbox.take(true).is_none());
        inbox.resume();
        assert!(inbox.submit(&mut "fresh".to_string(), &mut vec![], false));
        assert_eq!(inbox.take(true).unwrap().content, "fresh");
        assert!(inbox.take(true).is_none());
        let (_, files) = inbox.remove(inbox.preview()[0].0).unwrap();
        assert_eq!(files[0].name(), "example.txt");
    }
}
