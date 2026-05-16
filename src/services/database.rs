use rusqlite::{params, Connection, Result};
use crate::models::conversation::Conversation;
use crate::models::message::Message;

pub struct DatabaseService {
    conn: Connection,
}

impl DatabaseService {
    pub fn new() -> Result<Self> {
        let mut db_path = dirs::home_dir().expect("Could not find home directory");
        db_path.push(".kurumi");
        if !db_path.exists() {
            std::fs::create_dir_all(&db_path).expect("Failed to create .kurumi dir");
        }
        db_path.push("database.sqlite");

        let conn = Connection::open(db_path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY,
                title TEXT,
                created_at INTEGER,
                updated_at INTEGER,
                pinned INTEGER DEFAULT 0
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                conversation_id TEXT,
                role TEXT,
                content TEXT,
                timestamp INTEGER,
                model TEXT,
                context TEXT
            )",
            [],
        )?;

        Ok(DatabaseService { conn })
    }

    pub fn create_conversation(&self, conv: &Conversation) -> Result<()> {
        self.conn.execute(
            "INSERT INTO conversations (id, title, created_at, updated_at, pinned)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![conv.id, conv.title, conv.created_at, conv.updated_at, conv.pinned as i32],
        )?;
        Ok(())
    }

    pub fn insert_message(&self, msg: &Message) -> Result<()> {
        self.conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, timestamp, model, context)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![msg.id, msg.conversation_id, msg.role, msg.content, msg.timestamp, msg.model, msg.context],
        )?;
        Ok(())
    }

    pub fn get_messages_for_conversation(&self, conversation_id: &str) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, conversation_id, role, content, timestamp, model, context
             FROM messages WHERE conversation_id = ?1 ORDER BY timestamp ASC"
        )?;
        let msg_iter = stmt.query_map(params![conversation_id], |row| {
            Ok(Message {
                id: row.get(0)?,
                conversation_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                timestamp: row.get(4)?,
                model: row.get(5)?,
                context: row.get(6)?,
            })
        })?;

        let mut messages = Vec::new();
        for msg in msg_iter {
            messages.push(msg?);
        }
        Ok(messages)
    }
}
