import { Form, Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';

interface StrategyOption {
    id: number;
    name: string;
    slug: string;
    description: string;
    asset_scope: string;
    version_id: number;
    version: number;
    version_status: string;
    is_owner: boolean;
}

interface RunItem {
    id: number;
    uuid: string;
    strategy_name: string;
    universe: string;
    top_n: number;
    status: string;
    created_at: string;
}

interface Props {
    strategies: StrategyOption[];
    runs: RunItem[];
    workerOnline: boolean;
}

export default function ScreenerIndex({ strategies, runs, workerOnline }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;

    return (
        <>
            <Head title="策略选股" />
            <AppShell
                user={user}
                current="screener"
                title="策略选股"
                description="基于日线行情运行内置策略，生成可解释的 Top N 推荐与交易计划。"
            >
                <div className="grid gap-6 xl:grid-cols-[1fr_380px]">
                    <section className="space-y-4">
                        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                            <div className="flex items-start justify-between gap-4">
                                <div>
                                    <h2 className="text-base font-semibold text-slate-950">最近扫描</h2>
                                    <p className="mt-1 text-sm text-slate-500">
                                        每次扫描都会记录策略版本、数据版本和引擎版本。
                                    </p>
                                </div>
                                <span
                                    className={`rounded-full px-3 py-1 text-xs font-medium ${
                                        workerOnline ? 'bg-emerald-50 text-emerald-700' : 'bg-amber-50 text-amber-700'
                                    }`}
                                >
                                    Worker {workerOnline ? '在线' : '离线'}
                                </span>
                            </div>

                            {runs.length === 0 ? (
                                <div className="mt-6 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-8 text-center text-sm text-slate-500">
                                    还没有扫描记录。使用右侧表单创建第一个选股任务。
                                </div>
                            ) : (
                                <div className="mt-5 overflow-hidden rounded-xl border border-slate-200">
                                    <table className="w-full text-left text-sm">
                                        <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                                            <tr>
                                                <th className="px-4 py-3 font-medium">策略</th>
                                                <th className="px-4 py-3 font-medium">资产池</th>
                                                <th className="px-4 py-3 font-medium">状态</th>
                                                <th className="px-4 py-3 text-right font-medium">操作</th>
                                            </tr>
                                        </thead>
                                        <tbody className="divide-y divide-slate-100">
                                            {runs.map((run) => (
                                                <tr key={run.id}>
                                                    <td className="px-4 py-3">
                                                        <p className="font-medium text-slate-900">
                                                            {run.strategy_name}
                                                        </p>
                                                        <p className="text-xs text-slate-400">Top {run.top_n}</p>
                                                    </td>
                                                    <td className="px-4 py-3 text-slate-600">
                                                        {labelUniverse(run.universe)}
                                                    </td>
                                                    <td className="px-4 py-3">
                                                        <StatusBadge status={run.status} />
                                                    </td>
                                                    <td className="px-4 py-3 text-right">
                                                        <Link
                                                            href={`/screener/runs/${run.id}`}
                                                            className="text-sm font-medium text-emerald-700 hover:text-emerald-800"
                                                        >
                                                            查看结果
                                                        </Link>
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                            )}
                        </div>

                        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                            <h2 className="text-base font-semibold text-slate-950">内置策略</h2>
                            <div className="mt-4 grid gap-3 md:grid-cols-3">
                                {strategies.map((strategy) => (
                                    <div
                                        key={strategy.id}
                                        className="rounded-xl border border-slate-200 bg-slate-50 p-4"
                                    >
                                        <div className="flex items-center justify-between gap-2">
                                            <p className="text-sm font-semibold text-slate-900">{strategy.name}</p>
                                            <span className="rounded bg-white px-1.5 py-0.5 text-[10px] font-medium text-slate-500">
                                                v{strategy.version}
                                            </span>
                                        </div>
                                        <p className="mt-2 text-xs leading-5 text-slate-500">{strategy.description}</p>
                                        {strategy.version_status === 'draft' && strategy.is_owner && (
                                            <Form
                                                action={`/strategies/${strategy.version_id}/publish`}
                                                method="post"
                                                className="mt-3"
                                            >
                                                {({ processing }) => (
                                                    <button
                                                        type="submit"
                                                        disabled={processing}
                                                        className="rounded-lg bg-amber-500 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-600 disabled:opacity-50"
                                                    >
                                                        {processing ? '发布中...' : '人工确认并发布草稿'}
                                                    </button>
                                                )}
                                            </Form>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </div>
                    </section>

                    <aside className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">运行扫描</h2>
                        <p className="mt-1 text-sm text-slate-500">
                            {workerOnline
                                ? '任务会由本地 Worker 自动领取。'
                                : 'Worker 离线时任务会保持等待，不影响创建。'}
                        </p>

                        <Form action="/screener/run" method="post" className="mt-5 space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                            策略版本
                                        </label>
                                        <select
                                            name="strategy_version_id"
                                            className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                        >
                                            {strategies.map((strategy) => (
                                                <option key={strategy.version_id} value={strategy.version_id}>
                                                    {strategy.name} · v{strategy.version}
                                                    {strategy.version_status === 'draft' ? ' · 草稿' : ''}
                                                </option>
                                            ))}
                                        </select>
                                        {errors.strategy_version_id && (
                                            <p className="mt-1 text-xs text-red-600">{errors.strategy_version_id}</p>
                                        )}
                                    </div>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                            资产池
                                        </label>
                                        <select
                                            name="universe"
                                            defaultValue="all"
                                            className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                        >
                                            <option value="all">股票 + ETF</option>
                                            <option value="stock">仅股票</option>
                                            <option value="etf">仅 ETF</option>
                                        </select>
                                    </div>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">
                                            返回数量
                                        </label>
                                        <input
                                            name="top_n"
                                            type="number"
                                            min={1}
                                            max={100}
                                            defaultValue={20}
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                        />
                                        {errors.top_n && <p className="mt-1 text-xs text-red-600">{errors.top_n}</p>}
                                    </div>
                                    <button
                                        type="submit"
                                        disabled={processing || strategies.length === 0}
                                        className="w-full rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-700 disabled:opacity-50"
                                    >
                                        {processing ? '提交中...' : '创建扫描任务'}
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

export function StatusBadge({ status }: { status: string }) {
    const styles: Record<string, string> = {
        pending: 'bg-amber-50 text-amber-700',
        claimed: 'bg-sky-50 text-sky-700',
        running: 'bg-sky-50 text-sky-700',
        completed: 'bg-emerald-50 text-emerald-700',
        failed: 'bg-red-50 text-red-700',
    };
    return (
        <span
            className={`rounded-full px-2.5 py-1 text-xs font-medium ${styles[status] ?? 'bg-slate-100 text-slate-600'}`}
        >
            {status}
        </span>
    );
}

function labelUniverse(universe: string) {
    if (universe === 'stock') return '股票';
    if (universe === 'etf') return 'ETF';
    return '股票 + ETF';
}
