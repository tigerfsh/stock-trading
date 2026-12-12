import { Form, Head, Link, usePage } from '@inertiajs/react';

import AppShell from '../../layouts/AppShell';
import type { SharedProps } from '../../types';

interface Message {
    id: number;
    role: string;
    content: string;
    created_at: string;
}

interface Conversation {
    id: number;
    title: string;
}

interface Props {
    configured: boolean;
    conversation: Conversation | null;
    conversations: Conversation[];
    messages: Message[];
}

export default function AiIndex({ configured, conversation, conversations, messages }: Props) {
    const user = usePage<SharedProps>().props.auth.user!;

    return (
        <>
            <Head title="AI 助手" />
            <AppShell
                user={user}
                current="ai"
                title="AI 助手"
                description="DeepSeek 仅基于系统内数据辅助解释，不编造行情，也不构成投资建议。"
            >
                <div className="grid gap-6 xl:grid-cols-[1fr_300px]">
                    <section className="rounded-2xl border border-slate-200 bg-white shadow-sm">
                        <div className="border-b border-slate-100 px-5 py-4">
                            <div className="flex items-center justify-between gap-4">
                                <div>
                                    <h2 className="text-base font-semibold text-slate-950">
                                        {conversation?.title ?? '新的分析会话'}
                                    </h2>
                                    <p className="mt-1 text-xs text-slate-500">
                                        {configured ? 'DeepSeek 已配置' : 'DeepSeek 未配置：请设置 DEEPSEEK_API_KEY'}
                                    </p>
                                </div>
                                <span
                                    className={`rounded-full px-2.5 py-1 text-xs font-medium ${configured ? 'bg-emerald-50 text-emerald-700' : 'bg-amber-50 text-amber-700'}`}
                                >
                                    {configured ? '在线' : '待配置'}
                                </span>
                            </div>
                        </div>

                        <div className="max-h-[560px] min-h-[320px] space-y-4 overflow-y-auto px-5 py-5">
                            {messages.length === 0 ? (
                                <div className="mx-auto max-w-lg rounded-xl border border-dashed border-slate-300 bg-slate-50 p-8 text-center">
                                    <p className="text-sm font-medium text-slate-700">向 AI 提问</p>
                                    <p className="mt-1 text-sm text-slate-500">
                                        例如：请解释碎步小阳策略的交易计划为什么需要分批加仓和上移止损。
                                    </p>
                                </div>
                            ) : (
                                messages.map((message) => (
                                    <div
                                        key={message.id}
                                        className={`flex ${message.role === 'user' ? 'justify-end' : 'justify-start'}`}
                                    >
                                        <div
                                            className={`max-w-[85%] rounded-2xl px-4 py-3 text-sm leading-6 ${message.role === 'user' ? 'bg-emerald-600 text-white' : 'bg-slate-100 text-slate-700'}`}
                                        >
                                            <p className="whitespace-pre-wrap">{message.content}</p>
                                        </div>
                                    </div>
                                ))
                            )}
                        </div>

                        <div className="border-t border-slate-100 p-5">
                            <Form action="/ai-assistant" method="post" className="space-y-3">
                                {({ errors, processing }) => (
                                    <>
                                        <select
                                            name="mode"
                                            defaultValue="explain"
                                            className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-sm"
                                        >
                                            <option value="explain">解释与分析</option>
                                            <option value="generate_strategy">生成策略 DSL 草稿</option>
                                        </select>
                                        <textarea
                                            name="prompt"
                                            rows={3}
                                            required
                                            placeholder="请描述你想分析的问题，或描述希望生成的策略..."
                                            className="w-full resize-none rounded-xl border border-slate-300 px-4 py-3 text-sm outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-100"
                                        />
                                        {errors.prompt && <p className="text-xs text-red-600">{errors.prompt}</p>}
                                        <div className="flex items-center justify-between gap-4">
                                            <p className="text-xs text-slate-400">
                                                AI 输出仅供研究参考，不构成投资建议。
                                            </p>
                                            <button
                                                type="submit"
                                                disabled={processing || !configured}
                                                className="rounded-lg bg-slate-900 px-5 py-2.5 text-sm font-semibold text-white hover:bg-slate-700 disabled:opacity-50"
                                            >
                                                {processing ? '分析中...' : '发送'}
                                            </button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </div>
                    </section>

                    <aside className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
                        <h2 className="text-base font-semibold text-slate-950">历史会话</h2>
                        <div className="mt-4 space-y-2">
                            {conversations.length === 0 ? (
                                <p className="text-sm text-slate-500">暂无历史会话。</p>
                            ) : (
                                conversations.map((item) => (
                                    <Link
                                        key={item.id}
                                        href={`/ai-assistant?conversation=${item.id}`}
                                        className={`block rounded-lg px-3 py-2 text-sm ${conversation?.id === item.id ? 'bg-emerald-50 text-emerald-700' : 'text-slate-600 hover:bg-slate-50'}`}
                                    >
                                        {item.title}
                                    </Link>
                                ))
                            )}
                        </div>
                    </aside>
                </div>
            </AppShell>
        </>
    );
}
