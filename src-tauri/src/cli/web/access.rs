//! Who may talk to the server. A local page is not private by nature: any site
//! open in the browser can send requests to 127.0.0.1 (plan WB, "Sécurité").
//!
//! - A **ticket** opens the page once. It is after `#` in the address, which
//!   the browser does not send, and is worth nothing once used.
//! - It is exchanged for the **key** of a session, kept by the tab and sent in
//!   `Authorization`: no cookie, which the browser would add by itself.
//! - Every request must name this server in `Host`, and in `Origin` if it has
//!   one: neither another site nor another name of this address is answered.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::http::{header, HeaderMap, HeaderName, Uri};
use sha2::{Digest, Sha256};

use super::Target;

/// How long a browser opened by the program has to use its ticket.
pub const OPENING: Duration = Duration::from_secs(60);

/// Everything comes from this server. Nothing is written in the page itself,
/// and no other page can show it in a frame.
pub const CONTENT_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
    font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; \
    frame-ancestors 'none'";

/// What is kept of a secret: looking it up tells nothing about it by the time
/// it takes.
type Print = [u8; 32];

/// A session, as the server knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Session(Print);

struct Ticket {
    target: Target,
    /// None: until it is used, or the server stops.
    ends: Option<Instant>,
}

#[derive(Default)]
pub struct Access {
    tickets: Mutex<HashMap<Print, Ticket>>,
    sessions: Mutex<HashSet<Session>>,
}

/// Why a request is refused before anything is read from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Another name in `Host`.
    Host,
    /// Sent by another site.
    Origin,
}

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn print(secret: &str) -> Print {
    Sha256::digest(secret.as_bytes()).into()
}

/// 244 random bits of the system.
fn secret() -> String {
    let half = || uuid::Uuid::new_v4().simple().to_string();
    half() + &half()
}

impl Access {
    /// A new ticket for `target`, worth something for `life` at most.
    pub fn ticket(&self, target: Target, life: Option<Duration>) -> String {
        let ticket = secret();
        let ends = life.map(|life| Instant::now() + life);
        held(&self.tickets).insert(print(&ticket), Ticket { target, ends });
        ticket
    }

    /// The key of a new session, and what to show, for a ticket never used.
    pub fn enter(&self, ticket: &str) -> Option<(String, Target)> {
        let ticket = held(&self.tickets).remove(&print(ticket))?;
        if ticket.ends.is_some_and(|ends| Instant::now() >= ends) {
            return None;
        }
        let key = secret();
        held(&self.sessions).insert(Session(print(&key)));
        Some((key, ticket.target))
    }

    /// Whether a page has been opened.
    pub fn was_entered(&self) -> bool {
        !held(&self.sessions).is_empty()
    }

    /// The session whose key is in `Authorization`.
    pub fn session(&self, headers: &HeaderMap) -> Option<Session> {
        let key = only(headers, header::AUTHORIZATION)?.strip_prefix("Bearer ")?;
        let session = Session(print(key));
        held(&self.sessions).contains(&session).then_some(session)
    }
}

/// The value of a header given once.
fn only(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}

/// Refuse a request that is not for `127.0.0.1:<port>`, or comes from elsewhere.
pub fn check(uri: &Uri, headers: &HeaderMap, port: u16) -> Result<(), Refused> {
    let host = format!("127.0.0.1:{port}");
    if only(headers, header::HOST) != Some(host.as_str()) {
        return Err(Refused::Host);
    }
    // An absolute address in the request line would win over `Host`.
    if uri.authority().is_some_and(|name| name.as_str() != host) {
        return Err(Refused::Host);
    }
    if headers.contains_key(header::ORIGIN)
        && only(headers, header::ORIGIN) != Some(format!("http://{host}").as_str())
    {
        return Err(Refused::Origin);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_is_worth_one_session_until_it_expires() {
        let access = Access::default();
        let ticket = access.ticket(Target::default(), Some(OPENING));
        assert!(access.enter("").is_none());
        assert!(access.enter(&ticket[1..]).is_none());
        assert!(!access.was_entered());
        let (key, _) = access.enter(&ticket).unwrap();
        assert_ne!(key, ticket);
        assert!(access.enter(&ticket).is_none(), "used");
        assert!(access.enter(&key).is_none(), "a key is not a ticket");

        let late = access.ticket(Target::default(), Some(Duration::ZERO));
        assert!(access.enter(&late).is_none(), "expired");
        let printed = access.ticket(Target::default(), None);
        assert!(access.enter(&printed).is_some());
    }

    #[test]
    fn a_session_is_known_by_its_key_only() {
        let access = Access::default();
        let ticket = access.ticket(Target::default(), None);
        let with = |value: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::AUTHORIZATION, value.parse().unwrap());
            access.session(&headers)
        };
        assert!(with(&format!("Bearer {ticket}")).is_none());
        let (key, _) = access.enter(&ticket).unwrap();
        assert!(with(&format!("Bearer {key}")).is_some());
        assert!(with(&key).is_none());
        assert!(with(&format!("Bearer {key} ")).is_none());
        assert!(with("Bearer ").is_none());
        assert!(access.session(&HeaderMap::new()).is_none());
    }

    #[test]
    fn only_this_server_is_named() {
        let check = |uri: &str, pairs: &[(HeaderName, &str)]| {
            let mut headers = HeaderMap::new();
            for (name, value) in pairs {
                headers.append(name.clone(), value.parse().unwrap());
            }
            super::check(&uri.parse().unwrap(), &headers, 4321)
        };
        const OK: &str = "127.0.0.1:4321";
        let host = |name: &'static str| check("/", &[(header::HOST, name)]);
        assert_eq!(host(OK), Ok(()));
        for other in [
            "localhost:4321",
            "127.0.0.1",
            "127.0.0.1:4322",
            "attacker.example:4321",
            "127.0.0.1:4321.attacker.example",
            "[::1]:4321",
        ] {
            assert_eq!(host(other), Err(Refused::Host), "{other}");
        }
        assert_eq!(check("/", &[]), Err(Refused::Host));
        let twice = [(header::HOST, OK), (header::HOST, "attacker.example")];
        assert_eq!(check("/", &twice), Err(Refused::Host));
        let absolute = check("http://attacker.example/api", &[(header::HOST, OK)]);
        assert_eq!(absolute, Err(Refused::Host));

        let origin = |name| check("/", &[(header::HOST, OK), (header::ORIGIN, name)]);
        assert_eq!(origin("http://127.0.0.1:4321"), Ok(()));
        for other in [
            "null",
            "http://localhost:4321",
            "https://127.0.0.1:4321",
            "http://127.0.0.1:1420",
            "https://attacker.example",
        ] {
            assert_eq!(origin(other), Err(Refused::Origin), "{other}");
        }
    }
}
