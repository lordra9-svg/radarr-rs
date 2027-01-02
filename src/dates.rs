pub(crate) fn parse_release_date(value: &str) -> Option<time::Date> {
    let value = value.trim();
    let bytes = value.as_bytes();

    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(index, byte)| index != 4 && index != 7 && !byte.is_ascii_digit())
    {
        return None;
    }

    let year = value[0..4].parse::<i32>().ok()?;
    let month = time::Month::try_from(value[5..7].parse::<u8>().ok()?).ok()?;
    let day = value[8..10].parse::<u8>().ok()?;

    time::Date::from_calendar_date(year, month, day).ok()
}
