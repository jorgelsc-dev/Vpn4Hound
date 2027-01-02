//! What the browser proxy saw, in memory only.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

use wsbuilder::Json;

use crate::files::text;
use crate::mitm::exchange::{summary, Exchange};

struct Rows {
    limit: usize,
    last: i64,
    rows: VecDeque<(i64, Exchange)>,
}

pub struct Captures(Mutex<Rows>);

fn detail((id, exchange): &(i64, Exchange)) -> Json {
    let mut detail = exchange.detail();
    detail.set("id", *id);
    detail
}

impl Captures {
    pub fn new(limit: usize) -> Captures {
        Captures(Mutex::new(Rows { limit, last: 0, rows: VecDeque::new() }))
    }

    fn rows(&self) -> MutexGuard<'_, Rows> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn add(&self, exchange: Exchange) {
        let mut rows = self.rows();
        rows.last += 1;
        let id = rows.last;
        rows.rows.push_front((id, exchange));
        let limit = rows.limit;
        rows.rows.truncate(limit);
    }

    /// Newest first, without headers or bodies.
    pub fn list(&self, search: &str) -> Vec<Json> {
        let search = search.to_lowercase();
        let rows = self.rows();
        let found = rows.rows.iter().filter(|(_, exchange)| text(&exchange.facts, "url").to_lowercase().contains(&search));
        found.map(|(id, exchange)| summary(exchange.facts.clone(), *id)).collect()
    }

    /// Newest first, with headers and without bodies.
    pub fn heads(&self, most: usize) -> Vec<Json> {
        let head = |(id, exchange): &(i64, Exchange)| {
            let mut head = exchange.meta();
            head.set("id", *id);
            head
        };
        self.rows().rows.iter().take(most).map(head).collect()
    }

    pub fn find(&self, id: i64) -> Option<Json> {
        self.rows().rows.iter().find(|(known, _)| *known == id).map(detail)
    }

    /// Everything, oldest first.
    pub fn export(&self) -> Vec<Json> {
        self.rows().rows.iter().rev().map(detail).collect()
    }

    pub fn clear(&self) {
        self.rows().rows.clear();
    }

    pub fn resize(&self, limit: usize) {
        let mut rows = self.rows();
        rows.limit = limit;
        rows.rows.truncate(limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::int;

    #[test]
    fn the_newest_rows_stay_and_ids_are_never_reused() {
        let captures = Captures::new(2);
        let add = |url: &str| captures.add(Exchange::new("GET", url, "HTTP", 10));
        ["http://A/1", "http://a/2", "http://b/3"].into_iter().for_each(add);
        let ids = |search: &str| captures.list(search).iter().map(|row| int(row, "id", 0)).collect::<Vec<_>>();
        assert_eq!((ids(""), ids("a/"), captures.find(1).is_none()), (vec![3, 2], vec![2], true));
        assert_eq!(int(&captures.export()[0], "id", 0), 2);
        captures.clear();
        add("http://c/");
        assert_eq!(ids(""), [4]);
        captures.resize(0);
        assert!(ids("").is_empty());
    }
}
