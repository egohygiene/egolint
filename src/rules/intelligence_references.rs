//! Offline HTTP authority and canonical GitHub reference grammar.

struct HttpReference<'a> {
    scheme: &'a str,
    authority: &'a str,
    path: &'a str,
}

fn http_reference(value: &str) -> Option<HttpReference<'_>> {
    if !value.is_ascii()
        || value.bytes().any(|byte| {
            byte.is_ascii_control() || byte.is_ascii_whitespace() || b"\\<>\"{}|^`".contains(&byte)
        })
    {
        return None;
    }
    // Validate escapes without decoding or normalizing identity/path separators.
    let mut cursor = 0;
    while cursor < value.len() {
        if value.as_bytes()[cursor] == b'%' {
            let escaped = value.get(cursor + 1..cursor + 3)?;
            let byte = u8::from_str_radix(escaped, 16).ok()?;
            if byte.is_ascii_control() {
                return None;
            }
            cursor += 3;
        } else {
            cursor += 1;
        }
    }
    let (scheme, rest) = value.split_once("://")?;
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() || authority.contains('@') || authority.contains('%') {
        return None;
    }
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let close = bracketed.find(']')?;
        bracketed[..close].parse::<std::net::Ipv6Addr>().ok()?;
        let rest = &bracketed[close + 1..];
        (
            None,
            if rest.is_empty() {
                None
            } else {
                Some(rest.strip_prefix(':')?)
            },
        )
    } else {
        let (host, port) = authority
            .split_once(':')
            .map_or((authority, None), |(host, port)| (host, Some(port)));
        (Some(host), port)
    };
    if port.is_some_and(|port| {
        port.is_empty()
            || !port.bytes().all(|byte| byte.is_ascii_digit())
            || port.parse::<u16>().is_err()
    }) {
        return None;
    }
    if let Some(host) = host {
        let host = host.strip_suffix('.').unwrap_or(host);
        if host.is_empty() || host.len() > 253 {
            return None;
        }
        if host
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
        {
            host.parse::<std::net::Ipv4Addr>().ok()?;
        } else if !host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.as_bytes()[0].is_ascii_alphanumeric()
                && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        }) {
            return None;
        }
    }
    let path = &rest[end..];
    if path.contains(['[', ']']) || path.bytes().filter(|byte| *byte == b'#').count() > 1 {
        return None;
    }
    Some(HttpReference {
        scheme,
        authority,
        path,
    })
}

pub(super) fn valid_http_url(value: &str) -> bool {
    http_reference(value).is_some()
}

fn github_repository(value: &str) -> bool {
    let Some((owner, repository)) = value.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && owner.len() <= 39
        && owner.as_bytes()[0].is_ascii_alphanumeric()
        && owner.as_bytes()[owner.len() - 1].is_ascii_alphanumeric()
        && !owner.contains("--")
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && !repository.is_empty()
        && repository.len() <= 100
        && !matches!(repository, "." | "..")
        && repository
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn positive_number(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.bytes().any(|byte| byte != b'0')
}

fn github_target<'a>(value: &'a str, segment: &str) -> Option<&'a str> {
    let reference = http_reference(value)?;
    if reference.scheme != "https" || reference.authority != "github.com" {
        return None;
    }
    let (repository, target) = reference.path.strip_prefix('/')?.split_once(segment)?;
    github_repository(repository).then_some(target)
}

pub(super) fn valid_github_number_url(value: &str, segment: &str) -> bool {
    github_target(value, segment).is_some_and(positive_number)
}

pub(super) fn valid_github_commit_url(value: &str) -> bool {
    github_target(value, "/commit/").is_some_and(super::repository_intelligence::valid_commit)
}

pub(super) fn valid_issue_reference(value: &serde_yaml::Value) -> bool {
    match value {
        serde_yaml::Value::Number(number) => number.as_u64().is_some_and(|number| number > 0),
        serde_yaml::Value::String(reference) => {
            valid_github_number_url(reference, "/issues/")
                || reference
                    .split_once('#')
                    .is_some_and(|(repository, number)| {
                        github_repository(repository) && positive_number(number)
                    })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_authorities_are_parsed_without_fetching_or_normalizing() {
        for value in [
            "https://example.invalid",
            "http://localhost:8080/evidence",
            "https://example.invalid/a%20file?q=value#section",
            "http://127.0.0.1:80/",
            "https://[2001:db8::1]:443/evidence",
        ] {
            assert!(valid_http_url(value), "{value}");
        }
        for value in [
            "https:///evidence.invalid",
            "https://?example.invalid",
            "https://#example.invalid",
            "https://user:password@example.invalid/",
            "https://user%40example.invalid/",
            "https://example.invalid:bogus/",
            "https://example.invalid:65536/",
            "https://example..invalid/",
            "https://-example.invalid/",
            "https://999.1.1.1/",
            "https://[broken]/",
            "https://example.invalid\\@elsewhere.invalid/",
            "https://example.invalid/%0a",
            "https://example.invalid/%zz",
            "https://example.invalid/path[unescaped]",
            "https://example.invalid/#one#two",
            "https://example.invalid/has space",
            "https://example.invalid/\tcontrol",
            "ftp://example.invalid/evidence",
        ] {
            assert!(!valid_http_url(value), "{value}");
        }
    }

    #[test]
    fn github_identity_and_positive_target_are_bounded() {
        for value in [
            "https://github.com/egohygiene/.github/issues/1",
            "https://github.com/Some-Owner/repository_name/issues/001",
        ] {
            assert!(valid_github_number_url(value, "/issues/"), "{value}");
        }
        for value in [
            "https://github.com//repo/issues/1",
            "https://github.com/owner//issues/1",
            "https://github.com///issues/1",
            "https://github.com/owner/repo/issues/00",
            "https://github.com/owner/repo/issues/1/",
            "https://github.com/owner/repo/issues/1#comment",
            "https://github.com/owner/repo/issues/%31",
            "https://github.com/owner/repo/extra/issues/1",
            "https://github.com/-owner/repo/issues/1",
            "https://github.com/owner_name/repo/issues/1",
            "https://github.com/owner/../issues/1",
            "http://github.com/owner/repo/issues/1",
            "https://github.com:443/owner/repo/issues/1",
            "https://github.com.evil.invalid/owner/repo/issues/1",
        ] {
            assert!(!valid_github_number_url(value, "/issues/"), "{value}");
        }
        assert!(valid_github_commit_url(
            "https://github.com/owner/repo/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        ));
        assert!(!valid_github_commit_url(
            "https://github.com//repo/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        ));
        assert!(!valid_github_commit_url(
            "https://github.com/owner/repo/commit/abc123"
        ));
        for value in ["owner/repo#1", "owner/.github#001"] {
            assert!(valid_issue_reference(&serde_yaml::Value::String(
                value.into()
            )));
        }
        for value in [
            "/repo#1",
            "owner/#1",
            "owner/repo#00",
            "owner/repo/extra#1",
            "owner_name/repo#1",
        ] {
            assert!(!valid_issue_reference(&serde_yaml::Value::String(
                value.into()
            )));
        }
    }
}
