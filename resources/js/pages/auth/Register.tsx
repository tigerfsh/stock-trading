import { Form, Head, Link } from '@inertiajs/react';

export default function Register() {
    return (
        <>
            <Head title="注册" />
            <div className="flex min-h-screen items-center justify-center bg-slate-950 px-4 py-12">
                <div className="w-full max-w-md">
                    <Link href="/" className="mb-8 flex items-center justify-center gap-3 text-white">
                        <span className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500 text-lg font-bold">
                            A
                        </span>
                        <span className="text-lg font-semibold tracking-wide">策略实验室</span>
                    </Link>

                    <div className="rounded-2xl border border-white/10 bg-white p-7 shadow-2xl">
                        <h1 className="text-xl font-semibold text-slate-950">创建账号</h1>
                        <p className="mt-1 text-sm text-slate-500">你的组合、策略和 AI 会话将与其他用户隔离。</p>

                        <Form action="/register" method="post" className="mt-6 space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <Field label="昵称" error={errors.name}>
                                        <input
                                            name="name"
                                            type="text"
                                            autoComplete="name"
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none transition focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="例如：小阳策略"
                                        />
                                    </Field>
                                    <Field label="邮箱" error={errors.email}>
                                        <input
                                            name="email"
                                            type="email"
                                            autoComplete="email"
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none transition focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="you@example.com"
                                        />
                                    </Field>
                                    <Field label="密码" error={errors.password}>
                                        <input
                                            name="password"
                                            type="password"
                                            autoComplete="new-password"
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none transition focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="至少 8 位"
                                        />
                                    </Field>
                                    <Field label="确认密码" error={errors.password_confirmation}>
                                        <input
                                            name="password_confirmation"
                                            type="password"
                                            autoComplete="new-password"
                                            required
                                            className="w-full rounded-lg border border-slate-300 px-3 py-2.5 text-sm outline-none transition focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                            placeholder="再次输入密码"
                                        />
                                    </Field>

                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-emerald-700 disabled:opacity-50"
                                    >
                                        {processing ? '创建中...' : '创建账号'}
                                    </button>
                                </>
                            )}
                        </Form>

                        <p className="mt-6 text-center text-sm text-slate-500">
                            已有账号？
                            <Link href="/login" className="ml-1 font-medium text-emerald-700 hover:text-emerald-800">
                                登录
                            </Link>
                        </p>
                    </div>
                </div>
            </div>
        </>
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
