//! What went wrong: a sentence for the user, and a kind for the code.
//!
//! Code never looks at the sentence to decide what to do, so that a better sentence changes nothing else.
use serde::{Serialize, Serializer};
use std::fmt;

/// The errors that some code treats in its own way. All others are a `Message`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Only for the user: no code does something special with it.
    Message,
    /// There is no connection to the wiki at all.
    NoConnection,
    /// The wiki did not answer in time. What was sent may still have been saved.
    WikiSilent,
    /// The wiki has a problem that usually goes away by itself.
    WikiAway,
    /// The same for another site that a list comes from, such as Quarry.
    SourceAway,
    /// The wiki no longer knows who is asking. Nothing was saved, so it can be tried again after logging in.
    SessionExpired,
    /// The permission of an account that logged in through the browser no longer works.
    PermissionExpired,
    /// The user clicked "Cancel" in the browser.
    PermissionRefused,
    /// It is certain that nothing was saved on the wiki.
    NotSaved,
    /// Others undid edits of the task, so the user has to look first.
    Undone,
    /// A page of Wikipedia was given as a source.
    WikipediaAsSource,
    /// There is no such item on Wikidata.
    NoItem,
    /// A file is not a whole database of this app.
    Damaged,
}

/// The error of nearly every function. The interface only gets the sentence.
///
/// A `String` or `&str` becomes a `Message` by itself, with `?` or `.into()`. There is no such way back,
/// because that would lose the kind: to add something to the sentence, use `with_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    kind: Kind,
    text: String,
}

impl Error {
    pub fn new(kind: Kind, text: impl Into<String>) -> Self {
        let text = text.into();
        Self { kind, text }
    }
    pub fn no_connection() -> Self {
        let text = "No connection to Wikipedia. Check your internet connection.";
        Self::new(Kind::NoConnection, text)
    }
    pub fn session_expired() -> Self {
        let text = "You are no longer logged in to Wikipedia.";
        Self::new(Kind::SessionExpired, text)
    }
    pub fn is(&self, kind: Kind) -> bool {
        self.kind == kind
    }
    /// Wikipedia or the connection is gone for a while, so trying again later can help.
    pub fn wiki_is_away(&self) -> bool {
        matches!(
            self.kind,
            Kind::NoConnection | Kind::WikiSilent | Kind::WikiAway
        )
    }
    /// The same kind of error with another sentence: `e.with_text(|e| format!("Stopped. {e}"))`.
    pub fn with_text(self, change: impl FnOnce(String) -> String) -> Self {
        Self::new(self.kind, change(self.text))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}
impl std::error::Error for Error {}
impl From<String> for Error {
    fn from(text: String) -> Self {
        Self::new(Kind::Message, text)
    }
}
impl From<&str> for Error {
    fn from(text: &str) -> Self {
        Self::new(Kind::Message, text)
    }
}
/// Tauri sends this to the interface: only the sentence, as it always was.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.text)
    }
}
/// Only tests may look at the sentence.
#[cfg(test)]
impl Error {
    pub fn contains(&self, part: &str) -> bool {
        self.text.contains(part)
    }
    pub fn starts_with(&self, part: &str) -> bool {
        self.text.starts_with(part)
    }
    pub fn ends_with(&self, part: &str) -> bool {
        self.text.ends_with(part)
    }
}
#[cfg(test)]
impl PartialEq<&str> for Error {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interface_gets_only_the_sentence() {
        let sent = serde_json::to_value(Error::no_connection()).unwrap();
        let text = "No connection to Wikipedia. Check your internet connection.";
        assert_eq!(sent, text);
        // The same way as Tauri does it with the error of a command.
        let tauri::ipc::InvokeError(sent) = Error::session_expired().into();
        assert_eq!(sent, "You are no longer logged in to Wikipedia.");
    }
    #[test]
    fn a_sentence_is_only_a_message() {
        fn with_question_mark() -> Result<(), Error> {
            Err("No connection to Wikipedia. Check your internet connection.")?
        }
        let e = with_question_mark().unwrap_err();
        assert!(e.is(Kind::Message) && !e.wiki_is_away());
        assert!(Error::from(format!("{e}")).is(Kind::Message));
    }
    #[test]
    fn another_sentence_keeps_the_kind() {
        let e = Error::no_connection().with_text(|e| format!("Stopped. {e}"));
        assert!(e.is(Kind::NoConnection) && e.wiki_is_away());
        assert!(e.to_string().starts_with("Stopped. No connection"));
    }
    #[test]
    fn only_the_wiki_is_worth_waiting_for() {
        use Kind::*;
        for kind in [NoConnection, WikiSilent, WikiAway] {
            assert!(Error::new(kind, "").wiki_is_away(), "{kind:?}");
        }
        for kind in [Message, SourceAway, SessionExpired, NotSaved, Undone] {
            assert!(!Error::new(kind, "").wiki_is_away(), "{kind:?}");
        }
    }
}
