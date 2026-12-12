import { Form, Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';

interface Holding {
    id: number;
    quantity: number;
    available_quantity: number;
    average_cost: number;
    opened_at: string | null;
    market_value: number;
    cost_value: number;
    profit: number;
    profit_pct: number;
    diagnosis: {
        action: string;
        tone: string;
        reason: string;
        stop_loss: number | null;
        entry_low: number | null;
        entry_high: number | null;
    };
    instrument: {
        id: number;
        code: string;
        exchange: string;
        name: string;
        asset_type: string;
        latest_price: number;
        change_pct: number;
    };
}

interface Props {
    portfolio: { id: number; name: string; description: string | null; created_at: string };
    holdings: Holding[];
    totalCost: number;
    totalMarketValue: number;
    totalProfit: number;
}

export default function PortfolioShow({ portfolio, holdings, totalCost, totalMarketValue, totalProfit }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;

    return (
        <>
            <Head title={portfolio.name} />
            <AppShell
                user={user}
                current="portfolios"
                title={portfolio.name}
                description={portfolio.description ?? '组合持仓与风险观察。'}
            >
                <div className="mb-5 flex items-center justify-between">
                    <Link href="/portfolios" className="text-sm font-medium text-emerald-700 hover:text-emerald-800">
                        ← 返回组合列表
                    </Link>
                    <span className="text-xs text-slate-400">#{portfolio.id}</span>
                </div>

                <section className="grid gap-4 sm:grid-cols-3">
                    <Summary label="市值" value={yuan(totalMarketValue)} />
                    <Summary label="成本" value={yuan(totalCost)} />
                    <Summary label="浮动盈亏" value={yuan(totalProfit)} positive={totalProfit >= 0} />
                </section>

                <div className="mt-6 grid gap-6 xl:grid-cols-[1fr_360px]">
                    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">持仓列表</h2>
                        {holdings.length === 0 ? (
                            <div className="mt-5 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-10 text-center text-sm text-slate-500">
                                暂无持仓。行情同步后，可通过右侧表单录入代码、数量和成本。
                            </div>
                        ) : (
                            <div className="mt-5 overflow-hidden rounded-xl border border-slate-200">
                                <table className="w-full text-left text-sm">
                                    <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                                        <tr>
                                            <th className="px-4 py-3 font-medium">标的</th>
                                            <th className="px-4 py-3 font-medium">数量</th>
                                            <th className="px-4 py-3 font-medium">成本</th>
                                            <th className="px-4 py-3 font-medium">现价</th>
                                            <th className="px-4 py-3 font-medium">市值</th>
                                            <th className="px-4 py-3 font-medium">诊断</th>
                                            <th className="px-4 py-3 font-medium">诊断</th>
                                            <th className="px-4 py-3 text-right font-medium">浮盈亏</th>
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-slate-100">
                                        {holdings.map((holding) => (
                                            <tr key={holding.id}>
                                                <td className="px-4 py-3">
                                                    <p className="font-medium text-slate-900">
                                                        {holding.instrument.name}
                                                    </p>
                                                    <p className="text-xs text-slate-400">
                                                        {holding.instrument.code} · {holding.instrument.asset_type}
                                                    </p>
                                                </td>
                                                <td className="px-4 py-3 text-slate-600">{holding.quantity}</td>
                                                <td className="px-4 py-3 text-slate-600">
                                                    {yuan(holding.average_cost)}
                                                </td>
                                                <td className="px-4 py-3 text-slate-600">
                                                    {yuan(holding.instrument.latest_price)}
                                                </td>
                                                <td className="px-4 py-3 text-slate-600">
                                                    {yuan(holding.market_value)}
                                                </td>
                                                <td className="px-4 py-3">
                                                    <DiagnosisBadge
                                                        tone={holding.diagnosis.tone}
                                                        action={holding.diagnosis.action}
                                                    />
                                                    <p className="mt-1 max-w-[220px] text-xs text-slate-500">
                                                        {holding.diagnosis.reason}
                                                    </p>
                                                    {holding.diagnosis.stop_loss && (
                                                        <p className="mt-1 text-[11px] text-slate-400">
                                                            止损 {yuan(holding.diagnosis.stop_loss)}
                                                        </p>
                                                    )}
                                                </td>
                                                <td
                                                    className={`px-4 py-3 text-right font-medium ${holding.profit >= 0 ? 'text-emerald-700' : 'text-red-600'}`}
                                                >
                                                    {yuan(holding.profit)}
                                                    <p className="text-[11px] font-normal">
                                                        {holding.profit_pct.toFixed(2)}%
                                                    </p>
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        )}
                    </section>

                    <aside className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">录入持仓</h2>
                        <p className="mt-1 text-sm text-slate-500">
                            需先在行情数据中存在该标的。成本按元输入，系统会转为分存储。
                        </p>
                        <Form action={`/portfolios/${portfolio.id}/holdings`} method="post" className="mt-5 space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <Field label="证券代码" error={errors.code}>
                                        <input
                                            name="code"
                                            required
                                            placeholder="例如 600001"
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                        />
                                    </Field>
                                    <Field label="数量（股/份）" error={errors.quantity}>
                                        <input
                                            name="quantity"
                                            type="number"
                                            min={100}
                                            step={100}
                                            required
                                            placeholder="100"
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                        />
                                    </Field>
                                    <Field label="平均成本（元）" error={errors.average_cost}>
                                        <input
                                            name="average_cost"
                                            type="number"
                                            min={0.01}
                                            step={0.01}
                                            required
                                            placeholder="12.34"
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm"
                                        />
                                    </Field>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-700 disabled:opacity-50"
                                    >
                                        {processing ? '保存中...' : '保存持仓'}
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

function DiagnosisBadge({ tone, action }: { tone: string; action: string }) {
    const styles: Record<string, string> = {
        positive: 'bg-emerald-50 text-emerald-700',
        warn: 'bg-amber-50 text-amber-700',
        danger: 'bg-red-50 text-red-700',
        neutral: 'bg-slate-100 text-slate-600',
    };
    return (
        <span className={`rounded-full px-2.5 py-1 text-xs font-medium ${styles[tone] ?? styles.neutral}`}>
            {action}
        </span>
    );
}

function Summary({ label, value, positive }: { label: string; value: string; positive?: boolean }) {
    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <p className="text-sm text-slate-500">{label}</p>
            <p
                className={`mt-2 text-2xl font-semibold ${positive === undefined ? 'text-slate-950' : positive ? 'text-emerald-700' : 'text-red-600'}`}
            >
                {value}
            </p>
        </div>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <div>
            <label className="mb-1.5 block text-sm font-medium text-slate-700">{label}</label>
            {children}
            {error && <p className="mt-1 text-xs text-red-600">{error}</p>}
        </div>
    );
}

function yuan(cents: number) {
    return `¥${(cents / 100).toLocaleString('zh-CN', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}
