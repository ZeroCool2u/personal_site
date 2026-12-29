//! Reading a form that arrived as `multipart/form-data`, which is what `curl -F` and most
//! HTTP libraries send when somebody is told to "post a form field". Only text fields are
//! read; a file is not a field and is passed over.

/// The text fields of a multipart body, in the order they came. `content_type` is the
/// request's own header, untouched: the boundary in it is case-sensitive.
#[must_use]
pub fn multipart(body: &str, content_type: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(boundary) = content_type.split(';').find_map(|part| {
        let part = part.trim();
        let (key, value) = part.split_once('=')?;
        key.trim().eq_ignore_ascii_case("boundary").then(|| value.trim().trim_matches('"'))
    }) else {
        return out;
    };
    if boundary.is_empty() {
        return out;
    }
    let delimiter = format!("--{boundary}");
    for part in body.split(delimiter.as_str()).skip(1) {
        // After the last part comes "--", and nothing after that is a field.
        if part.starts_with("--") {
            break;
        }
        let part = part.strip_prefix("\r\n").or_else(|| part.strip_prefix('\n')).unwrap_or(part);
        let Some((head, value)) = part.split_once("\r\n\r\n").or_else(|| part.split_once("\n\n")) else { continue };
        let lower = head.to_ascii_lowercase();
        if lower.contains("filename=") {
            continue;
        }
        // name="q", wherever on the Content-Disposition line it sits.
        let Some(at) = lower.find("name=\"") else { continue };
        let rest = &head[at + 6..];
        let Some(end) = rest.find('"') else { continue };
        let value = value.strip_suffix("\r\n").or_else(|| value.strip_suffix('\n')).unwrap_or(value);
        out.push((rest[..end].to_string(), value.to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_sent_the_way_curl_sends_it_is_read() {
        let kind = "multipart/form-data; boundary=------------------------aBcD1234";
        let body = "--------------------------aBcD1234\r\nContent-Disposition: form-data; name=\"q\"\r\n\r\nis the moon made of cheese\r\n--------------------------aBcD1234\r\nContent-Disposition: form-data; name=\"clock\"\r\nContent-Type: text/plain\r\n\r\n1.5\r\n--------------------------aBcD1234--\r\n";
        assert_eq!(
            multipart(body, kind),
            [("q".to_string(), "is the moon made of cheese".to_string()), ("clock".to_string(), "1.5".to_string())]
        );
        // The boundary keeps its case, and a quoted one is the same boundary.
        assert_eq!(multipart(body, &kind.to_ascii_lowercase()), []);
        assert_eq!(multipart(body, "multipart/form-data; boundary=\"------------------------aBcD1234\"").len(), 2);
    }

    #[test]
    fn a_file_is_not_a_field_and_rubbish_is_nothing() {
        let kind = "multipart/form-data; boundary=x";
        let body = "--x\r\nContent-Disposition: form-data; name=\"upload\"; filename=\"a.txt\"\r\n\r\nhello\r\n--x\r\nContent-Disposition: form-data; name=\"q\"\r\n\r\ntwo\nlines\r\n--x--\r\n";
        assert_eq!(multipart(body, kind), [("q".to_string(), "two\nlines".to_string())]);
        assert_eq!(multipart("q=hello", kind), []);
        assert_eq!(multipart(body, "multipart/form-data"), []);
        assert_eq!(multipart(body, "multipart/form-data; boundary="), []);
        assert_eq!(multipart("--x\r\nno blank line\r\n--x--", kind), []);
    }
}
