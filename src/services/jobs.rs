use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::Value;

use crate::models::AnalysisJob;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn public_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed) as u128;
    Uuid::from_u128(nanos ^ (sequence << 96)).to_string()
}

pub async fn enqueue(user_id: i64, job_type: &str, payload: Value) -> laravel::Result<AnalysisJob> {
    let job_uuid = public_id();

    create!(AnalysisJob {
        uuid: &job_uuid,
        user_id: Some(user_id),
        job_type,
        payload_json: payload,
        idempotency_key: format!("{job_type}:{job_uuid}"),
    })
    .await
}

pub fn is_available(job: &AnalysisJob, now: Timestamp) -> bool {
    job.next_attempt_at
        .as_deref()
        .and_then(|value| value.parse::<Timestamp>().ok())
        .map(|available_at| available_at <= now)
        .unwrap_or(true)
}

pub fn is_lease_expired(job: &AnalysisJob, now: Timestamp) -> bool {
    job.lease_until
        .as_deref()
        .and_then(|value| value.parse::<Timestamp>().ok())
        .map(|lease_until| lease_until <= now)
        .unwrap_or(true)
}

pub async fn recover_expired(limit: u64) -> laravel::Result<usize> {
    let now = laravel::now().timestamp();
    let jobs = AnalysisJob::query()
        .filter(AnalysisJob::status.is_in(["claimed", "running"]))
        .order_by(AnalysisJob::lease_until.asc())
        .limit(limit)
        .get()
        .await?;

    let mut recovered = 0;
    for mut job in jobs {
        if !is_lease_expired(&job, now) {
            continue;
        }

        if job.attempt_count >= job.max_attempts {
            update!(job {
                status: "failed",
                error_code: Some("LEASE_EXPIRED_MAX_ATTEMPTS".to_string()),
                error_message: Some("Worker lease expired and retry budget was exhausted.".to_string()),
                claimed_by: None::<String>,
                lease_until: None::<String>,
                next_attempt_at: None::<String>,
            })
            .await?;
        } else {
            update!(job {
                status: "pending",
                error_code: Some("LEASE_EXPIRED".to_string()),
                error_message: Some("Worker lease expired; task returned to the queue.".to_string()),
                claimed_by: None::<String>,
                lease_until: None::<String>,
                next_attempt_at: None::<String>,
                progress: 0,
            })
            .await?;
        }
        recovered += 1;
    }

    Ok(recovered)
}

pub async fn recover_expired_scheduled() -> laravel::Result<()> {
    let recovered = recover_expired(200).await?;
    if recovered > 0 {
        tracing::warn!(recovered, "recovered expired analysis jobs");
    }
    Ok(())
}

pub fn retry_delay_seconds(attempt_count: i32) -> i64 {
    let exponent = attempt_count.saturating_sub(1).min(6) as u32;
    (30_i64 * 2_i64.pow(exponent)).min(1_800)
}

pub fn next_retry_at(attempt_count: i32) -> String {
    let delay = retry_delay_seconds(attempt_count);
    laravel::now().plus(delay.seconds()).to_string()
}
