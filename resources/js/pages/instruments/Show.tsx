import { Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';

interface Bar {
    trade_date: string;
    open: number;
    high: number;
    low: number;
    close: number;
    volume: number;
    amount: number;
}

interface Props {
    instrument: {
        id: number;
        code: string;
        exchange: string;
        asset_type: string;
        name: string;
        industry: string | null;
        status: string;
        latest_price: number;
        change_pct: number;
    };
    bars: Bar[];
}

export default function InstrumentShow({ instrument, bars }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;

    return (
        <>
            <Head title={`${instrument.name} · ${instrument.code}`} />
            <AppShell
                user={user}
                current="screener"
                title={`${instrument.name} · ${instrument.code}`}
                description={`${instrument.exchange} · ${instrument.asset_type === 'etf' ? 'ETF' : 'A 股'} · ${instrument.industry ?? '未分类'}`}
            >
                <div className="mb-5 flex items-center justify-between">
                    <Link href="/screener" className="text-sm font-medium text-emerald-700 hover:text-emerald-800">
                        ← 返回策略选股
                    </Link>
                    <div className="text-right">
                        <p className="text-2xl font-semibold text-slate-950">{yuan(instrument.latest_price)}</p>
                        <p className={`text-xs ${instrument.change_pct >= 0 ? 'text-emerald-700' : 'text-red-600'}`}>
                            {instrument.change_pct >= 0 ? '+' : ''}
                            {instrument.change_pct.toFixed(2)}%
                        </p>
                    </div>
                </div>

                <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                    <div className="flex items-center justify-between">
                        <h2 className="text-base font-semibold text-slate-950">近 120 日日线</h2>
                        <span className="text-xs text-slate-400">数据来自线上行情快照</span>
                    </div>
                    {bars.length < 2 ? (
                        <div className="mt-5 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-10 text-center text-sm text-slate-500">
                            暂无日线数据。请先在策略选股页触发“同步行情快照”。
                        </div>
                    ) : (
                        <PriceChart bars={bars} />
                    )}
                </section>

                <section className="mt-5 grid gap-4 sm:grid-cols-4">
                    <Info label="最新收盘" value={yuan(bars.at(-1)?.close ?? instrument.latest_price)} />
                    <Info label="区间最高" value={yuan(Math.max(...bars.map((bar) => bar.high)))} />
                    <Info label="区间最低" value={yuan(Math.min(...bars.map((bar) => bar.low)))} />
                    <Info label="最新成交额" value={formatMoney(bars.at(-1)?.amount ?? 0)} />
                </section>
            </AppShell>
        </>
    );
}

function PriceChart({ bars }: { bars: Bar[] }) {
    const width = 1000;
    const height = 300;
    const closes = bars.map((bar) => bar.close);
    const min = Math.min(...bars.map((bar) => bar.low));
    const max = Math.max(...bars.map((bar) => bar.high));
    const span = max - min || 1;
    const path = closes
        .map((close, index) => {
            const x = (index / (closes.length - 1)) * width;
            const y = height - ((close - min) / span) * (height - 30) - 15;
            return `${index === 0 ? 'M' : 'L'} ${x.toFixed(2)} ${y.toFixed(2)}`;
        })
        .join(' ');

    return (
        <div className="mt-4">
            <svg viewBox={`0 0 ${width} ${height}`} className="w-full" role="img" aria-label="日线收盘价曲线">
                <line x1="0" y1={height - 15} x2={width} y2={height - 15} stroke="#e2e8f0" />
                <path d={path} fill="none" stroke="#0f766e" strokeWidth="2.5" strokeLinejoin="round" />
            </svg>
            <div className="mt-2 flex justify-between text-xs text-slate-400">
                <span>{bars[0].trade_date}</span>
                <span>{bars[bars.length - 1].trade_date}</span>
            </div>
        </div>
    );
}

function Info({ label, value }: { label: string; value: string }) {
    return (
        <div className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
            <p className="text-xs text-slate-500">{label}</p>
            <p className="mt-1 text-lg font-semibold text-slate-950">{value}</p>
        </div>
    );
}

function yuan(cents: number) {
    return `¥${(cents / 100).toFixed(2)}`;
}

function formatMoney(cents: number) {
    return `¥${(cents / 100).toLocaleString('zh-CN', { maximumFractionDigits: 0 })}`;
}
