// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-removable-media-management: removable media management component model.
//!
//! Real implementation: medias, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemovableMediaManagementError {
    EmptyMediaName,
    DuplicateMedia(String),
    EmptyEventSubject,
}

impl fmt::Display for RemovableMediaManagementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyMediaName => write!(f, "media name must not be empty"),
            Self::DuplicateMedia(id) => write!(f, "duplicate media {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for RemovableMediaManagementError {}

pub struct RemovableMediaManagement {
    pub name: String,
    medias: BTreeMap<String, Media>,
    events: BTreeMap<String, Event>,
}

impl RemovableMediaManagement {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            medias: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_media(&mut self, item: Media) -> Result<(), RemovableMediaManagementError> {
        if item.name.trim().is_empty() {
            return Err(RemovableMediaManagementError::EmptyMediaName);
        }
        let id = item.id.clone();
        if self.medias.contains_key(&id) {
            return Err(RemovableMediaManagementError::DuplicateMedia(id.clone()));
        }
        self.medias.insert(id, item);
        Ok(())
    }

    pub fn media_count(&self) -> usize {
        self.medias.len()
    }

    pub fn get_media(&self, id: &str) -> Option<&Media> {
        self.medias.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), RemovableMediaManagementError> {
        if event.subject.trim().is_empty() {
            return Err(RemovableMediaManagementError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_media(id: &str, name: &str) -> Media {
        Media {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = RemovableMediaManagement::new("RemovableMediaManagement");
        assert_eq!(m.name, "RemovableMediaManagement");
        assert_eq!(m.media_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_media() {
        let mut m = RemovableMediaManagement::new("RemovableMediaManagement");
        m.add_media(sample_media("a1", "Alpha")).unwrap();
        assert_eq!(m.media_count(), 1);
        assert!(m.get_media("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = RemovableMediaManagement::new("RemovableMediaManagement");
        assert!(m.add_media(sample_media("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = RemovableMediaManagement::new("RemovableMediaManagement");
        m.add_media(sample_media("x", "One")).unwrap();
        assert!(m.add_media(sample_media("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = RemovableMediaManagement::new("RemovableMediaManagement");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
