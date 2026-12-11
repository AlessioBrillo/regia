//! When an item is usually bought again (`habit-1`, MVP-2): a proposal with its evidence, never a reminder.
//!
//! Purchases less than 12 hours apart are one trip. With at least three trips, the interval is the median of the
//! last five intervals, in whole days. The next day is that interval after the last trip, or after the last "not
//! now" if the person skipped a proposal since.
//! `ponytail:` a median with no seasonality or quantities; replace with a model when AI-01 R3 runs.

use time::{Date, Duration, OffsetDateTime};

/// What the rules read in the purchase history of one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Habit {
    /// Usual interval between two purchases, in days (at least 1).
    pub every_days: u32,
    /// The day the item is proposed again.
    pub due_on: Date,
    /// Trips the interval was read from.
    pub trips: usize,
    /// Day of the last purchase.
    pub last: Date,
}

/// Version of these rules, shown next to the proposal.
pub const RULES: &str = "habit-1";

/// Fewest trips that make a habit.
pub const MIN_TRIPS: usize = 3;

const SAME_TRIP: Duration = Duration::hours(12);

/// Reads the habit from purchase instants and "not now" instants, in any order.
#[must_use]
pub fn next_due(purchases: &[OffsetDateTime], skips: &[OffsetDateTime]) -> Option<Habit> {
    let mut sorted = purchases.to_vec();
    sorted.sort_unstable();
    let mut trips: Vec<OffsetDateTime> = Vec::new();
    for p in sorted {
        if trips.last().is_none_or(|&t| p - t >= SAME_TRIP) {
            trips.push(p);
        }
    }
    if trips.len() < MIN_TRIPS {
        return None;
    }
    let mut gaps: Vec<i64> = trips
        .windows(2)
        .rev()
        .take(5)
        .map(|w| (w[1] - w[0]).whole_seconds())
        .collect();
    gaps.sort_unstable();
    let n = gaps.len();
    let median = if n % 2 == 1 {
        gaps[n / 2]
    } else {
        i64::midpoint(gaps[n / 2 - 1], gaps[n / 2])
    };
    let days = ((median + 43_200) / 86_400).max(1);
    let last = *trips.last()?;
    let anchor = skips
        .iter()
        .copied()
        .filter(|&s| s > last)
        .max()
        .unwrap_or(last);
    Some(Habit {
        every_days: u32::try_from(days).ok()?,
        due_on: anchor.date().checked_add(Duration::days(days))?,
        trips: trips.len(),
        last: last.date(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::{Month, UtcOffset};

    use super::*;

    fn day(d: u8, h: u8) -> OffsetDateTime {
        Date::from_calendar_date(2025, Month::December, d)
            .unwrap()
            .with_hms(h, 0, 0)
            .unwrap()
            .assume_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
    }

    fn on(d: u8) -> Date {
        Date::from_calendar_date(2025, Month::December, d).unwrap()
    }

    #[test]
    fn a_regular_habit_is_proposed_one_interval_after_the_last_trip() {
        let h = next_due(&[day(1, 18), day(8, 10), day(15, 19)], &[]).unwrap();
        assert_eq!(h.every_days, 7);
        assert_eq!(h.due_on, on(22));
        assert_eq!((h.trips, h.last), (3, on(15)));
    }

    #[test]
    fn too_few_trips_is_no_habit_and_one_trip_is_counted_once() {
        assert_eq!(next_due(&[], &[]), None);
        assert_eq!(next_due(&[day(1, 9), day(5, 9)], &[]), None);
        assert_eq!(
            next_due(&[day(1, 9), day(1, 10), day(5, 9), day(5, 20)], &[]),
            None,
            "two trips, four ticks"
        );
    }

    #[test]
    fn the_median_ignores_one_odd_interval_and_order_does_not_matter() {
        let h = next_due(
            &[day(20, 9), day(1, 9), day(4, 9), day(7, 9), day(10, 9)],
            &[],
        )
        .unwrap();
        assert_eq!(h.every_days, 3, "gaps 3, 3, 3, 10");
        assert_eq!(h.due_on, on(23));
    }

    #[test]
    fn a_skip_moves_the_next_proposal_and_an_older_skip_does_not() {
        let trips = [day(1, 9), day(3, 9), day(5, 9)];
        assert_eq!(next_due(&trips, &[day(7, 9)]).unwrap().due_on, on(9));
        assert_eq!(next_due(&trips, &[day(2, 9)]).unwrap().due_on, on(7));
    }

    #[test]
    fn the_interval_is_at_least_one_day() {
        let h = next_due(&[day(1, 0), day(1, 13), day(2, 2)], &[]).unwrap();
        assert_eq!(h.every_days, 1);
        assert_eq!(h.due_on, on(3));
    }
}
