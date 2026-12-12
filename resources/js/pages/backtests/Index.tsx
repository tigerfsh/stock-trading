import { Form, Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';
import { StatusBadge } from '../screener/Index';

interface StrategyOption {
    id: number;
    name: string;
    description: string;
    version_id: number;
    version: number;
}

interface BacktestItem {
    id: number;
    uuid: string;
    strategy_name: string;
    start_date: string;
    end_date: string;
    initial_cash: number;
    status: string;
    metrics: { total_return_pct?: number; max_drawdown_pct?: number } | null;
    created_at: string;
}

interface Props {
    strategies: StrategyOption[];
    runs: BacktestItem[];
}

export default function BacktestIndex({ strategies, runs }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;

    return (
        <>
            <Head title="回测中心" />
            <AppShell
                user={user}
                current="backtests"
                title="回测中心"
                description="用日线历史数据验证策略；任务由本地 Worker 异步执行。"
            >
                <div className="grid gap-6 xl:grid-cols-[1fr_380px]">
                    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">最近回测</h2>
                        <p className="mt-1 text-sm text-slate-500">
                            完整交易明细保存在本地，线上只展示摘要和净值曲线。
                        </p>

                        {runs.length === 0 ? (
                            <div className="mt-6 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-10 text-center text-sm text-slate-500">
                                还没有回测记录。使用右侧表单创建第一个回测任务。
                            </div>
                        ) : (
                            <div className="mt-5 overflow-hidden rounded-xl border border-slate-200">
                                <table className="w-full text-left text-sm">
                                    <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                                        <tr>
                                            <th className="px-4 py-3 font-medium">策略</th>
                                            <th className="px-4 py-3 font-medium">区间</th>
                                            <th className="px-4 py-3 font-medium">收益</th>
                                            <th className="px-4 py-3 font-medium">状态</th>
                                            <th className="px-4 py-3 text-right font-medium">操作</th>
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-slate-100">
                                        {runs.map((run) => (
                                            <tr key={run.id}>
                                                <td className="px-4 py-3 font-medium text-slate-900">
                                                    {run.strategy_name}
                                                </td>
                                                <td className="px-4 py-3 text-xs text-slate-500">
                                                    {run.start_date} ~ {run.end_date}
                                                </td>
                                                <td className="px-4 py-3">
                                                    {run.metrics?.total_return_pct != null ? (
                                                        <span
                                                            className={
                                                                run.metrics.total_return_pct >= 0
                                                                    ? 'text-emerald-700'
                                                                    : 'text-red-600'
                                                            }
                                                        >
                                                            {run.metrics.total_return_pct.toFixed(2)}%
                                                        </span>
                                                    ) : (
                                                        <span className="text-slate-400">-</span>
                                                    )}
                                                </td>
                                                <td className="px-4 py-3">
                                                    <StatusBadge status={run.status} />
                                                </td>
                                                <td className="px-4 py-3 text-right">
                                                    <Link
                                                        href={`/backtests/${run.id}`}
                                                        className="font-medium text-emerald-700 hover:text-emerald-800"
                                                    >
                                                        查看
                                                    </Link>
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        )}
                    </section>

                    <aside className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">新建回测</h2>
                        <p className="mt-1 text-sm text-slate-500">金额使用分；默认 100,000,000 分 = 100 万元。</p>

                        <Form action="/backtests" method="post" className="mt-5 space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                            策略版本
                                        </label>
                                        <select
                                            name="strategy_version_id"
                                            className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-sm"
                                        >
                                            {strategies.map((strategy) => (
                                                <option key={strategy.version_id} value={strategy.version_id}>
                                                    {strategy.name} · v{strategy.version}
                                                </option>
                                            ))}
                                        </select>
                                    </div>
                                    <div className="grid grid-cols-2 gap-3">
                                        <div>
                                            <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                                开始日期
                                            </label>
                                            <input
                                                name="start_date"
                                                type="date"
                                                required
                                                className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                                结束日期
                                            </label>
                                            <input
                                                name="end_date"
                                                type="date"
                                                required
                                                className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                            />
                                        </div>
                                    </div>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                            初始资金（分）
                                        </label>
                                        <input
                                            name="initial_cash"
                                            type="number"
                                            min={1000}
                                            defaultValue={100000000}
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                        />
                                        {errors.initial_cash && (
                                            <p className="mt-1 text-xs text-red-600">{errors.initial_cash}</p>
                                        )}
                                    </div>
                                    <button
                                        type="submit"
                                        disabled={processing || strategies.length === 0}
                                        className="w-full rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-700 disabled:opacity-50"
                                    >
                                        {processing ? '提交中...' : '创建回测任务'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </aside>
                </div>
            </AppShell>
        </>
    );
}
