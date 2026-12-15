//! Matching saved logins to the website open in the browser.

/// Host name of a URL or bare domain, lowercased, without `www.` or a port.
pub fn host(url: &str) -> String {
    let s = url.trim();
    let s = s.split_once("://").map(|(_, r)| r).unwrap_or(s);
    let s = s.split(['/', '?', '#']).next().unwrap_or("");
    let s = s.rsplit_once('@').map(|(_, r)| r).unwrap_or(s);
    let s = if s.starts_with('[') { s } else { s.split(':').next().unwrap_or("") };
    let s = s.trim_end_matches('.').to_ascii_lowercase();
    s.strip_prefix("www.").map(str::to_string).unwrap_or(s)
}

/// The registrable part of a host, approximately: `mail.google.com` → `google.com`,
/// `shop.example.co.uk` → `example.co.uk`.
pub fn base_domain(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() <= 2 || host.parse::<std::net::IpAddr>().is_ok() {
        return host.to_string();
    }
    let n = labels.len();
    let second = labels[n - 2];
    let take = if labels[n - 1].len() == 2 && ["co", "com", "net", "org", "gov", "edu", "ac"].contains(&second) {
        3
    } else {
        2
    };
    labels[n - take..].join(".")
}

/// Whether a login saved for `entry_url` belongs on the page at `page_url`.
pub fn matches(entry_url: &str, page_url: &str) -> bool {
    let (e, p) = (host(entry_url), host(page_url));
    if e.is_empty() || p.is_empty() {
        return false;
    }
    e == p || base_domain(&e) == base_domain(&p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert_eq!(host("https://www.GitHub.com/login?x=1"), "github.com");
        assert_eq!(host("github.com"), "github.com");
        assert_eq!(host("http://user@site.org:8080/a"), "site.org");
    }

    #[test]
    fn matching() {
        assert!(matches("accounts.google.com", "https://mail.google.com/u/0"));
        assert!(matches("github.com", "https://github.com/login"));
        assert!(matches("shop.example.co.uk", "https://login.example.co.uk"));
        assert!(!matches("example.co.uk", "https://other.co.uk"));
        assert!(!matches("github.com", "https://gitlab.com"));
        assert!(!matches("", "https://gitlab.com"));
    }
}
