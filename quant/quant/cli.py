from __future__ import annotations

import argparse
import json
import sys
from datetime import date

from .backtest import run_backtest
from .builtin import dsl_for
from .config import settings
from .db import database_label, engine, initialize, replace_trading_calendar
from .data_quality import validate_market_data
from .demo_data import seed_demo
from .engine import scan
from .ingest import default_dates, ingest
from .market_sync import build_market_snapshot
from .optimize import run_optimization
from .worker import run_worker


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="quant", description="A-share quant engine")
    subparsers = parser.add_subparsers(dest="command", required=True)

    subparsers.add_parser("doctor", help="print local database configuration")
    subparsers.add_parser("seed-demo", help="seed deterministic demo stocks and ETFs")

    scan_parser = subparsers.add_parser("scan", help="run a strategy scan on local data")
    scan_parser.add_argument("--strategy", default="small-bullish")
    scan_parser.add_argument("--universe", default="all", choices=["stock", "etf", "all"])
    scan_parser.add_argument("--top", type=int, default=20)
    scan_parser.add_argument("--dsl", help="strategy DSL JSON file")
    scan_parser.add_argument("--output", help="write JSON to this file")

    backtest_parser = subparsers.add_parser("backtest", help="run a daily backtest")
    backtest_parser.add_argument("--strategy", default="small-bullish")
    backtest_parser.add_argument("--start", required=True)
    backtest_parser.add_argument("--end", required=True)
    backtest_parser.add_argument("--initial-cash", type=int, default=100_000_000)
    backtest_parser.add_argument("--dsl", help="strategy DSL JSON file")
    backtest_parser.add_argument("--output", help="write JSON to this file")

    subparsers.add_parser("validate", help="validate trading calendar and bar quality")

    calendar_parser = subparsers.add_parser("calendar-sync", help="sync the trading calendar")
    calendar_parser.add_argument("--source", default="akshare", choices=["akshare"])
    calendar_parser.add_argument("--start", required=True)
    calendar_parser.add_argument("--end", required=True)

    ingest_parser = subparsers.add_parser("ingest", help="import open-source daily data")
    ingest_parser.add_argument("--source", required=True, choices=["akshare", "baostock"])
    ingest_parser.add_argument("--asset-type", default="stock", choices=["stock", "etf"])
    ingest_parser.add_argument("--codes", default="", help="comma-separated codes; empty fetches AkShare universe")
    ingest_parser.add_argument("--start")
    ingest_parser.add_argument("--end")
    ingest_parser.add_argument("--limit", type=int)

    optimize_parser = subparsers.add_parser("optimize", help="evaluate candidate parameter sets")
    optimize_parser.add_argument("--strategy", default="small-bullish")
    optimize_parser.add_argument("--start", required=True)
    optimize_parser.add_argument("--end", required=True)
    optimize_parser.add_argument("--initial-cash", type=int, default=100_000_000)
    optimize_parser.add_argument("--max-runs", type=int)
    optimize_parser.add_argument("--output", help="write JSON to this file")

    snapshot_parser = subparsers.add_parser("snapshot", help="export a compact online market snapshot")
    snapshot_parser.add_argument("--limit", type=int, default=160)
    snapshot_parser.add_argument("--output", help="write JSON to this file")

    worker_parser = subparsers.add_parser("worker", help="poll online jobs and execute them")
    worker_parser.add_argument("--once", action="store_true")
    worker_parser.add_argument("--interval", type=float, default=10.0)

    return parser


def output_json(payload: dict, path: str | None) -> None:
    text = json.dumps(payload, ensure_ascii=False, indent=2)
    if path:
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)
        print(f"wrote {path}")
    else:
        print(text)


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)

    if args.command == "doctor":
        print(
            json.dumps(
                {
                    "database": database_label(),
                    "database_url": settings().database_url,
                    "online_api": settings().api_base_url,
                    "worker_id": settings().worker_id,
                },
                ensure_ascii=False,
                indent=2,
            )
        )
        return 0

    if args.command == "seed-demo":
        output_json(seed_demo(), None)
        return 0

    engine_ = initialize(engine())

    if args.command == "scan":
        dsl = (
            json.loads(open(args.dsl, encoding="utf-8").read())
            if args.dsl
            else dsl_for(args.strategy)
        )
        output_json(scan(engine_, dsl, args.universe, args.top), args.output)
        return 0

    if args.command == "backtest":
        dsl = (
            json.loads(open(args.dsl, encoding="utf-8").read())
            if args.dsl
            else dsl_for(args.strategy)
        )
        output_json(
            run_backtest(
                engine_,
                dsl,
                start_date=date.fromisoformat(args.start),
                end_date=date.fromisoformat(args.end),
                initial_cash=args.initial_cash,
            ),
            args.output,
        )
        return 0

    if args.command == "validate":
        result = validate_market_data(engine_)
        output_json(result, None)
        return 0 if result["status"] in {"ok", "warning"} else 1

    if args.command == "calendar-sync":
        from .providers import fetch_akshare_trade_calendar

        start = date.fromisoformat(args.start)
        end = date.fromisoformat(args.end)
        dates = fetch_akshare_trade_calendar(start, end)
        count = replace_trading_calendar(engine_, dates)
        output_json(
            {
                "source": args.source,
                "start_date": args.start,
                "end_date": args.end,
                "trading_days": count,
            },
            None,
        )
        return 0

    if args.command == "ingest":
        start_default, end_default = default_dates()
        result = ingest(
            engine_,
            args.source,
            [code.strip() for code in args.codes.split(",") if code.strip()],
            args.asset_type,
            date.fromisoformat(args.start) if args.start else start_default,
            date.fromisoformat(args.end) if args.end else end_default,
            api_limit := args.limit,
        )
        output_json(result, None)
        return 0 if not result["failed"] else 1

    if args.command == "optimize":
        output_json(
            run_optimization(
                engine_,
                dsl_for(args.strategy),
                start_date=date.fromisoformat(args.start),
                end_date=date.fromisoformat(args.end),
                initial_cash=args.initial_cash,
                max_runs=args.max_runs,
            ),
            args.output,
        )
        return 0

    if args.command == "snapshot":
        output_json(build_market_snapshot(engine_, args.limit), args.output)
        return 0

    if args.command == "worker":
        run_worker(once=args.once, interval=args.interval)
        return 0

    return 1


if __name__ == "__main__":
    sys.exit(main())
