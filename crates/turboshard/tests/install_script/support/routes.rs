//! What the fake server serves.

use std::sync::{Mutex, PoisonError};

/// One file the fake server serves, and how often it was asked for.
struct Route {
    /// The request path.
    path: String,
    /// The response body.
    body: Vec<u8>,
    /// How many requests it got.
    hits: usize,
}

/// The files served, shared by every case of a test process.
#[derive(Default)]
pub struct Routes(Mutex<Vec<Route>>);

impl Routes {
    /// The path of a case's build.
    fn path(id: usize, key: &str) -> String {
        format!("/{id}/v1.0.0/turboshard-{key}.gz")
    }

    /// Serves `body` for a build under a case's prefix.
    pub fn add(&self, id: usize, key: &str, body: Vec<u8>) {
        let path = Self::path(id, key);
        let mut routes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        routes.push(Route {
            path,
            body,
            hits: 0,
        });
    }

    /// The status and body for a request path, counting the hit.
    pub fn answer(&self, path: &str) -> (&'static str, Vec<u8>) {
        let mut routes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match routes.iter_mut().find(|route| route.path == path) {
            Some(route) => {
                route.hits = route.hits.saturating_add(1);
                ("200 OK", route.body.clone())
            }
            None => ("404 Not Found", vec![]),
        }
    }

    /// How many times a case's build was requested.
    pub fn hits(&self, id: usize, key: &str) -> usize {
        let path = Self::path(id, key);
        let routes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        routes
            .iter()
            .find(|route| route.path == path)
            .map_or(0, |route| route.hits)
    }
}
