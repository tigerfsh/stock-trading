import { Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../layouts/AppShell';
import type { SharedProps } from '../types';

interface PortfolioSummary {
    id: number;
    name: string;
    description: string | null;
}

interface LatestRun {
    id: number;
    name: string;
    status: string;
}

interface Props {
    portfolioCount: number;
    recentPortfolios: PortfolioSummary[];
    runCount: number;
    pendingJobs: number;
    latestRecommendations: number;
    latestRun: LatestRun | null;
    workerOnline: boolean;
}

export default function Dashboard({
    portfolioCount,
    recentPortfolios,
    runCount,
    pendingJobs,
    latestRecommendations,
    latestRun,
    workerOnline,
}: Props) {
    const { auth } = usePage<SharedProps>().props;
    const user = auth.user!;

    return (
        <>
            <Head title="仪表盘" />
            <AppShell
                user={user}
                current="dashboard"
                title="仪表盘"
                description="系统基础骨架已就绪，后续逐步接入行情、策略与回测。"
            >
                <section className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                    <StatCard label="我的组合" value={portfolioCount} hint="组合数量" />
                    <StatCard
                        label="最近推荐"
                        value={latestRecommendations}
                        hint={latestRun ? latestRun.name : '尚未运行策略'}
                    />
                    <StatCard label="累计扫描" value={runCount} hint={`${pendingJobs} 个任务等待执行`} />
                    <StatCard label="本地 Worker" value={workerOnline ? '在线' : '离线'} hint="本地任务执行状态" />
                </section>

                <section className="mt-6 grid gap-6 xl:grid-cols-[1.2fr_0.8fr]">
                    <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <div className="flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold text-slate-950">最近组合</h2>
                                <p className="mt-1 text-sm text-slate-500">组合用于隔离不同策略或资金用途的持仓。</p>
                            </div>
                            <Link
                                href="/portfolios"
                                className="rounded-lg bg-slate-900 px-3 py-2 text-xs font-medium text-white hover:bg-slate-700"
                            >
                                管理组合
                            </Link>
                        </div>

                        {recentPortfolios.length === 0 ? (
                            <div className="mt-6 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-8 text-center">
                                <p className="text-sm font-medium text-slate-700">还没有组合</p>
                                <p className="mt-1 text-sm text-slate-500">
                                    先创建一个组合，后续可录入持仓并运行诊断。
                                </p>
                                <Link
                                    href="/portfolios"
                                    className="mt-4 inline-flex rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-700"
                                >
                                    创建第一个组合
                                </Link>
                            </div>
                        ) : (
                            <ul className="mt-4 divide-y divide-slate-100">
                                {recentPortfolios.map((portfolio) => (
                                    <li key={portfolio.id} className="flex items-center justify-between py-3">
                                        <div>
                                            <p className="text-sm font-medium text-slate-900">{portfolio.name}</p>
                                            <p className="text-xs text-slate-500">
                                                {portfolio.description || '暂无描述'}
                                            </p>
                                        </div>
                                        <span className="rounded-full bg-slate-100 px-2.5 py-1 text-xs text-slate-600">
                                            #{portfolio.id}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>

                    <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">建设进度</h2>
                        <ol className="mt-4 space-y-4">
                            <ProgressItem done title="设计文档基线" text="产品、架构、数据与 AI 边界已落地" />
                            <ProgressItem done title="多用户基础骨架" text="注册、登录、会话与用户隔离" />
                            <ProgressItem done title="行情数据底座" text="本地量化库、示例 A 股/ETF 日线与数据快照" />
                            <ProgressItem done title="策略与回测" text="三个内置策略、Top N、交易计划与日线回测" />
                            <ProgressItem title="AI 与图片识别" text="DeepSeek 助手已接入，截图识别进入 V2" />
                        </ol>
                    </div>
                </section>
            </AppShell>
        </>
    );
}

function StatCard({ label, value, hint }: { label: string; value: string | number; hint: string }) {
    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
            <p className="text-sm font-medium text-slate-500">{label}</p>
            <p className="mt-3 text-3xl font-semibold tracking-tight text-slate-950">{value}</p>
            <p className="mt-2 text-xs text-slate-500">{hint}</p>
        </div>
    );
}

function ProgressItem({ done = false, title, text }: { done?: boolean; title: string; text: string }) {
    return (
        <li className="flex gap-3">
            <span
                className={`mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-bold ${
                    done ? 'bg-emerald-600 text-white' : 'border border-slate-300 bg-white text-slate-400'
                }`}
            >
                {done ? '✓' : '·'}
            </span>
            <div>
                <p className={`text-sm font-medium ${done ? 'text-slate-900' : 'text-slate-600'}`}>{title}</p>
                <p className="mt-0.5 text-xs text-slate-500">{text}</p>
            </div>
        </li>
    );
}
