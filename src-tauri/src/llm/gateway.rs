//! What a run remembers about HTTP 524: a gateway in front of the model
//! (Cloudflare before a rented GPU) cuts any request longer than 100 s.
//!
//! Asking the same thing again would lose 100 s more, so the batch is split
//! (`split.rs`) and the next ones start at a size that works.

use std::collections::BTreeMap;

/// Single lines in a row that timed out before the server is held to be down.
const MAX_SINGLE_TIMEOUTS: u32 = 3;

#[derive(Debug)]
pub struct GatewayTimeouts {
    /// Largest batch worth sending.
    limit: usize,
    /// A batch of `limit` lines was answered since the limit was set.
    proven: bool,
    /// Timeouts per batch size since a batch at least as large was answered.
    failures: BTreeMap<usize, u32>,
    singles: u32,
}

impl Default for GatewayTimeouts {
    fn default() -> Self {
        Self {
            limit: usize::MAX,
            proven: false,
            failures: BTreeMap::new(),
            singles: 0,
        }
    }
}

impl GatewayTimeouts {
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// The server answered a batch of `size` lines in time.
    pub fn answered(&mut self, size: usize) {
        self.singles = 0;
        self.failures = self.failures.split_off(&(size + 1));
        if size >= self.limit {
            self.limit = size;
            self.proven = true;
        }
    }

    /// The gateway cut a batch of `size` lines. True when the server must be
    /// held to be down.
    pub fn timed_out(&mut self, size: usize) -> bool {
        if size <= 1 {
            self.singles += 1;
            return self.singles >= MAX_SINGLE_TIMEOUTS;
        }
        let failures = self.failures.entry(size).or_default();
        *failures += 1;
        // One slow line must not shrink the batches of the whole run: a size
        // that has worked is given up only when it fails twice in a row.
        if (!self.proven || *failures > 1) && size / 2 < self.limit {
            self.limit = size / 2;
            self.proven = false;
            self.failures.clear();
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_goes_down_to_a_size_that_works() {
        let mut timeouts = GatewayTimeouts::default();
        assert_eq!(timeouts.limit(), usize::MAX);
        timeouts.answered(20);
        assert_eq!(timeouts.limit(), usize::MAX, "nothing to remember");
        timeouts.timed_out(20);
        timeouts.timed_out(10);
        assert_eq!(timeouts.limit(), 5);
        timeouts.answered(5);
        assert_eq!(timeouts.limit(), 5);
    }

    #[test]
    fn one_slow_line_does_not_shrink_the_whole_run() {
        // The line is the first of twenty: 20, 10, 5, 2 and 1 lines time out.
        let mut timeouts = GatewayTimeouts::default();
        for size in [20, 10, 5, 2, 1] {
            assert!(!timeouts.timed_out(size));
        }
        for size in [1, 3, 5, 10] {
            timeouts.answered(size);
        }
        assert_eq!(timeouts.limit(), 10);
        // The line is in the second half of a size that works.
        for size in [10, 5, 3, 2, 1] {
            timeouts.timed_out(size);
        }
        assert_eq!(timeouts.limit(), 10);
    }

    #[test]
    fn a_size_that_keeps_failing_is_given_up() {
        let mut timeouts = GatewayTimeouts::default();
        timeouts.timed_out(20);
        timeouts.answered(10);
        for _ in 0..2 {
            timeouts.timed_out(8);
            timeouts.answered(4);
        }
        assert_eq!(timeouts.limit(), 4);
    }

    #[test]
    fn three_single_lines_in_a_row_mean_the_server_is_down() {
        let mut timeouts = GatewayTimeouts::default();
        assert!(!timeouts.timed_out(1));
        assert!(!timeouts.timed_out(1));
        timeouts.answered(1);
        assert!(!timeouts.timed_out(1));
        assert!(!timeouts.timed_out(1));
        assert!(!timeouts.timed_out(2), "a batch says nothing by itself");
        assert!(timeouts.timed_out(1));
    }
}
