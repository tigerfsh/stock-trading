mod inspire;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::services::jobs;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(jobs::recover_expired_scheduled)
        .name("recover-expired-analysis-jobs")
        .every_minute()
        .without_overlapping_for(1.minutes());
}
