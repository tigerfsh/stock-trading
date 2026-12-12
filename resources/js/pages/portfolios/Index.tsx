import { Form, Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';

interface Portfolio {
    id: number;
    name: string;
    description: string | null;
    holding_count: number;
    created_at: string;
}

interface Props {
    portfolios: Portfolio[];
}

export default function PortfolioIndex({ portfolios }: Props) {
    const { auth } = usePage<SharedProps>().props;
    const user = auth.user!;

    return (
        <>
            <Head title="我的组合" />
            <AppShell
                user={user}
                current="portfolios"
                title="我的组合"
                description="用组合隔离不同策略、资金用途或观察范围。"
            >
                <div className="grid gap-6 xl:grid-cols-[1fr_380px]">
                    <section className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <div className="flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold text-slate-950">组合列表</h2>
                                <p className="mt-1 text-sm text-slate-500">当前共有 {portfolios.length} 个组合。</p>
                            </div>
                        </div>

                        {portfolios.length === 0 ? (
                            <div className="mt-6 rounded-xl border border-dashed border-slate-300 bg-slate-50 p-10 text-center">
                                <p className="text-sm font-medium text-slate-700">还没有组合</p>
                                <p className="mt-1 text-sm text-slate-500">使用右侧表单创建第一个组合。</p>
                            </div>
                        ) : (
                            <div className="mt-5 overflow-hidden rounded-xl border border-slate-200">
                                <table className="w-full text-left text-sm">
                                    <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                                        <tr>
                                            <th className="px-4 py-3 font-medium">组合</th>
                                            <th className="px-4 py-3 font-medium">说明</th>
                                            <th className="px-4 py-3 text-right font-medium">编号</th>
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-slate-100">
                                        {portfolios.map((portfolio) => (
                                            <tr key={portfolio.id}>
                                                <td className="px-4 py-3">
                                                    <Link
                                                        href={`/portfolios/${portfolio.id}`}
                                                        className="font-medium text-slate-900 hover:text-emerald-700"
                                                    >
                                                        {portfolio.name}
                                                    </Link>
                                                    <p className="text-xs text-slate-400">
                                                        {portfolio.holding_count} 个持仓
                                                    </p>
                                                </td>
                                                <td className="px-4 py-3 text-slate-500">
                                                    {portfolio.description || '暂无描述'}
                                                </td>
                                                <td className="px-4 py-3 text-right text-xs text-slate-400">
                                                    #{portfolio.id}
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        )}
                    </section>

                    <aside className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">新建组合</h2>
                        <p className="mt-1 text-sm text-slate-500">组合名称在当前账号内唯一。</p>

                        <Form action="/portfolios" method="post" className="mt-5 space-y-4">
                            {({ errors, processing, recentlySuccessful }) => (
                                <>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">名称</label>
                                        <input
                                            name="name"
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="例如：小阳趋势观察"
                                        />
                                        {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                                    </div>
                                    <div>
                                        <label className="mb-1.5 block text-sm font-medium text-slate-700">说明</label>
                                        <textarea
                                            name="description"
                                            rows={4}
                                            className="w-full resize-none rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="这个组合主要用来跟踪什么？"
                                        />
                                        {errors.description && (
                                            <p className="mt-1 text-xs text-red-600">{errors.description}</p>
                                        )}
                                    </div>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-700 disabled:opacity-50"
                                    >
                                        {processing ? '创建中...' : '创建组合'}
                                    </button>
                                    {recentlySuccessful && <p className="text-xs text-emerald-700">组合创建成功。</p>}
                                </>
                            )}
                        </Form>
                    </aside>
                </div>
            </AppShell>
        </>
    );
}
