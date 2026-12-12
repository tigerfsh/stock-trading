from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Settings:
    database_url: str
    api_base_url: str
    worker_id: str
    worker_token: str

    @property
    def is_sqlite(self) -> bool:
        return self.database_url.startswith("sqlite")


def settings() -> Settings:
    default_db = f"sqlite:///{ROOT / 'storage' / 'quant.sqlite3'}"
    return Settings(
        database_url=os.getenv("QUANT_DATABASE_URL", default_db),
        api_base_url=os.getenv("ONLINE_API_BASE_URL", "http://127.0.0.1:8000").rstrip("/"),
        worker_id=os.getenv("WORKER_ID", "local-main"),
        worker_token=os.getenv("WORKER_API_TOKEN", ""),
    )
