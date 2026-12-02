use std::time::{SystemTime, UNIX_EPOCH};

pub struct UtcTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,

    buf: [u8; 20],
}

impl UtcTime {
    const CREATION_YEAR: u16 = 2026;

    pub fn now() -> Option<UtcTime> {
        let now = SystemTime::now();
        let duration = now.duration_since(UNIX_EPOCH).ok()?;

        let duration_secs = duration.as_secs();
        let duration_mins = duration_secs / 60;
        let duration_hours = duration_mins / 60;

        let second = (duration_secs % 60) as u8;
        let minute = (duration_mins % 60) as u8;
        let hour = (duration_hours % 24) as u8;

        // 1970 is start UNIX_EPOCH
        let mut year: u16 = 1970;
        let mut days = duration_hours / 24;

        let is_leap = |year| (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);

        loop {
            let is_leap = is_leap(year);
            let days_in_year = if is_leap { 366 } else { 365 };

            if days >= days_in_year {
                days -= days_in_year;
                year += 1;
            } else {
                break;
            }
        }

        if year < Self::CREATION_YEAR {
            return None;
        }

        let mut month_days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        if is_leap(year) {
            month_days[1] = 29;
        }

        let mut month = 1;
        for &days_in_month in month_days.iter() {
            if days >= days_in_month {
                days -= days_in_month;
                month += 1;
            } else {
                break;
            }
        }

        let day = (days + 1) as u8; // days starts with 1

        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            buf: *b"1970-01-01T00:00:00Z",
        })
    }

    pub fn format_to_iso_8601(&mut self) -> &str {
        const BUF_YEAR_POSITION: usize = 0;
        const BUF_MONTH_POSITION: usize = 5;
        const BUF_DAY_POSITION: usize = 8;
        const BUF_HOUR_POSITION: usize = 11;
        const BUF_MINUTE_POSITION: usize = 14;
        const BUF_SECOND_POSITION: usize = 17;

        self.write_four_digits(BUF_YEAR_POSITION, self.year);
        self.write_two_digits(BUF_MONTH_POSITION, self.month);
        self.write_two_digits(BUF_DAY_POSITION, self.day);

        self.write_two_digits(BUF_HOUR_POSITION, self.hour);
        self.write_two_digits(BUF_MINUTE_POSITION, self.minute);
        self.write_two_digits(BUF_SECOND_POSITION, self.second);

        // SAFETY: only ascii bytes
        unsafe { str::from_utf8_unchecked(&self.buf) }
    }

    fn write_two_digits(&mut self, start_idx: usize, value: u8) {
        let dst = &mut self.buf[start_idx..start_idx + 2];
        dst[0] = b'0' + (value / 10 % 10);
        dst[1] = b'0' + (value % 10);
    }

    fn write_four_digits(&mut self, start_idx: usize, value: u16) {
        let dst = &mut self.buf[start_idx..start_idx + 4];
        dst[0] = b'0' + (value / 1000 % 10) as u8;
        dst[1] = b'0' + (value / 100 % 10) as u8;
        dst[2] = b'0' + (value / 10 % 10) as u8;
        dst[3] = b'0' + (value % 10) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_to_iso_8601() {
        let mut time = UtcTime::now().unwrap();
        let pairs = [
            ("1970-01-01T00:00:00Z", (1970, 1, 1, 0, 0, 0)),
            ("1992-04-08T11:22:33Z", (1992, 4, 8, 11, 22, 33)),
            ("2000-11-12T02:04:08Z", (2000, 11, 12, 2, 4, 8)),
            ("2026-10-23T10:38:00Z", (2026, 10, 23, 10, 38, 0)),
            ("2032-02-04T08:16:32Z", (2032, 2, 4, 8, 16, 32)),
            ("0001-01-01T00:00:00Z", (1, 1, 1, 0, 0, 0)),
        ];

        for (s, (year, month, day, hour, minute, second)) in pairs {
            time.year = year;
            time.month = month;
            time.day = day;
            time.hour = hour;
            time.minute = minute;
            time.second = second;

            assert_eq!(s, time.format_to_iso_8601());
        }
    }

    #[test]
    fn now() {
        let now = UtcTime::now().unwrap();
        assert!(now.year >= 2026);
        assert!(now.month <= 12);
        assert!(now.day <= 31);
        assert!(now.hour <= 23);
        assert!(now.minute <= 59);
        assert!(now.second <= 59);
    }
}
