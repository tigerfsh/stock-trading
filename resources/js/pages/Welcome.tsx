import { Head, Link } from '@inertiajs/react';

export default function Welcome() {
    return (
        <>
            <Head title="A 股策略辅助系统" />
            <div className="min-h-screen bg-slate-950 text-white">
                <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-6">
                    <div className="flex items-center gap-3">
                        <span className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500 text-lg font-bold">
                            A
                        </span>
                        <span>
                            <span className="block text-sm font-semibold tracking-wide">策略实验室</span>
                            <span className="block text-xs text-slate-400">A-Share Strategy Lab</span>
                        </span>
                    </div>
                    <nav className="flex items-center gap-3 text-sm">
                        <Link href="/login" className="rounded-lg px-3 py-2 text-slate-300 hover:text-white">
                            登录
                        </Link>
                        <Link
                            href="/register"
                            className="rounded-lg bg-emerald-500 px-4 py-2 font-medium text-slate-950 hover:bg-emerald-400"
                        >
                            免费注册
                        </Link>
                    </nav>
                </header>

                <main className="mx-auto grid max-w-6xl gap-16 px-6 py-20 lg:grid-cols-[1.1fr_0.9fr] lg:py-28">
                    <div>
                        <span className="inline-flex rounded-full border border-emerald-400/30 bg-emerald-400/10 px-3 py-1 text-xs font-medium text-emerald-300">
                            面向 A 股与 ETF 的研究工具
                        </span>
                        <h1 className="mt-6 max-w-3xl text-4xl font-semibold tracking-tight sm:text-6xl">
                            把策略选股、交易计划与回测放进一个系统
                        </h1>
                        <p className="mt-6 max-w-2xl text-lg leading-8 text-slate-300">
                            碎步小阳、上升通道、趋势回踩，结合多因子评分生成 Top
                            20，并为每只标的给出可追溯的买卖与加仓计划。
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <Link
                                href="/register"
                                className="rounded-xl bg-emerald-500 px-6 py-3 text-sm font-semibold text-slate-950 hover:bg-emerald-400"
                            >
                                创建账号
                            </Link>
                            <Link
                                href="/login"
                                className="rounded-xl border border-white/15 px-6 py-3 text-sm font-medium text-slate-200 hover:bg-white/5"
                            >
                                已有账号，去登录
                            </Link>
                        </div>
                        <p className="mt-6 text-xs text-slate-500">
                            仅用于研究与复盘，不接入券商交易，不构成投资建议。
                        </p>
                    </div>

                    <div className="grid content-start gap-4">
                        <Feature title="策略选股" text="内置多种技术形态策略，输出可解释的股票与 ETF 排名。" />
                        <Feature title="交易计划" text="买点区间、止损、分批加仓、减仓与移动止盈规则。" />
                        <Feature title="历史回测" text="日线事件驱动回测，处理 T+1、涨跌停、费用与滑点。" />
                        <Feature title="AI 辅助" text="DeepSeek 只基于系统数据解释结果，不编造行情。" />
                    </div>
                </main>
            </div>
        </>
    );
}

function Feature({ title, text }: { title: string; text: string }) {
    return (
        <div className="rounded-2xl border border-white/10 bg-white/[0.04] p-5">
            <p className="text-sm font-semibold text-white">{title}</p>
            <p className="mt-2 text-sm leading-6 text-slate-400">{text}</p>
        </div>
    );
}
