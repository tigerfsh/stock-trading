import { Head, Link, router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';
import { StatusBadge } from '../screener/Index';

interface Point {
    date: string;
    equity: number;
    drawdown_pct: number;
    positions: number;
}

interface Metrics {
    initial_cash?: number;
    final_equity?: number;
    total_return_pct?: number;
    annualized_return_pct?: number;
    max_drawdown_pct?: number;
    sharpe?: number;
    win_rate_pct?: number;
    profit_factor?: number | null;
    trade_count?: number;
    closed_trade_count?: number;
}

interface Props {
    run: {
        id: number;
        status: string;
        start_date: string;
        end_date: string;
        initial_cash: number;
        metrics: Metrics | null;
        equity_curve: Point[] | null;
        data_version: string | null;
        engine_version: string | null;
        created_at: string;
    };
    strategy: { id: number; name: string; description: string; version: number };
}

export default function BacktestShow({ run, strategy }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;
    const isRunning = run.status === 'pending' || run.status === 'claimed' || run.status === 'running';

    useEffect(() => {
        if (!isRunning) return;
        const timer = window.setInterval(() => router.reload({ only: ['run'] }), 4000);
        return () => window.clearInterval(timer);
    }, [isRunning]);

    return (
        <>
            <Head title={`回测 · ${strategy.name}`} />
            <AppShell
                user={user}
                current="backtests"
                title={`${strategy.name} · 回测`}
                description={strategy.description}
            >
                <div className="mb-5 flex flex-wrap items-center gap-3">
                    <StatusBadge status={run.status} />
                    <span className="text-sm text-slate-500">
                        {run.start_date} ~ {run.end_date}
                    </span>
                    <span className="text-sm text-slate-500">策略版本 v{strategy.version}</span>
                    <Link
                        href="/backtests"
                        className="ml-auto text-sm font-medium text-emerald-700 hover:text-emerald-800"
                    >
                        返回回测中心
                    </Link>
                </div>

                {isRunning ? (
                    <div className="rounded-2xl border border-amber-200 bg-amber-50 p-8 text-center text-sm text-amber-800">
                        回测正在等待或执行中，页面会自动刷新。
                    </div>
                ) : run.metrics ? (
                    <>
                        <section className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                            <Metric
                                label="累计收益"
                                value={`${run.metrics.total_return_pct?.toFixed(2) ?? '-'}%`}
                                highlight={(run.metrics.total_return_pct ?? 0) > 0}
                            />
                            <Metric
                                label="年化收益"
                                value={`${run.metrics.annualized_return_pct?.toFixed(2) ?? '-'}%`}
                            />
                            <Metric
                                label="最大回撤"
                                value={`${run.metrics.max_drawdown_pct?.toFixed(2) ?? '-'}%`}
                                danger
                            />
                            <Metric label="夏普比率" value={run.metrics.sharpe?.toFixed(2) ?? '-'} />
                            <Metric label="胜率" value={`${run.metrics.win_rate_pct?.toFixed(1) ?? '-'}%`} />
                            <Metric label="盈亏比" value={run.metrics.profit_factor?.toFixed(2) ?? '-'} />
                            <Metric label="交易次数" value={run.metrics.trade_count ?? '-'} />
                            <Metric label="期末权益" value={formatMoney(run.metrics.final_equity ?? 0)} />
                        </section>
                        <EquityChart points={run.equity_curve ?? []} />
                        <div className="mt-5 rounded-2xl border border-slate-200 bg-white p-5 text-sm text-slate-500 shadow-sm">
                            <p>数据版本：{run.data_version ?? '-'}</p>
                            <p className="mt-1">引擎版本：{run.engine_version ?? '-'}</p>
                            <p className="mt-1">历史回测不代表未来收益，结果仅供研究参考。</p>
                        </div>
                    </>
                ) : (
                    <div className="rounded-2xl border border-red-200 bg-red-50 p-6 text-sm text-red-700">
                        回测没有返回指标，可能执行失败。请检查本地 Worker 和行情数据。
                    </div>
                )}
            </AppShell>
        </>
    );
}

function Metric({
    label,
    value,
    highlight = false,
    danger = false,
}: {
    label: string;
    value: string | number;
    highlight?: boolean;
    danger?: boolean;
}) {
    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <p className="text-sm text-slate-500">{label}</p>
            <p
                className={`mt-2 text-2xl font-semibold ${danger ? 'text-red-600' : highlight ? 'text-emerald-700' : 'text-slate-950'}`}
            >
                {value}
            </p>
        </div>
    );
}

function EquityChart({ points }: { points: Point[] }) {
    if (points.length < 2) {
        return (
            <div className="mt-5 rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500 shadow-sm">
                暂无净值曲线。
            </div>
        );
    }
    const width = 1000;
    const height = 260;
    const values = points.map((point) => point.equity);
    const min = Math.min(...values);
    const max = Math.max(...values);
    const span = max - min || 1;
    const path = points
        .map((point, index) => {
            const x = (index / (points.length - 1)) * width;
            const y = height - ((point.equity - min) / span) * (height - 20) - 10;
            return `${index === 0 ? 'M' : 'L'} ${x.toFixed(2)} ${y.toFixed(2)}`;
        })
        .join(' ');

    return (
        <div className="mt-5 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <h2 className="text-base font-semibold text-slate-950">净值曲线</h2>
            <svg viewBox={`0 0 ${width} ${height}`} className="mt-4 w-full" role="img" aria-label="回测净值曲线">
                <line x1="0" y1={height - 10} x2={width} y2={height - 10} stroke="#e2e8f0" />
                <path d={path} fill="none" stroke="#059669" strokeWidth="3" strokeLinejoin="round" />
            </svg>
            <div className="mt-2 flex justify-between text-xs text-slate-400">
                <span>{points[0].date}</span>
                <span>{points[points.length - 1].date}</span>
            </div>
        </div>
    );
}

function formatMoney(cents: number) {
    return `¥${(cents / 100).toLocaleString('zh-CN', { maximumFractionDigits: 0 })}`;
}
