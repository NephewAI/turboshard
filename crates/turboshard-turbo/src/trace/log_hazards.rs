//! The hazards that an access log shows by itself.

use std::collections::BTreeSet;

use super::access::AccessLog;
use super::hazard::Hazard;
use super::ignored::GIT_DIRECTORY;
use super::miss::cut_path;

impl AccessLog {
    /// Lists what makes the task's touches unfit to stand for its inputs: a
    /// part the recorder could not see, git's history, and what it read
    /// outside the repository.
    pub(super) fn list_hazards(&self) -> impl Iterator<Item = Hazard> {
        let outside: BTreeSet<String> =
            self.outside.list_inputs().map(cut_path).collect();
        let history = self
            .files
            .keys()
            .any(|path| path.0.split('/').next() == Some(GIT_DIRECTORY));
        (self.unseen > 0)
            .then_some(Hazard::Incomplete)
            .into_iter()
            .chain(history.then_some(Hazard::ReadHistory))
            .chain(outside.into_iter().map(Hazard::ReadOutside))
    }
}
