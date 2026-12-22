//! A token is intentionally neither Clone nor Deserialize. Only the UI's explicit
//! confirmation branch issues one. Consume it once and verify again at spawn time.
use crate::{Error, plan::Review, risk::Risk};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct Approval {
    digest: [u8; 32],
    created: Instant,
    stamp: u128,
}

fn digest(r: &Review, stamp: u128) -> Result<[u8; 32], Error> {
    let mut hash = Sha256::new();
    for bytes in [
        b"rayobar.approval.v1".as_slice(),
        r.command()?.as_bytes(),
        r.cwd.as_os_str().as_encoded_bytes(),
    ] {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    hash.update(stamp.to_le_bytes());
    // Bind shell, step, preview mode, model identity and all displayed descriptions too.
    hash.update(serde_json::to_vec(r).map_err(|_| Error::Invalid)?);
    Ok(hash.finalize().into())
}

impl Approval {
    pub fn from_run_click(review: &Review, confirmation: &str) -> Result<Self, Error> {
        let risk = review.risk()?;
        if risk == Risk::Privileged {
            return Err(Error::Denied);
        }
        if risk == Risk::Destructive && confirmation != "RUN" {
            return Err(Error::Confirmation);
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::Approval)?
            .as_nanos();
        Ok(Self {
            digest: digest(review, stamp)?,
            created: Instant::now(),
            stamp,
        })
    }
    pub(crate) fn verify(&self, review: &Review) -> Result<(), Error> {
        if self.created.elapsed() >= Duration::from_secs(60)
            || self.digest != digest(review, self.stamp)?
        {
            return Err(Error::Approval);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expired() {
        let review = crate::sample();
        let mut token = Approval::from_run_click(&review, "").unwrap();
        token.created -= Duration::from_secs(61);
        assert!(matches!(token.verify(&review), Err(Error::Approval)));
    }
}
