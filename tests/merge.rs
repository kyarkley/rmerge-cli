use rmerge_core::{merge_ranges, parse_and_merge, parse_lines, parse_range, Range, RangeError};

#[test]
fn parses_single_number() {
    assert_eq!(parse_range(" 22 "), Ok(Range::single(22)));
}

#[test]
fn parses_inclusive_pair() {
    assert_eq!(
        parse_range("8000-8010"),
        Ok(Range {
            start: 8000,
            end: 8010,
        })
    );
}

#[test]
fn rejects_reversed_pair() {
    assert_eq!(parse_range("90-80"), Err(RangeError::StartAfterEnd));
}

#[test]
fn rejects_missing_end() {
    assert_eq!(parse_range("90-"), Err(RangeError::MissingEnd));
}

#[test]
fn ignores_comments_and_blank_lines() {
    let input = "# ports\n\n22\n 80-81 # local\n";
    assert_eq!(
        parse_lines(input),
        Ok(vec![Range::single(22), Range { start: 80, end: 81 }])
    );
}

#[test]
fn parses_multiple_tokens_on_one_line() {
    assert_eq!(
        parse_lines("22 80-81\n"),
        Ok(vec![Range::single(22), Range { start: 80, end: 81 }])
    );
}

#[test]
fn reports_failing_line() {
    let failure = parse_lines("22\nno\n").unwrap_err();
    assert_eq!(failure.line, 2);
    assert_eq!(failure.kind, RangeError::BadNumber);
}

#[test]
fn merges_overlapping_ranges() {
    let ranges = vec![Range { start: 20, end: 25 }, Range { start: 23, end: 30 }];
    assert_eq!(merge_ranges(ranges), vec![Range { start: 20, end: 30 }]);
}

#[test]
fn merges_touching_ranges() {
    let ranges = vec![Range { start: 20, end: 25 }, Range { start: 26, end: 30 }];
    assert_eq!(merge_ranges(ranges), vec![Range { start: 20, end: 30 }]);
}

#[test]
fn keeps_gaps_separate() {
    let ranges = vec![Range { start: 20, end: 25 }, Range { start: 27, end: 30 }];
    let expected = ranges.clone();
    assert_eq!(merge_ranges(ranges), expected);
}

#[test]
fn parse_and_merge_sorts_input() {
    assert_eq!(
        parse_and_merge("9000\n20-25\n22-28\n"),
        Ok(vec![Range { start: 20, end: 28 }, Range::single(9000)])
    );
}
