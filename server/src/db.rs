//! SQLite files with captured traffic: private, readable while they are written, and limited in size.

use std::path::Path;
use std::time::{Duration, Instant};

use wsbuilder::sqlite::{Connection, DbError, OpenFlags, Value};

use crate::files::{create_private, create_private_dir};
use crate::Res;

pub fn explain(error: DbError) -> String {
    format!("Database error: {error}")
}

/// Opens a database to write in it, creating it with the statements in `schema`.
pub fn open(path: &Path, schema: &str) -> Res<Connection> {
    let refuse = |e: std::io::Error| format!("Cannot create {}: {e}", path.display());
    create_private_dir(path.parent().unwrap_or(Path::new("/"))).map_err(refuse)?;
    // Created first, so neither it nor its journals are ever readable by others.
    if let Err(error) = create_private(path) {
        if error.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(refuse(error));
        }
    }
    let mut db = Connection::open(&path.to_string_lossy(), OpenFlags::default()).map_err(explain)?;
    db.busy_timeout(5000);
    // auto_vacuum only takes effect here for new files; `modernize` converts the others.
    db.execute_script("PRAGMA auto_vacuum=INCREMENTAL; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA journal_size_limit=4194304;").map_err(explain)?;
    db.execute_script(schema).map_err(explain)?;
    Ok(db)
}

/// Opens an existing database to read; its queries together may take `budget`.
pub fn read(path: &Path, budget: Duration) -> Result<Connection, DbError> {
    let mut db = Connection::open(&path.to_string_lossy(), OpenFlags { read_only: true, ..OpenFlags::default() })?;
    db.busy_timeout(1000);
    db.set_deadline(Some(Instant::now() + budget));
    Ok(db)
}

/// First column of the first row.
pub fn scalar(db: &mut Connection, sql: &str, values: &[Value]) -> Result<Value, DbError> {
    Ok(db.execute(sql, values)?.into_first().and_then(|row| row.into_values().into_iter().next()).unwrap_or_default())
}

fn number(db: &mut Connection, sql: &str) -> Result<i64, DbError> {
    Ok(scalar(db, sql, &[])?.as_i64().unwrap_or(0))
}

/// Runs `work` in one transaction.
pub fn transaction<T>(db: &mut Connection, work: impl FnOnce(&mut Connection) -> Result<T, DbError>) -> Result<T, DbError> {
    db.execute("BEGIN IMMEDIATE", &[])?;
    let result = work(db).and_then(|value| db.execute("COMMIT", &[]).map(|_| value));
    if result.is_err() && db.in_transaction() {
        let _ = db.execute("ROLLBACK", &[]);
    }
    result
}

/// Files made before 0.5 cannot shrink. Trims them, then rewrites them once so that they can.
pub fn modernize(db: &mut Connection, quota: i64, tables: &[&str]) -> Result<(), DbError> {
    if number(db, "PRAGMA auto_vacuum")? == 2 {
        return Ok(());
    }
    transaction(db, |db| trim(db, quota, tables))?;
    db.execute_script("PRAGMA auto_vacuum=INCREMENTAL; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
}

/// Deletes the oldest twentieth of each table until the data fits in `quota` bytes, and gives back to the disk what
/// the file takes beyond that. Cheap when there is nothing to do. Returns the deleted rows.
pub fn trim(db: &mut Connection, quota: i64, tables: &[&str]) -> Result<i64, DbError> {
    let page = number(db, "PRAGMA page_size")?.max(1);
    let mut deleted = 0;
    while (number(db, "PRAGMA page_count")? - number(db, "PRAGMA freelist_count")?) * page > quota {
        let mut round = 0;
        for table in tables {
            let oldest = format!("SELECT MIN(id) + (MAX(id) - MIN(id)) / 20 FROM {table}");
            round += db.execute(&format!("DELETE FROM {table} WHERE id <= ({oldest})"), &[])?.rowcount;
        }
        if round == 0 {
            break;
        }
        deleted += round;
    }
    let excess = number(db, "PRAGMA page_count")? - quota / page;
    if excess > 0 && number(db, "PRAGMA freelist_count")? > 0 {
        db.execute(&format!("PRAGMA incremental_vacuum({excess})"), &[])?;
    }
    Ok(deleted)
}

/// Bytes on disk, journal included.
pub fn size(path: &Path) -> i64 {
    let one = |path: &Path| std::fs::metadata(path).map_or(0, |info| info.len());
    (one(path) + one(Path::new(&format!("{}-wal", path.display())))) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{mode, Sandbox};
    use wsbuilder::params;

    #[test]
    fn databases_are_private_and_keep_the_newest_rows() {
        let sandbox = Sandbox::new();
        let path = sandbox.root.join("data/x.db");
        let mut db = open(&path, "CREATE TABLE IF NOT EXISTS t (id INTEGER PRIMARY KEY, body BLOB);").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&sandbox.root.join("data/x.db-wal")), 0o600);
        transaction(&mut db, |db| {
            for _ in 0..400 {
                db.execute("INSERT INTO t (body) VALUES (?)", &params![vec![7u8; 4000]])?;
            }
            trim(db, 800_000, &["t"])
        })
        .unwrap();
        db.execute("PRAGMA wal_checkpoint(TRUNCATE)", &[]).unwrap();
        assert!(size(&path) <= 800_000, "{}", size(&path));
        let mut reader = read(&path, Duration::from_secs(5)).unwrap();
        let left = scalar(&mut reader, "SELECT COUNT(*) FROM t", &[]).unwrap().as_i64().unwrap();
        assert!((50..200).contains(&left), "{left}");
        assert_eq!(scalar(&mut reader, "SELECT MAX(id) FROM t", &[]).unwrap().as_i64(), Some(400));
        assert!(reader.execute("DELETE FROM t", &[]).is_err());
        assert!(transaction(&mut db, |db| db.execute("INSERT INTO nope VALUES (1)", &[])).is_err() && !db.in_transaction());
        assert!(read(&sandbox.root.join("none.db"), Duration::from_secs(1)).is_err());
    }

    #[test]
    fn older_files_learn_to_shrink() {
        let sandbox = Sandbox::new();
        let path = sandbox.root.join("old.db");
        let mut old = Connection::open(&path.to_string_lossy(), OpenFlags::default()).unwrap();
        old.execute_script("PRAGMA journal_mode=WAL; CREATE TABLE t (id INTEGER PRIMARY KEY, body BLOB);").unwrap();
        for _ in 0..400 {
            old.execute("INSERT INTO t (body) VALUES (?)", &params![vec![7u8; 4000]]).unwrap();
        }
        drop(old);
        let mut db = open(&path, "").unwrap();
        modernize(&mut db, 800_000, &["t"]).unwrap();
        assert!(number(&mut db, "PRAGMA auto_vacuum").unwrap() == 2 && size(&path) <= 800_000, "{}", size(&path));
        assert_eq!(scalar(&mut db, "SELECT MAX(id) FROM t", &[]).unwrap().as_i64(), Some(400));
    }
}
