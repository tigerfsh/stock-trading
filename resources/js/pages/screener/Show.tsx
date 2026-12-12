import { Head, Link, router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';
import { StatusBadge } from './Index';

interface Instrument {
    id: number;
    code: string;
    exchange: string;
    name: string;
    asset_type: string;
    industry: string | null;
    change_pct: number;
}

interface Recommendation {
    id: number;
    rank: number;
    total_score: number;
    factor_scores: Record<string, number>;
    reason: { summary?: string; matched?: string[] };
    risk: { items?: { level: string; text: string }[] };
    current_price: number;
    entry_low: number;
    entry_high: number;
    stop_loss: number;
    plan: {
        targets?: number[];
        risk_reward?: number;
        levels?: { level_type: string; price: number; position_pct: number; condition: string }[];
        notes?: string[];
    };
    instrument: Instrument;
}

interface Run {
    id: number;
    status: string;
    universe: string;
    top_n: number;
    summary: { matched?: number; evaluated?: number; as_of_date?: string } | null;
    data_version: string | null;
    engine_version: string | null;
    created_at: string;
}

interface Props {
    run: Run;
    strategy: { id: number; name: string; description: string; version: number };
    recommendations: Recommendation[];
}

export default function ScreenerShow({ run, strategy, recommendations }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;
    const isRunning = run.status === 'pending' || run.status === 'claimed' || run.status === 'running';

    useEffect(() => {
        if (!isRunning) return;
        const timer = window.setInterval(() => router.reload({ only: ['run', 'recommendations'] }), 4000);
        return () => window.clearInterval(timer);
    }, [isRunning]);

    return (
        <>
            <Head title={`${strategy.name} · 扫描结果`} />
            <AppShell
                user={user}
                current="screener"
                title={`${strategy.name} · Top ${run.top_n}`}
                description={strategy.description}
            >
                <div className="mb-5 flex flex-wrap items-center gap-3">
                    <StatusBadge status={run.status} />
                    <span className="text-sm text-slate-500">策略版本 v{strategy.version}</span>
                    {run.data_version && <span className="text-sm text-slate-500">数据 {run.data_version}</span>}
                    {run.engine_version && <span className="text-sm text-slate-500">引擎 {run.engine_version}</span>}
                    <Link
                        href="/screener"
                        className="ml-auto text-sm font-medium text-emerald-700 hover:text-emerald-800"
                    >
                        返回选股
                    </Link>
                </div>

                {isRunning && (
                    <div className="mb-5 rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800">
                        任务正在等待或执行中。页面会自动刷新，也可以稍后回来查看。
                    </div>
                )}

                {run.status === 'completed' && (
                    <div className="mb-5 grid gap-3 sm:grid-cols-3">
                        <MiniStat label="评估标的" value={run.summary?.evaluated ?? '-'} />
                        <MiniStat label="策略命中" value={run.summary?.matched ?? '-'} />
                        <MiniStat label="最终返回" value={recommendations.length} />
                    </div>
                )}

                {recommendations.length === 0 ? (
                    <div className="rounded-2xl border border-dashed border-slate-300 bg-white p-10 text-center">
                        <p className="text-sm font-medium text-slate-700">
                            {isRunning ? '等待扫描结果' : '本次扫描没有产生推荐'}
                        </p>
                        <p className="mt-1 text-sm text-slate-500">
                            {isRunning
                                ? '本地 Worker 完成计算后，结果会出现在这里。'
                                : '可以尝试调整策略参数或资产池。'}
                        </p>
                    </div>
                ) : (
                    <div className="space-y-3">
                        {recommendations.map((item) => (
                            <RecommendationCard key={item.id} item={item} />
                        ))}
                    </div>
                )}
            </AppShell>
        </>
    );
}

function RecommendationCard({ item }: { item: Recommendation }) {
    return (
        <details className="group rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <summary className="cursor-pointer list-none">
                <div className="flex flex-wrap items-center gap-4">
                    <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-slate-900 text-sm font-semibold text-white">
                        {item.rank}
                    </span>
                    <div className="min-w-[180px]">
                        <div className="flex items-center gap-2">
                            <Link
                                href={`/instruments/${item.instrument.id}`}
                                className="font-semibold text-slate-950 hover:text-emerald-700"
                            >
                                {item.instrument.name}
                            </Link>
                            <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] uppercase text-slate-500">
                                {item.instrument.asset_type}
                            </span>
                        </div>
                        <p className="mt-0.5 text-xs text-slate-500">
                            {item.instrument.code} · {item.instrument.exchange} · {item.instrument.industry ?? '未分类'}
                        </p>
                    </div>
                    <div className="grid grid-cols-3 gap-5 text-sm">
                        <PriceBlock label="现价" value={item.current_price} />
                        <PriceBlock label="买入区间" value={`${yuan(item.entry_low)} ~ ${yuan(item.entry_high)}`} />
                        <PriceBlock label="止损" value={yuan(item.stop_loss)} danger />
                    </div>
                    <div className="ml-auto text-right">
                        <p className="text-2xl font-semibold text-slate-950">{item.total_score.toFixed(1)}</p>
                        <p className="text-xs text-slate-400">综合分</p>
                    </div>
                    <span className="text-xs text-slate-400 group-open:rotate-180">⌄</span>
                </div>
            </summary>

            <div className="mt-5 grid gap-5 border-t border-slate-100 pt-5 xl:grid-cols-[1.1fr_0.9fr]">
                <div>
                    <h3 className="text-sm font-semibold text-slate-900">入选原因</h3>
                    <p className="mt-2 text-sm text-slate-600">{item.reason.summary}</p>
                    <ul className="mt-3 space-y-1.5">
                        {(item.reason.matched ?? []).map((reason) => (
                            <li key={reason} className="flex gap-2 text-sm text-slate-600">
                                <span className="text-emerald-600">✓</span>
                                {reason}
                            </li>
                        ))}
                    </ul>

                    <h3 className="mt-5 text-sm font-semibold text-slate-900">因子得分</h3>
                    <div className="mt-3 grid grid-cols-5 gap-2">
                        {Object.entries(item.factor_scores).map(([name, score]) => (
                            <div key={name} className="rounded-lg bg-slate-50 p-2 text-center">
                                <p className="text-[10px] uppercase text-slate-400">{name}</p>
                                <p className="mt-1 text-sm font-semibold text-slate-800">{score.toFixed(0)}</p>
                            </div>
                        ))}
                    </div>
                </div>

                <div>
                    <h3 className="text-sm font-semibold text-slate-900">交易计划</h3>
                    <div className="mt-3 space-y-2">
                        {(item.plan.levels ?? []).map((level, index) => (
                            <div
                                key={`${level.level_type}-${index}`}
                                className="flex items-center gap-3 rounded-lg bg-slate-50 px-3 py-2"
                            >
                                <span className="w-10 text-[10px] font-medium uppercase text-slate-400">
                                    {level.level_type}
                                </span>
                                <span className="text-sm font-semibold text-slate-900">{yuan(level.price)}</span>
                                <span className="ml-auto text-xs text-slate-400">
                                    {(level.position_pct * 100).toFixed(0)}%
                                </span>
                            </div>
                        ))}
                    </div>
                    <p className="mt-3 text-xs text-slate-500">
                        目标位：{(item.plan.targets ?? []).map((price) => yuan(price)).join(' / ')}。风险收益比约{' '}
                        {item.plan.risk_reward ?? '-'}。
                    </p>

                    <div className="mt-4 space-y-1.5">
                        {(item.risk.items ?? []).map((risk) => (
                            <p key={risk.text} className="text-xs text-amber-700">
                                ⚠ {risk.text}
                            </p>
                        ))}
                    </div>
                </div>
            </div>
        </details>
    );
}

function MiniStat({ label, value }: { label: string; value: string | number }) {
    return (
        <div className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
            <p className="text-xs text-slate-500">{label}</p>
            <p className="mt-1 text-xl font-semibold text-slate-950">{value}</p>
        </div>
    );
}

function PriceBlock({ label, value, danger = false }: { label: string; value: string | number; danger?: boolean }) {
    return (
        <div>
            <p className="text-[10px] text-slate-400">{label}</p>
            <p className={`mt-0.5 font-semibold ${danger ? 'text-red-600' : 'text-slate-900'}`}>
                {typeof value === 'number' ? yuan(value) : value}
            </p>
        </div>
    );
}

function yuan(value: number) {
    return (value / 100).toFixed(2);
}
