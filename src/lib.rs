use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub end: u64,
}

impl Range {
    pub fn new(start: u64, end: u64) -> Result<Self, RangeError> {
        if start > end {
            return Err(RangeError::StartAfterEnd);
        }
        Ok(Self { start, end })
    }

    pub fn single(value: u64) -> Self {
        Self { start: value, end: value }
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(f, "{}", self.start)
        } else {
            write!(f, "{}-{}", self.start, self.end)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    Empty,
    BadNumber,
    MissingEnd,
    StartAfterEnd,
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Empty => "empty range",
            Self::BadNumber => "range endpoint is not an unsigned integer",
            Self::MissingEnd => "range is missing its end value",
            Self::StartAfterEnd => "range starts after it ends",
        };
        f.write_str(text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseFailure {
    pub line: usize,
    pub kind: RangeError,
}

impl fmt::Display for ParseFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

pub fn parse_range(input: &str) -> Result<Range, RangeError> {
    let token = input.trim();
    if token.is_empty() {
        return Err(RangeError::Empty);
    }
    if let Some((left, right)) = token.split_once('-') {
        let left = left.trim();
        let right = right.trim();
        if right.is_empty() {
            return Err(RangeError::MissingEnd);
        }
        let start = left.parse::<u64>().map_err(|_| RangeError::BadNumber)?;
        let end = right.parse::<u64>().map_err(|_| RangeError::BadNumber)?;
        Range::new(start, end)
    } else {
        let value = token.parse::<u64>().map_err(|_| RangeError::BadNumber)?;
        Ok(Range::single(value))
    }
}

pub fn parse_lines(input: &str) -> Result<Vec<Range>, ParseFailure> {
    let mut ranges = Vec::new();
    for (index, raw) in input.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        for token in line.split_whitespace() {
            let range = parse_range(token).map_err(|kind| ParseFailure {
                line: index + 1,
                kind,
            })?;
            ranges.push(range);
        }
    }
    Ok(ranges)
}

pub fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    if ranges.is_empty() {
        return ranges;
    }
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged = Vec::with_capacity(ranges.len());
    let mut current = ranges[0];
    for next in ranges.into_iter().skip(1) {
        let touches = next.start <= current.end.saturating_add(1);
        if touches {
            if next.end > current.end {
                current.end = next.end;
            }
        } else {
            merged.push(current);
            current = next;
        }
    }
    merged.push(current);
    merged
}

pub fn parse_and_merge(input: &str) -> Result<Vec<Range>, ParseFailure> {
    parse_lines(input).map(merge_ranges)
}
