//! Date and time parsing utilities.

use crate::error::{Result, TouchError};
use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};
use std::time::{Duration, SystemTime};

/// Parse a date string into a [`SystemTime`].
///
/// Accepts two date formats:
/// - `YYYY-MM-DD HH:MM:SS` (e.g., "2024-12-25 12:00:00"), read as local time, like `touch -d`;
///   a time that occurs twice when the clocks go back uses the earlier one
/// - RFC 3339 / ISO 8601 (e.g., "2024-12-25T12:00:00Z"), which carries its own offset
///
/// # Arguments
///
/// * `date_str` - The date string to parse
///
/// # Returns
///
/// A [`SystemTime`] corresponding to the parsed date.
///
/// # Errors
///
/// Returns:
/// - [`TouchError::InvalidDate`] if parsing fails, or the local time does not exist
///   because the clocks go forward over it
/// - [`TouchError::DateBeforeEpoch`] if the date precedes the Unix epoch
pub fn parse_date(date_str: &str) -> Result<SystemTime> {
    if let Ok(dt) = NaiveDateTime::parse_from_str(date_str, "%Y-%m-%d %H:%M:%S") {
        let local = Local
            .from_local_datetime(&dt)
            .earliest()
            .ok_or_else(|| TouchError::invalid_date(date_str))?;
        return system_time_from_datetime(local.with_timezone(&Utc));
    }

    if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
        let datetime = dt.with_timezone(&Utc);
        return system_time_from_datetime(datetime);
    }

    Err(TouchError::invalid_date(date_str))
}

/// Convert a [`DateTime<Utc>`] into a [`SystemTime`].
///
/// # Errors
///
/// Returns [`TouchError::DateBeforeEpoch`] if the datetime is earlier
/// than the Unix epoch.
fn system_time_from_datetime(dt: DateTime<Utc>) -> Result<SystemTime> {
    let secs = u64::try_from(dt.timestamp()).map_err(|_| TouchError::DateBeforeEpoch)?;

    Ok(SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_standard_format() {
        let result = parse_date("2024-12-25 12:00:00");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_iso8601_format() {
        let result = parse_date("2024-12-25T12:00:00Z");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_iso8601_with_timezone() {
        let result = parse_date("2024-12-25T12:00:00+05:00");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_invalid_format() {
        let result = parse_date("not a date");
        assert!(result.is_err());
        assert!(matches!(result, Err(TouchError::InvalidDate { .. })));
    }

    #[test]
    fn test_parse_date_before_epoch() {
        // Two days before the epoch, so it is earlier in every time zone.
        let result = parse_date("1969-12-30 00:00:00");
        assert!(result.is_err());
        assert!(matches!(result, Err(TouchError::DateBeforeEpoch)));
    }

    #[test]
    fn test_parse_epoch_itself() {
        let result = parse_date("1970-01-01T00:00:00Z");
        assert_eq!(result.unwrap(), SystemTime::UNIX_EPOCH);
    }

    #[test]
    fn test_parse_standard_format_is_local_time() {
        let naive =
            NaiveDateTime::parse_from_str("2024-12-25 12:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        let expected = Local.from_local_datetime(&naive).earliest().unwrap();
        let secs = u64::try_from(expected.timestamp()).unwrap();
        assert_eq!(
            parse_date("2024-12-25 12:00:00").unwrap(),
            SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
        );
    }

    #[test]
    fn test_parse_rfc3339_keeps_its_offset() {
        // 2024-12-25 12:00:00 UTC, whatever the local time zone is.
        let noon_utc = Utc.with_ymd_and_hms(2024, 12, 25, 12, 0, 0).unwrap();
        let expected = SystemTime::UNIX_EPOCH
            + Duration::from_secs(u64::try_from(noon_utc.timestamp()).unwrap());
        assert_eq!(parse_date("2024-12-25T12:00:00Z").unwrap(), expected);
        assert_eq!(parse_date("2024-12-25T17:00:00+05:00").unwrap(), expected);
    }

    #[test]
    fn test_parse_recent_date() {
        let result = parse_date("2024-01-15 14:30:45");
        assert!(result.is_ok());
    }
}
