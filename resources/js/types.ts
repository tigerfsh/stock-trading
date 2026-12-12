export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: string;
    status: string;
    ai_daily_quota: number;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface SharedProps {
    auth: {
        user: AuthUser | null;
    };
    status?: string | null;
    appName?: string;
    [key: string]: unknown;
}
