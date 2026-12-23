//! Messages the person wrote and asked to send later.
//!
//! The queue is the only copy of the words until they go out: nothing is
//! sent that the person did not type, and nothing sends itself except at the
//! time he picked. A message whose time passed while this app could not send
//! it is marked missed rather than fired late, so a birthday message never
//! lands at three in the morning.

use rusqlite::params;

use super::{Archive, Result};
use crate::model::ScheduledMessage;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS scheduled_messages (
    id TEXT PRIMARY KEY,
    chat TEXT NOT NULL,
    text TEXT NOT NULL,
    due_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    missed INTEGER NOT NULL DEFAULT 0,
    held INTEGER NOT NULL DEFAULT 0,
    sending INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS scheduled_messages_by_due ON scheduled_messages (due_at);
";

impl Archive {
    /// Adds a message to the queue, under the id the window gave it.
    pub fn schedule_message(&self, message: &ScheduledMessage) -> Result<()> {
        self.connection.execute(
            "INSERT INTO scheduled_messages (id, chat, text, due_at, created_at, missed, held)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, 0)",
            params![
                message.id,
                message.chat,
                message.text,
                message.due_at,
                crate::util::now()
            ],
        )?;
        Ok(())
    }

    /// Everything waiting, soonest first, missed ones included.
    pub fn scheduled(&self) -> Result<Vec<ScheduledMessage>> {
        let mut statement = self.connection.prepare(
            "SELECT id, chat, text, due_at, missed, held, sending FROM scheduled_messages
             ORDER BY due_at",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(ScheduledMessage {
                id: row.get(0)?,
                chat: row.get(1)?,
                text: row.get(2)?,
                due_at: row.get(3)?,
                missed: row.get::<_, i64>(4)? != 0,
                held: row.get::<_, i64>(5)? != 0,
                sending: row.get::<_, i64>(6)? != 0,
            })
        })?;
        rows.collect()
    }

    /// The messages whose time has come, soonest first.
    pub fn scheduled_due(&self, now: i64) -> Result<Vec<ScheduledMessage>> {
        let mut statement = self.connection.prepare(
            "SELECT id, chat, text, due_at, missed, held, sending FROM scheduled_messages
             WHERE missed = 0 AND held = 0 AND sending = 0 AND due_at <= ?1
             ORDER BY due_at",
        )?;
        let rows = statement.query_map(params![now], |row| {
            Ok(ScheduledMessage {
                id: row.get(0)?,
                chat: row.get(1)?,
                text: row.get(2)?,
                due_at: row.get(3)?,
                missed: row.get::<_, i64>(4)? != 0,
                held: row.get::<_, i64>(5)? != 0,
                sending: row.get::<_, i64>(6)? != 0,
            })
        })?;
        rows.collect()
    }

    /// Changes a queued message's words or time. A missed one becomes
    /// pending again once it has a time ahead of it.
    pub fn reschedule(&self, id: &str, text: &str, due_at: i64) -> Result<()> {
        self.connection.execute(
            "UPDATE scheduled_messages SET text = ?2, due_at = ?3, missed = 0, held = 0, sending = 0 WHERE id = ?1",
            params![id, text, due_at],
        )?;
        Ok(())
    }

    /// Takes one off the queue: it has been sent, or the person changed his
    /// mind about it.
    pub fn remove_scheduled(&self, id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM scheduled_messages WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Marks one as not sent because the link was down when its time came.
    /// It stays on the list, with its words, until he sends it or drops it.
    pub fn mark_scheduled_held(&self, id: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE scheduled_messages SET held = 1, missed = 0, sending = 0 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    /// Marks one as on its way to the server. It leaves the due list until
    /// the send answers, so a slow send is not sent twice.
    /// Answers whether this call is the one that claimed the row: false when
    /// another pass, or the flags, got there first.
    pub fn mark_scheduled_sending(&self, id: &str) -> Result<bool> {
        let claimed = self.connection.execute(
            "UPDATE scheduled_messages SET sending = 1, held = 0, missed = 0
             WHERE id = ?1 AND missed = 0 AND held = 0 AND sending = 0",
            params![id],
        )?;
        Ok(claimed == 1)
    }

    /// Holds every row that was still in flight when the app stopped: a crash
    /// could have happened after the server accepted the frame and before the
    /// row was removed, so the owner chooses whether to resend it or drop it
    /// instead of risking a duplicate send on startup.
    /// Answers how many rows it moved, so the window can be told.
    pub fn reset_scheduled_sending(&self) -> Result<usize> {
        let moved = self.connection.execute(
            "UPDATE scheduled_messages SET held = 1, missed = 0, sending = 0 WHERE sending = 1",
            [],
        )?;
        Ok(moved)
    }

    /// Marks one as having missed its time. It stays on the list, unsent,
    /// until the person sends it or drops it.
    pub fn mark_scheduled_missed(&self, id: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE scheduled_messages SET missed = 1, held = 0, sending = 0 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }
}
