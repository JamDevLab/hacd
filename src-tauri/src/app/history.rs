//! Fixed-size list that keeps the newest entries (notification history).

use std::collections::VecDeque;

pub struct Ring<T> {
    items: VecDeque<T>,
    cap: usize,
}

impl<T: Clone> Ring<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            items: VecDeque::with_capacity(cap),
            cap,
        }
    }

    pub fn push(&mut self, item: T) {
        self.items.push_front(item);
        self.items.truncate(self.cap);
    }

    pub fn newest_first(&self) -> Vec<T> {
        self.items.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_newest_entries_newest_first() {
        let mut ring = Ring::new(50);
        for i in 0..60 {
            ring.push(i);
        }
        let items = ring.newest_first();
        assert_eq!(items.len(), 50);
        assert_eq!(items[0], 59);
        assert_eq!(items[49], 10);
    }
}
