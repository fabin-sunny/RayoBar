//! Count requests before contacting a provider. Keep repeated commands in a separate
//! rolling window so an invalid response cannot be used to evade the request cap.
use crate::{Error, plan::Plan};
use std::collections::VecDeque;
use std::time::Instant;
#[derive(Default)]
pub struct Limits {
    requests: VecDeque<Instant>,
    proposals: VecDeque<(Instant, String)>,
}
impl Limits {
    pub fn request(&mut self, limit: u8) -> Result<(), Error> {
        self.requests.retain(|t| t.elapsed().as_secs() < 60);
        if self.requests.len() >= usize::from(limit.min(5)) {
            return Err(Error::Rate);
        }
        self.requests.push_back(Instant::now());
        Ok(())
    }
    pub fn proposal(&mut self, plan: &Plan) -> Result<(), Error> {
        plan.validate()?;
        self.proposals.retain(|(t, _)| t.elapsed().as_secs() < 60);
        for step in &plan.steps {
            let key = step
                .command
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if self.proposals.iter().filter(|(_, p)| *p == key).count() >= 2 {
                return Err(Error::Loop);
            }
            self.proposals.push_back((Instant::now(), key));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn limits_do_not_auto_reset() {
        let mut limits = super::Limits::default();
        let plan = crate::sample().plan;
        for _ in 0..2 {
            limits.proposal(&plan).unwrap();
        }
        assert!(limits.proposal(&plan).is_err());
        for _ in 0..5 {
            limits.request(99).unwrap();
        }
        assert!(limits.request(99).is_err());
    }
}
