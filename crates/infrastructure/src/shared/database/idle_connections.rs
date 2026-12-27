//! [`IdleConnections`].

use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::Connection;

/// Connections that stay open. More than these work at once, but then they close.
const KEPT: usize = 4;

/// Connections that nobody uses now. Opening one costs more than most of what it is used for.
#[derive(Debug, Default)]
pub(super) struct IdleConnections(Mutex<Vec<Connection>>);

impl IdleConnections {
    pub(super) fn take(&self) -> Option<Connection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).pop()
    }

    pub(super) fn clear(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }

    fn give_back(&self, conn: Connection) {
        let mut idle = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if idle.len() < KEPT {
            idle.push(conn);
        }
    }
}

/// A connection in use. It goes back when this ends.
#[derive(Debug)]
pub struct Lease {
    conn: Option<Connection>,
    idle: Arc<IdleConnections>,
}

impl Lease {
    pub(super) const fn new(conn: Connection, idle: Arc<IdleConnections>) -> Self {
        Self { conn: Some(conn), idle }
    }
}

impl Deref for Lease {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.conn.as_ref().expect("only the end takes it")
    }
}

impl DerefMut for Lease {
    fn deref_mut(&mut self) -> &mut Connection {
        self.conn.as_mut().expect("only the end takes it")
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        // Work that broke in the middle of a transaction must not reach whoever comes next.
        if let Some(conn) = self.conn.take().filter(Connection::is_autocommit) {
            self.idle.give_back(conn);
        }
    }
}
