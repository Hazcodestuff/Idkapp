//! Member tags: the little coloured pill a group member sets for themselves.
//!
//! The phone shows it beside the sender's name in a group. It reaches us only
//! on the members' own messages, inside the message context, so a member who
//! has not written since this app started has no tag here. Nothing is sent to
//! the phone: the table is a cache of what arrived, and the newest message
//! wins.

use rusqlite::params;

use super::{Archive, Result};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS member_labels (
    chat TEXT NOT NULL,
    member TEXT NOT NULL,
    label TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (chat, member)
);
";

/// Longest tag kept, in characters. WhatsApp's own tags are far shorter.
pub const LABEL_LIMIT: usize = 64;

impl Archive {
    /// Records the tag a member carried on one of their messages.
    ///
    /// `at` is that message's timestamp in Unix milliseconds, so a late
    /// delivery of an older message never overwrites a newer tag.
    pub fn set_member_label(&self, chat: &str, member: &str, label: &str, at: i64) -> Result<()> {
        let label: String = label.trim().chars().take(LABEL_LIMIT).collect();
        if label.is_empty() || member.is_empty() || chat.is_empty() {
            return Ok(());
        }
        self.connection.execute(
            "INSERT INTO member_labels (chat, member, label, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(chat, member) DO UPDATE SET
                 label = excluded.label,
                 updated_at = excluded.updated_at
             WHERE excluded.updated_at >= member_labels.updated_at",
            params![chat, member, label, at],
        )?;
        Ok(())
    }

    /// Forgets a member's tag, for when they cleared it.
    pub fn clear_member_label(&self, chat: &str, member: &str) -> Result<()> {
        self.connection.execute(
            "DELETE FROM member_labels WHERE chat = ?1 AND member = ?2",
            params![chat, member],
        )?;
        Ok(())
    }

    /// Every tag seen in this chat, by member.
    pub fn member_labels(&self, chat: &str) -> Result<Vec<(String, String)>> {
        let mut statement = self
            .connection
            .prepare("SELECT member, label FROM member_labels WHERE chat = ?1")?;
        let rows = statement.query_map(params![chat], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>>>()?)
    }
}
