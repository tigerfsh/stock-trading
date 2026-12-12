import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { AuthUser, SharedProps } from '../types';

interface AppShellProps {
    user: AuthUser;
    current: string;
    title: string;
    description?: string;
    children: ReactNode;
}

const navigation: { href: string; label: string; key: string; disabled?: boolean }[] = [
    { href: '/dashboard', label: '仪表盘', key: 'dashboard' },
    { href: '/portfolios', label: '我的组合', key: 'portfolios' },
    { href: '/screener', label: '策略选股', key: 'screener' },
    { href: '/backtests', label: '回测中心', key: 'backtests' },
    { href: '/ai-assistant', label: 'AI 助手', key: 'ai' },
];

export default function AppShell({ user, current, title, description, children }: AppShellProps) {
    const { status } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-slate-50 text-slate-950">
            <div className="mx-auto flex min-h-screen max-w-[1440px]">
                <aside className="hidden w-64 shrink-0 flex-col border-r border-slate-200 bg-white px-4 py-5 lg:flex">
                    <Link href="/dashboard" className="mb-8 flex items-center gap-3 px-2">
                        <span className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-600 text-lg font-bold text-white">
                            A
                        </span>
                        <span>
                            <span className="block text-sm font-semibold tracking-wide text-slate-950">策略实验室</span>
                            <span className="block text-xs text-slate-500">A-Share Strategy Lab</span>
                        </span>
                    </Link>

                    <nav className="flex flex-1 flex-col gap-1">
                        {navigation.map((item) =>
                            item.disabled ? (
                                <span
                                    key={item.key}
                                    className="flex items-center justify-between rounded-lg px-3 py-2 text-sm text-slate-400"
                                >
                                    {item.label}
                                    <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium uppercase">
                                        后续
                                    </span>
                                </span>
                            ) : (
                                <Link
                                    key={item.key}
                                    href={item.href}
                                    className={`rounded-lg px-3 py-2 text-sm font-medium transition ${
                                        current === item.key
                                            ? 'bg-emerald-50 text-emerald-700'
                                            : 'text-slate-600 hover:bg-slate-50 hover:text-slate-950'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            ),
                        )}
                    </nav>

                    <div className="rounded-xl border border-slate-200 bg-slate-50 p-3">
                        <p className="text-xs font-medium text-slate-500">当前用户</p>
                        <p className="mt-1 truncate text-sm font-semibold text-slate-900">{user.name}</p>
                        <p className="truncate text-xs text-slate-500">{user.email}</p>
                        <Form action="/logout" method="post" className="mt-3">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-50"
                                    disabled={processing}
                                >
                                    退出登录
                                </button>
                            )}
                        </Form>
                    </div>
                </aside>

                <main className="min-w-0 flex-1">
                    <header className="border-b border-slate-200 bg-white px-5 py-4 lg:px-8">
                        <div className="flex items-center justify-between gap-4">
                            <div>
                                <h1 className="text-xl font-semibold tracking-tight text-slate-950">{title}</h1>
                                {description && <p className="mt-1 text-sm text-slate-500">{description}</p>}
                            </div>
                            <span className="hidden rounded-full border border-emerald-200 bg-emerald-50 px-3 py-1 text-xs font-medium text-emerald-700 sm:inline-flex">
                                设计阶段 · V1
                            </span>
                        </div>
                    </header>

                    {typeof status === 'string' && status.length > 0 && (
                        <div className="mx-5 mt-5 rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800 lg:mx-8">
                            {status}
                        </div>
                    )}

                    <div className="px-5 py-6 lg:px-8 lg:py-8">{children}</div>
                </main>
            </div>
        </div>
    );
}
