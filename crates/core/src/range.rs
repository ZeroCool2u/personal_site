//! Byte ranges, as in RFC 9110 section 14. Enough of them to serve one file honestly.

/// What a `Range` header asks of a file `total` bytes long.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Range {
    /// No usable Range header: send the whole file.
    Whole,
    /// Send bytes `from` to `to`, both included.
    Part { from: usize, to: usize },
    /// The range lies outside the file. The answer is 416.
    Unsatisfiable,
}

/// Read a `Range` header. Only a single `bytes` range is honoured; anything else that is
/// well formed but not understood is ignored, as the RFC allows, and the whole file is sent.
pub fn parse(header: Option<&str>, total: usize) -> Range {
    let Some(spec) = header.map(str::trim).and_then(|h| h.strip_prefix("bytes=")) else {
        return Range::Whole;
    };
    if spec.contains(',') {
        return Range::Whole;
    }
    let Some((first, last)) = spec.split_once('-') else {
        return Range::Whole;
    };
    let (first, last) = (first.trim(), last.trim());
    match (first.parse::<usize>(), last.parse::<usize>()) {
        // bytes=-n: the last n bytes
        (Err(_), Ok(n)) if first.is_empty() => {
            if n == 0 || total == 0 {
                Range::Unsatisfiable
            } else {
                Range::Part { from: total.saturating_sub(n), to: total - 1 }
            }
        }
        // bytes=a-: from a to the end
        (Ok(from), Err(_)) if last.is_empty() => {
            if from >= total {
                Range::Unsatisfiable
            } else {
                Range::Part { from, to: total - 1 }
            }
        }
        (Ok(from), Ok(to)) if from <= to => {
            if from >= total {
                Range::Unsatisfiable
            } else {
                Range::Part { from, to: to.min(total - 1) }
            }
        }
        _ => Range::Whole,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_letters() {
        assert_eq!(parse(Some("bytes=60-63"), 278_528), Range::Part { from: 60, to: 63 });
        assert_eq!(parse(Some(" bytes=60-63 "), 278_528), Range::Part { from: 60, to: 63 });
    }

    #[test]
    fn open_ended_and_suffix_ranges() {
        assert_eq!(parse(Some("bytes=100-"), 200), Range::Part { from: 100, to: 199 });
        assert_eq!(parse(Some("bytes=-16"), 200), Range::Part { from: 184, to: 199 });
        assert_eq!(parse(Some("bytes=-999"), 200), Range::Part { from: 0, to: 199 });
        assert_eq!(parse(Some("bytes=150-999"), 200), Range::Part { from: 150, to: 199 });
    }

    #[test]
    fn outside_the_file_is_unsatisfiable() {
        assert_eq!(parse(Some("bytes=200-"), 200), Range::Unsatisfiable);
        assert_eq!(parse(Some("bytes=500-600"), 200), Range::Unsatisfiable);
        assert_eq!(parse(Some("bytes=-0"), 200), Range::Unsatisfiable);
        assert_eq!(parse(Some("bytes=0-0"), 0), Range::Unsatisfiable);
    }

    #[test]
    fn anything_else_gets_the_whole_file() {
        assert_eq!(parse(None, 200), Range::Whole);
        assert_eq!(parse(Some("pages=1-2"), 200), Range::Whole);
        assert_eq!(parse(Some("bytes=0-1,5-6"), 200), Range::Whole);
        assert_eq!(parse(Some("bytes=9-3"), 200), Range::Whole);
        assert_eq!(parse(Some("bytes=duck"), 200), Range::Whole);
    }
}
