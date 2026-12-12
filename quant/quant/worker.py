from __future__ import annotations

import time
from datetime import date

import httpx

from .backtest import run_backtest
from .config import settings
from .db import engine, initialize
from .engine import scan
from .market_sync import build_market_snapshot


class ApiClient:
    def __init__(self) -> None:
        self.settings = settings()
        if not self.settings.worker_token:
            raise RuntimeError("WORKER_API_TOKEN 未配置，无法连接线上任务接口。")
        self.client = httpx.Client(
            base_url=self.settings.api_base_url,
            headers={"Authorization": f"Bearer {self.settings.worker_token}"},
            timeout=60.0,
        )

    def heartbeat(self, current_job_id: int | None = None) -> None:
        response = self.client.post(
            "/api/internal/worker/heartbeat",
            json={
                "worker_id": self.settings.worker_id,
                "name": "local-quant-worker",
                "version": "0.1.0",
                "status": "online",
                "capabilities": ["strategy_scan", "backtest", "market_sync"],
                "current_job_id": current_job_id,
            },
        )
        response.raise_for_status()

    def claim(self) -> dict | None:
        response = self.client.post(
            "/api/internal/worker/jobs/claim",
            json={
                "worker_id": self.settings.worker_id,
                "capabilities": ["strategy_scan", "backtest", "market_sync"],
                "max_jobs": 1,
            },
        )
        response.raise_for_status()
        return response.json().get("job")

    def progress(self, job_id: int, progress: int, message: str) -> None:
        response = self.client.post(
            f"/api/internal/worker/jobs/{job_id}/progress",
            json={"worker_id": self.settings.worker_id, "progress": progress, "message": message},
        )
        response.raise_for_status()

    def result(self, job_id: int, engine_version: str, data_version: str, result: dict) -> None:
        response = self.client.post(
            f"/api/internal/worker/jobs/{job_id}/result",
            json={
                "worker_id": self.settings.worker_id,
                "engine_version": engine_version,
                "data_version": data_version,
                "result": result,
            },
        )
        response.raise_for_status()

    def fail(self, job_id: int, code: str, message: str, retryable: bool) -> None:
        response = self.client.post(
            f"/api/internal/worker/jobs/{job_id}/fail",
            json={
                "worker_id": self.settings.worker_id,
                "error_code": code,
                "error_message": message,
                "retryable": retryable,
            },
        )
        response.raise_for_status()


def process_job(api: ApiClient, job: dict) -> None:
    job_id = int(job["id"])
    payload = job.get("payload_json") or {}
    job_type = job["job_type"]
    api.progress(job_id, 10, f"开始执行 {job_type}")

    try:
        if job_type == "strategy_scan":
            result = scan(
                engine_database(),
                payload["dsl"],
                universe=payload.get("universe", "all"),
                top_n=int(payload.get("top_n", 20)),
            )
            api.progress(job_id, 85, "扫描完成，上传结果")
            api.result(
                job_id,
                result["engine_version"],
                result["data_version"],
                result,
            )
        elif job_type == "backtest":
            result = run_backtest(
                engine_database(),
                payload["dsl"],
                start_date=date.fromisoformat(payload["start_date"]),
                end_date=date.fromisoformat(payload["end_date"]),
                initial_cash=int(payload.get("initial_cash", 100_000_000)),
            )
            api.progress(job_id, 85, "回测完成，上传结果")
            api.result(
                job_id,
                result["engine_version"],
                result["data_version"],
                result,
            )
        elif job_type == "market_sync":
            result = build_market_snapshot(
                engine_database(),
                limit_per_instrument=int(payload.get("limit_per_instrument", 160)),
            )
            api.progress(job_id, 85, "行情快照构建完成，上传结果")
            api.result(
                job_id,
                result["engine_version"],
                result["data_version"],
                result,
            )
        else:
            raise RuntimeError(f"不支持的任务类型：{job_type}")
    except Exception as error:  # noqa: BLE001 - worker reports all task errors
        api.fail(job_id, "QUANT_JOB_FAILED", str(error), retryable=True)
        raise


def engine_database():
    return initialize(engine())


def run_worker(once: bool = False, interval: float = 10.0) -> None:
    api = ApiClient()
    api.heartbeat()
    while True:
        job = api.claim()
        if job:
            process_job(api, job)
            if once:
                return
        else:
            api.heartbeat()
            if once:
                return
            time.sleep(interval)
